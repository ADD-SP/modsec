# Seven-bit parity transformations

The built-ins `t:parityEven7bit`, `t:parityOdd7bit`, and `t:parityZero7bit` run in the ordinary ordered byte-transformation pipeline. The even/odd forms retain the low seven bits and set bit 7 as needed for even/odd parity, respectively; the zero form clears bit 7. They preserve byte lengths and non-UTF-8 data. An unchanged input remains borrowed; changed output is allocated. `t:none` resets these transformations like other entries in a rule's transform list.

Names and byte behavior were checked against the supplied unmodified ModSecurity v3.0.17 source (`src/actions/transformations/parity_*_7bit.*` and its transformation test fixtures).
