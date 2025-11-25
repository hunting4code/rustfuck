#!/usr/bin/rustfuck

*VAR
    int &0:CP_BUFFER

>   int &1:ITERATOR

>   int &2:ADD_BUFFER

>   int &3:A
++++++
>   int &4:B
++++
>   int &5:OUTPUT

*MAIN

//clone &4:B to &1:ITERATOR
FUNCTION clone
DESCRIPTION
    copy to new location
POINTERS
    start:0=&4:B
    output:1=&1:ITERATOR
    buffer:2=&0:CP_BUFFER
<&4:B$start:0
[
    <<< &1:ITERATOR$output:1
    +
    < &0:CP_BUFFER$buffer:2
    +
    >>>> &4:B$start:0
    -
]

<<<< &0:CP_BUFFER$buffer:2
[
    >>>>&4:B$start:0
    +
    <<<<&0:CP_BUFFER$buffer:2
    -
]
END clone

> &1:ITERATOR

// loop iterations
[
    - // remove one from iterator
    FUNCTION clone
    DESCRIPTION
        copy to new location
    POINTERS
        start:0=&3:A
        output:1=&2:ADD_BUFFER
        buffer:2=&0:CP_BUFFER
    >>&3:A
    [
        < &2:ADD_BUFFER
        +
        << &0:CP_BUFFER
        +
        >>> &3:A
        -
    ]

    <<< &0:CP_BUFFER
    [
        >>>&3:A
        +
        <<<&0:CP_BUFFER
        -
    ]
    END clone

    FUNCTION add
    DESCRIPTION
        add start to output
    POINTERS
        start:0=&2:ADD_BUFFER
        output:1=&5:OUTPUT
    >>&2:ADD_BUFFER
    [
        -
        >>> &5:OUTPUT
        +
        <<< &2:ADD_BUFFER
    ]
    END add

    <

]