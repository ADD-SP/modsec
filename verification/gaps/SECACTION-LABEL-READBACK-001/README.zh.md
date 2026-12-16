
## T-1637 事件选择后续

修复后事件选择范围的作者证据见 [T1637/REPORT.en.md](T1637/REPORT.en.md) 与 [T1637/REPORT.zh.md](T1637/REPORT.zh.md)；实际共享夹具、公共客户端源码、标明版本的修改前/后运行和原始证据均在 [T1637/](T1637/)。此记录补充而非替代本原版测量。SecAction 已声明字面量/非空宏保留与 present-empty 省略已实现；SecRule 空标签事件仍保持差异。不支持 update `log`/`nolog` 的输入仍显式报错，属于残余。#845 `RULE:msg` 元数据/TX 展开为独立工作。作者证据不等于独立复验或 Gap 关闭。
