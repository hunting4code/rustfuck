#!/usr/bin/rustfuck

input: ++++++
FUNCTION add
DESCRIPTION
    add start to output
POINTERS
    start:0=
    output:1=
$start:0
[
    -
    > $output:1
    +
    < $start:0
]
END add