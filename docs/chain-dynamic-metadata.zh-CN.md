# 完成规则链时的动态元数据

完成的规则链保留一条普通消息，其归属为起始规则 ID。`msg` 与 `logdata` 分别选择：起始规则显式值优先；否则使用最近一个声明该字段的续接规则。选中的动态宏在链完成时展开，即成功成员的动作执行之后。续接规则标签排在起始规则标签之前，并按成员及声明顺序保留；重复项不去重。续接规则未命中时不保留链消息，但此前已匹配成员的效果仍然生效。

此处兼容范围仅限上述行为；不承诺其他动态元数据、嵌套宏、其他上下文或请求体取值。示例：

```apache
SecRule REQUEST_METHOD "@streq GET" "id:8810,phase:1,pass,chain,msg:'start-%{TX.fruit}'"
SecRule TX:fruit "@streq apple" "setvar:tx.fruit=pear,msg:'child-%{TX.fruit}',tag:'child-%{TX.fruit}'"
```

保留消息的 ID 为 8810，内容为 `start-pear`；子规则标签为 `child-pear`。
