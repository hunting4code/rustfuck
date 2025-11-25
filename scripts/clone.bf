#!/usr/bin/rustfuck test.txt

FUNCTION clone
DESCRIPTION
    copy to new location
POINTERS
    start:0=
    output:1=
    buffer:2=
$start:0
[
    > $output:1
    +
    > $buffer:2
    +
    << $start:0
    -
]

>> $buffer:2
[
    <<$start:0
    +
    >>$buffer:2
    -
]
END clone