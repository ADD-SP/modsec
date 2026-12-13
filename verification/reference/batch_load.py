#!/usr/bin/env python3
"""Isolated batch adapter for local synthetic rule-load fixtures only."""
import argparse
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import selectors
import time


DEFAULT_TIMEOUT_SECONDS = 30.0


class PersistentWorker:
    """Length-prefixed adapter to persistent_load.cpp; restart after a timeout."""
    def __init__(self, executable):
        self.executable = executable
        self.proc = None
        self.start_error = None
        self.start()

    def start(self):
        # A file-backed stderr sink cannot fill a pipe and stall the protocol
        # worker. Keep the bytes so failures remain diagnosable.
        self.stderr_file = tempfile.TemporaryFile()
        try:
            self.proc = subprocess.Popen([self.executable], stdin=subprocess.PIPE,
                                         stdout=subprocess.PIPE, stderr=self.stderr_file,
                                         bufsize=0)
            self.start_error = None
        except OSError as error:
            self.proc = None
            self.start_error = error
            self.stderr_file.close()
            self.stderr_file = None
        self.buffer = bytearray()
        self.stderr_offset = 0

    def stderr_since_request(self):
        self.stderr_file.flush()
        self.stderr_file.seek(self.stderr_offset)
        data = self.stderr_file.read()
        self.stderr_offset += len(data)
        return data.decode("utf-8", errors="replace")

    def stop(self):
        if self.proc.poll() is None:
            self.proc.kill()
        self.proc.communicate()
        self.stderr_file.close()

    def field(self, timeout):
        deadline = time.monotonic() + timeout
        while b"\n" not in self.buffer:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                raise TimeoutError
            ready = selectors.DefaultSelector()
            ready.register(self.proc.stdout, selectors.EVENT_READ)
            events = ready.select(remaining)
            ready.close()
            if not events:
                raise TimeoutError
            chunk = os.read(self.proc.stdout.fileno(), 65536)
            if not chunk:
                raise EOFError("persistent worker exited before response")
            self.buffer.extend(chunk)
        end = self.buffer.index(b"\n")
        length = int(self.buffer[:end])
        del self.buffer[:end + 1]
        while len(self.buffer) < length:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                raise TimeoutError
            ready = selectors.DefaultSelector()
            ready.register(self.proc.stdout, selectors.EVENT_READ)
            events = ready.select(remaining)
            ready.close()
            if not events:
                raise TimeoutError
            chunk = os.read(self.proc.stdout.fileno(), max(1, min(65536, length - len(self.buffer))))
            if not chunk:
                raise EOFError("persistent worker exited during response")
            self.buffer.extend(chunk)
        value = bytes(self.buffer[:length])
        del self.buffer[:length]
        return value

    def write_all(self, data, deadline):
        """Write a complete request without blocking past its case deadline."""
        fd = self.proc.stdin.fileno()
        os.set_blocking(fd, False)
        offset = 0
        ready = selectors.DefaultSelector()
        try:
            ready.register(fd, selectors.EVENT_WRITE)
            while offset < len(data):
                remaining = deadline - time.monotonic()
                if remaining <= 0 or not ready.select(remaining):
                    raise TimeoutError
                try:
                    offset += os.write(fd, data[offset:])
                except BlockingIOError:
                    continue
        finally:
            ready.close()

    def run(self, case, timeout):
        if self.proc is None:
            self.start()
            if self.proc is None:
                return {"id": case["id"], "returncode": None, "diagnostic": "",
                        "worker_error": f"worker startup failed: {self.start_error}",
                        "worker_stderr": ""}
        deadline = time.monotonic() + timeout
        try:
            fields = (case["id"].encode(), case["rules"].encode())
            request = b"".join(str(len(value)).encode() + b"\n" + value
                               for value in fields)
            self.write_all(request, deadline)
        except TimeoutError:
            stderr = self.stderr_since_request()
            self.stop()
            self.start()
            return {"id": case["id"], "returncode": None, "diagnostic": "",
                    "timed_out": True, "timeout_seconds": timeout, "worker_stderr": stderr}
        except (OSError, ValueError, BrokenPipeError) as error:
            diagnostic = self.stderr_since_request()
            self.stop()
            self.start()
            return {"id": case["id"], "returncode": None, "diagnostic": "",
                    "worker_error": f"worker write failed: {error}", "worker_stderr": diagnostic}
        try:
            def remaining():
                budget = deadline - time.monotonic()
                if budget <= 0:
                    raise TimeoutError
                return budget
            case_id = self.field(remaining()).decode(errors="replace")
            if case_id != case["id"]:
                raise ValueError(f"worker response id mismatch: expected {case['id']!r}, got {case_id!r}")
            rc = self.field(remaining()).decode(errors="replace")
            diagnostic = self.field(remaining()).decode(errors="replace")
            try:
                returncode = int(rc)
            except ValueError as error:
                raise ValueError(f"invalid worker return code: {rc!r}") from error
            return {"id": case_id, "returncode": returncode, "diagnostic": diagnostic,
                    "worker_stderr": self.stderr_since_request()}
        except TimeoutError:
            stderr = self.stderr_since_request()
            self.stop()
            self.start()
            return {"id": case["id"], "returncode": None, "diagnostic": "",
                    "timed_out": True, "timeout_seconds": timeout, "worker_stderr": stderr}
        except (EOFError, OSError, ValueError) as error:
            stderr = self.stderr_since_request()
            self.stop()
            self.start()
            return {"id": case["id"], "returncode": None, "diagnostic": "",
                    "worker_error": f"worker protocol failed: {error}", "worker_stderr": stderr}


def validate_case(case):
    """Validate a single input record before either adapter receives it."""
    if not isinstance(case, dict) or not isinstance(case.get("id"), str) or not case["id"]:
        raise ValueError("each JSONL record requires a nonempty string id")
    if not isinstance(case.get("rules"), str):
        raise ValueError("each JSONL record requires rules as a string")


def run_case(case, executable, timeout=DEFAULT_TIMEOUT_SECONDS):
    validate_case(case)
    rules = case["rules"]
    # Never accept caller-selected paths, arguments, or configurations.
    with tempfile.TemporaryDirectory(prefix="modsec-reference-case-") as temp:
        rule_file = pathlib.Path(temp) / "fixture.conf"
        rule_file.write_text(rules, encoding="utf-8")
        try:
            proc = subprocess.run([executable, str(rule_file)], cwd=temp,
                                  capture_output=True, text=True, check=False,
                                  timeout=timeout)
            return {"id": case["id"], "returncode": proc.returncode,
                    "stdout": proc.stdout, "stderr": proc.stderr}
        except OSError as error:
            return {"id": case["id"], "returncode": None, "stdout": "", "stderr": str(error)}
        except subprocess.TimeoutExpired as error:
            def partial(value):
                if isinstance(value, bytes):
                    return value.decode("utf-8", errors="replace")
                return value or ""
            return {"id": case["id"], "returncode": None,
                    "stdout": partial(error.stdout), "stderr": partial(error.stderr),
                    "timed_out": True, "timeout_seconds": timeout}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--executable", default=os.environ.get("MODSEC_RULES_CHECK", "modsec-rules-check"))
    parser.add_argument("--worker", help="persistent_load.cpp worker executable (one worker reused across cases)")
    parser.add_argument("--timeout", type=float, default=DEFAULT_TIMEOUT_SECONDS,
                        help="maximum seconds allowed for one case (default: 30)")
    args = parser.parse_args()
    if args.timeout <= 0:
        parser.error("--timeout must be positive")
    worker = PersistentWorker(args.worker) if args.worker else None
    for line_number, line in enumerate(sys.stdin, 1):
        if not line.strip():
            continue
        try:
            case = json.loads(line)
            validate_case(case)
            result = worker.run(case, args.timeout) if worker else run_case(case, args.executable, args.timeout)
        except (json.JSONDecodeError, ValueError) as error:
            result = {"id": None, "input_line": line_number, "adapter_error": str(error)}
        print(json.dumps(result, ensure_ascii=False), flush=True)

if __name__ == "__main__":
    main()
