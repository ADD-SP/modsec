Native control against pristine system libmodsecurity v3.0.17 (pkg-config reports 3.0.17).
Build: c++ -std=c++17 $(pkg-config --cflags modsecurity) verification/issue-2423/control.cpp -o /tmp/issue-2423-control $(pkg-config --libs modsecurity)
Run: /tmp/issue-2423-control
