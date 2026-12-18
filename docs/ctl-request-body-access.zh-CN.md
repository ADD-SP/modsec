# 事务局部请求体访问

`SecRule` 和 `SecAction` 支持 `ctl:requestBodyAccess=On` 与 `Off`。
名称和值均不区分 ASCII 大小写；其他值在加载时明确报错。

```apache
SecRuleEngine On
SecRequestBodyAccess Off
SecRule REQUEST_METHOD "@streq POST" "id:296701,phase:1,pass,nolog,ctl:requestBodyAccess=On"
SecAction "id:296702,phase:2,pass,log,msg:'body-phase'"
```

第一阶段匹配后执行的动作决定本事务是否检查请求体及执行第二阶段规则。
最后执行的设置生效。共享规则集的初始配置和其他事务均不改变。
无论该设置如何，宿主附加的字节仍以借用形式保留，并可通过宿主 API 读取。
该控制不替代请求体大小限制或引擎模式。

首个支持范围是普通第一阶段选择后处理请求体，包括缺失与空请求体。
这不代表完整请求体解析器、后续阶段、重复调用或其他 `ctl` 行为已兼容。
参见[验证记录](../verification/T2967/README.md)。
