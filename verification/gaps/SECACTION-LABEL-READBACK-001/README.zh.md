
## T-1637 事件选择后续

修复后事件选择范围的作者证据见 [T1637/REPORT.en.md](T1637/REPORT.en.md) 与 [T1637/REPORT.zh.md](T1637/REPORT.zh.md)；实际共享夹具、公共客户端源码、标明版本的修改前/后运行和原始证据均在 [T1637/](T1637/)。此记录补充而非替代本原版测量。SecAction 已声明字面量/非空宏保留与 present-empty 省略已实现；SecRule 空标签事件仍保持差异。不支持 update `log`/`nolog` 的输入仍显式报错，属于残余。#845 `RULE:msg` 元数据/TX 展开为独立工作。作者证据不等于独立复验或 Gap 关闭。

## T-1699 缺失 TX 后续验证

六项优先共享矩阵和修复后作者对照记录见 [`pair1699/REPORT.en.md`](pair1699/REPORT.en.md) / [`pair1699/REPORT.zh.md`](pair1699/REPORT.zh.md)，source-only 输入、双方原版客户端、精确命令、各版本原始输出及规范化记录均在 [`pair1699/evidence/`](pair1699/evidence/)。修复检查点 `ac74f74f78a5bd4de095d31cc8f9892cebbfdd24` 的六个真实缺失 TX 用例现省略空的已声明 SecAction 事件，同时保留动作副作用及后续 TX 读回。这与此前仅覆盖 present-empty、以及泛化处理所有空消息不同。在共享228配置矩阵中，首次调用消息及 TX 读值在192项接受配置中有132项与原版一致，36项输入双方均明确拒绝；其余60项差异（包括独立 RULE:id 读回/data 及重复调用差异）仍开放，不与本修复混淆。作者证据不等于独立复验或 Gap 关闭。
