# 头名称计数配对证据归档

`response-header-name-count-case-001.tar.gz` 保存计数行为的配对对照源证据。
其 SHA-256 为
`d065dce4dda90500e67cb007c260e7ebf741fb2d62cf334b1a2a9f23146c694e`。
归档保留原始源材料，包含公开夹具、两端调用程序、原始结果及命令和版本记录。
测量结论与局限见所链接的 Gap 记录。

## 精确 PR head 的复测

上方原始归档记录的是历史上另一个检出版本的复测，不能作为精确提交版本的证据；该检出源码与 PR #976 head 并不等价。另有精确 head 源码归档：artifact `e55974ea-87ce-4518-abb3-86d47d6d0cbb`，SHA-256 `3432b15a767be105fcc630a0fedb235bde63fcbdecb28fbbbc580c3e299c961e`。Rust 客户端针对 `e4be1b5857479c66be7547bc3bca6713af81cdf4` 重新构建；有序 MSG/TX 快照 39/39 一致，包括全部五个小写名称计数观测。归档保留源码/blob 来源、夹具标识、原始输出、版本、命令和构建结果。此为参与设计者证据，独立确认仍待完成。
