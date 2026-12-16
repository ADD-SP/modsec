# 独立动作之间的链关联

根据对 ModSecurity v3.0.17 的实测，普通链规则与后续非干预子规则之间的字面 `SecAction` 不会结束待关联链。子规则仍属于 starter 的组。执行时在 starter 位置求值完整链，随后按原相对顺序执行独立 `SecAction`。即使链未命中，独立动作仍可执行。Rust 加载器保留这一行为，但不会将任意中间指令或干预型子规则当作合法续链。

```apache
SecRule ARGS_GET:fruit "@streq pear" "id:7110,phase:1,pass,chain"
SecAction "id:7111,phase:1,pass,nolog"
SecRule ARGS_GET:child "@streq apple" "nolog"
```

最后一条规则没有 ID，并继承链的 phase/身份上下文；它不是独立规则。此有限行为由 `CHAIN-SECACTION-CHILD-001` 覆盖；实测控制与限制见该 Gap 及证据包。
