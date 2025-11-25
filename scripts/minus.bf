#!/usr/bin/rustfuck

a: ++++
>
b: ++++++
<

FUNCTION minus
DESCRIPTION
    add start to output
POINTERS
    start:0=
    operand:1=
$start:0
[
    -
    > $operand:1
    -
    < $start:0
]
END add