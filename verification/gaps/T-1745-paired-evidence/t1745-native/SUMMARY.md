|Case|Origin mode|Load|Host/retained counts MANGO,LYCHEE,GUAVA,MANGO|Observed messages (deduplicated across fresh repeat)|
|---|---|---|---|---|
|minimal|shared|accept|[1, 0, 0, 1]|id=1739101 origin="repeated-fruit.conf" line=2 msg="minimal-MANGO" data="MANGO"|
|minimal|path|accept|[1, 0, 0, 1]|id=1739101 origin="fixtures/minimal-rule.conf" line=2 msg="minimal-MANGO" data="MANGO"|
|minimal-joined|shared|accept|[1, 0, 0, 1]|id=1739101 origin="repeated-fruit.conf" line=2 msg="minimal-MANGO" data="MANGO"|
|minimal-joined|path|accept|[1, 0, 0, 1]|id=1739101 origin="fixtures/minimal-joined.conf" line=2 msg="minimal-MANGO" data="MANGO"|
|early-late|shared|accept|[2, 0, 0, 2]|id=1745101 origin="repeated-fruit.conf" line=2 msg="early-MANGO" data="MANGO"; id=1745102 origin="repeated-fruit.conf" line=4 msg="late-mango" data="mango"|
|early-late|path|accept|[2, 0, 0, 2]|id=1745101 origin="fixtures/early-late.conf" line=2 msg="early-MANGO" data="MANGO"; id=1745102 origin="fixtures/early-late.conf" line=4 msg="late-mango" data="mango"|
|comments-blanks|shared|accept|[2, 0, 0, 2]|id=1745201 origin="repeated-fruit.conf" line=4 msg="before-MANGO" data="MANGO"; id=1745202 origin="repeated-fruit.conf" line=9 msg="after-mango" data="mango"|
|comments-blanks|path|accept|[2, 0, 0, 2]|id=1745201 origin="fixtures/comments-blanks.conf" line=4 msg="before-MANGO" data="MANGO"; id=1745202 origin="fixtures/comments-blanks.conf" line=9 msg="after-mango" data="mango"|
|continued|shared|accept|[1, 0, 0, 1]|id=1745301 origin="repeated-fruit.conf" line=2 msg="continued-MANGO" data="MANGO"|
|continued|path|accept|[1, 0, 0, 1]|id=1745301 origin="fixtures/continued.conf" line=2 msg="continued-MANGO" data="MANGO"|
|crlf|shared|accept|[2, 0, 0, 2]|id=1745401 origin="repeated-fruit.conf" line=4 msg="crlf-MANGO" data="MANGO"; id=1745402 origin="repeated-fruit.conf" line=6 msg="crlf-mango" data="mango"|
|crlf|path|accept|[2, 0, 0, 2]|id=1745401 origin="fixtures/crlf.conf" line=4 msg="crlf-MANGO" data="MANGO"; id=1745402 origin="fixtures/crlf.conf" line=6 msg="crlf-mango" data="mango"|
|default-first|shared|accept|[2, 0, 0, 2]|id=1745501 origin="repeated-fruit.conf" line=3 msg="unit-MANGO" data="MANGO"; id=1745502 origin="repeated-fruit.conf" line=4 msg="unit-mango" data="mango"|
|default-first|path|accept|[2, 0, 0, 2]|id=1745501 origin="fixtures/rule-unit.conf" line=3 msg="unit-MANGO" data="MANGO"; id=1745502 origin="fixtures/rule-unit.conf" line=4 msg="unit-mango" data="mango"|
|default-last|shared|accept|[2, 0, 0, 2]|id=1745501 origin="repeated-fruit.conf" line=3 msg="unit-MANGO" data="MANGO"; id=1745502 origin="repeated-fruit.conf" line=4 msg="unit-mango" data="mango"|
|default-last|path|accept|[2, 0, 0, 2]|id=1745501 origin="fixtures/rule-unit.conf" line=3 msg="unit-MANGO" data="MANGO"; id=1745502 origin="fixtures/rule-unit.conf" line=4 msg="unit-mango" data="mango"|
|defaults-around|shared|accept|[2, 0, 0, 2]|id=1745501 origin="repeated-fruit.conf" line=3 msg="unit-MANGO" data="MANGO"; id=1745502 origin="repeated-fruit.conf" line=4 msg="unit-mango" data="mango"|
|defaults-around|path|accept|[2, 0, 0, 2]|id=1745501 origin="fixtures/rule-unit.conf" line=3 msg="unit-MANGO" data="MANGO"; id=1745502 origin="fixtures/rule-unit.conf" line=4 msg="unit-mango" data="mango"|
|defaults-after|shared|accept|[2, 0, 0, 2]|id=1745501 origin="repeated-fruit.conf" line=3 msg="unit-MANGO" data="MANGO"; id=1745502 origin="repeated-fruit.conf" line=4 msg="unit-mango" data="mango"|
|defaults-after|path|accept|[2, 0, 0, 2]|id=1745501 origin="fixtures/rule-unit.conf" line=3 msg="unit-MANGO" data="MANGO"; id=1745502 origin="fixtures/rule-unit.conf" line=4 msg="unit-mango" data="mango"|
|no-trailing|shared|accept|[1, 0, 0, 1]|id=1745601 origin="repeated-fruit.conf" line=2 msg="no-trailing-MANGO" data="MANGO"|
|no-trailing|path|accept|[1, 0, 0, 1]|id=1745601 origin="fixtures/no-trailing.conf" line=2 msg="no-trailing-MANGO" data="MANGO"|
|duplicate-joined|shared|reject|[]||
|duplicate-joined|path|reject|[]||
