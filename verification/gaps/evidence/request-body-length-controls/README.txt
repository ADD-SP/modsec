Unmodified native ModSecurity v3.0.17 public C++ API probe. Only synthetic local transactions; no external traffic. Built with:
g++ -std=c++17 /tmp/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native
Run: /tmp/length-controls/run.sh
Rule files are LF-terminated. Each file has only one SecRule and SecRuleEngine On; phase-2 runs contain no phase-1 rule. Fresh transactions per rule/input. processConnection and processURI precede request-header processing. Intervention sampled after phase 1 and after phase 2 independently; phase return codes printed. Source calls getParserError on failed load.
