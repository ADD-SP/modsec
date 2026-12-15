Unmodified native ModSecurity v3.0.17 public C++ API probe. Only synthetic local transactions; no external traffic. From a clean checkout run:

  bash verification/gaps/evidence/request-body-length-controls/run.sh

The script compiles the committed native.cpp against pkg-config modsecurity into a temporary directory and uses the committed independent rule files. pkg-config must resolve the unmodified v3.0.17 reference build (reported by the command). output.txt preserves the captured raw measurements for this source/build. Rule files each contain SecRuleEngine On and one SecRule; each transaction is fresh. processConnection and processURI precede request-header processing. Intervention is sampled independently after phase 1 and phase 2; phase return codes are printed. The consumer calls getParserError on failed load. The `phase1` case is a positive-control test: `@eq 4` must not intervene in phase 1 with preattached `pear`; `phase1-zero` independently measures exact-zero behavior.
