# 键控参数赋值宏

普通规则动作中的 `setvar` 赋值可解析
`%{ARGS_GET:name}` 和 `%{ARGS_POST:name}`，分别使用事务的有效查询参数和表单参数视图。
查找复用现有来源视图，参数名按 ASCII 大小写不敏感比较，值按字节保留，并选择该视图中最后一个匹配项。缺失键展开为空字节；赋值仍会执行。宏在动作执行时解析，因此同阶段后续规则可读取已赋值的 TX 值。查询值在 phase 1 可用；请求体值在请求体解析后（phase 2）可观察。不同事务的 TX 状态相互独立。

这是有限实现，并不代表完整兼容 ModSecurity 宏。仅支持普通 TX 赋值中的键控 GET/POST 形式；集合整体/计数宏、请求头、Cookie、文件、动态操作数及其他上下文不在范围内。

## 聚焦 v3.0.17 参照探测

使用未修改的本地 libmodsecurity 3.0.17 公共 C++ API，以合成的 `fruit` / `color` 值进行隔离探测。规则执行普通的 `setvar:TX.label=%{ARGS_GET:fruit}` 和 `setvar:TX.label=%{ARGS_POST:color}`，再由同阶段后续 `@streq` 规则判断 `TX:label`。GET 赋值与谓词在 phase 1 执行；表单赋值与谓词在请求体处理后的 phase 2 执行。结果：

| 输入 | 结果 | 观察结论 |
|---|---|---|
| `/x?fruit=plum` | deny，状态 418 | 接受并解析 `ARGS_GET:fruit` |
| `/x?Fruit=plum` | deny，状态 418 | 名称匹配不区分大小写 |
| `/x?fruit=pear&fruit=plum` | deny，状态 418 | 选择最后一个重复项 |
| `/x?fruit=plum&fruit=pear` | 无干预 | 仍选择最后一个重复项 |
| `/x` | 无干预 | 缺失键没有匹配值 |
| POST `/x`，请求体 `color=blue` | 请求体处理后 deny，状态 419 | phase 2 中解析 `ARGS_POST:color`，同阶段后续谓词可见赋值 |

Harness：`/tmp/assign_oracle.cpp`；使用
`g++ -std=c++17 /tmp/assign_oracle.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/assign_oracle`
编译运行；`pkg-config --modversion modsecurity` 输出 `3.0.17`。Harness 使用公开的 `ModSecurity`、`RulesSet` 和 `Transaction` API；每项输入创建新事务，调用 `processURI`、`processRequestHeaders`，POST 还调用 `appendRequestBody` / `processRequestBody`，最后查询公开干预 API。以上仅记录观察到的参照行为，不代表广泛兼容，也未逐字节读取 TX。Rust 回归测试另行断言赋值字节、缺失值赋值、大小写折叠、非 UTF-8 值、重复项选择、后续谓词和事务重置。空/畸形组件和宿主覆盖的参照兼容性尚未测试。
