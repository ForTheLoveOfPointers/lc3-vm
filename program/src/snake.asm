.ORIG x3000
        AND R0, R0, #0
        BR START
VARS
        .FILL #3
        .FILL #2
        .FILL #0
        .FILL #1
        .FILL xACE1
        .FILL BOARD
        .FILL BODY
        .FILL #0
        .FILL #2800
        .FILL #18000
        .FILL S_CLEAR
        .FILL S_STATUS
        .FILL S_MAX
        .FILL S_BORDER
        .FILL S_PROMPT
        .FILL S_PIPE
        .FILL S_ROWEND
        .FILL S_GAMEOVER
        .FILL S_WIN
        .FILL S_QUIT
        .FILL S_NEWLINE
        .FILL #5
        .FILL #192
        .FILL #64
        .FILL #255
        .FILL #16
        .FILL #176
        .FILL #15
        .FILL #48
        .FILL #12
START
        LEA R6, VARS
        LDR R0, R6, #5
        JSR CLEAR_BOARD
        LDR R0, R6, #5
        LDR R1, R6, #6
        LDR R2, R6, #21
        STR R2, R1, #0
        ADD R3, R2, #1
        STR R3, R1, #1
        ADD R3, R3, #1
        STR R3, R1, #2
        ADD R4, R0, R2
        AND R5, R5, #0
        ADD R5, R5, #1
        STR R5, R4, #0
        STR R5, R4, #1
        STR R5, R4, #2
        JSR SPAWN_FOOD
        JSR DRAW
MAIN_LOOP
        JSR DELAY
        JSR READ_KEY
        ADD R1, R0, #-4
        BRz QUIT_GAME
        JSR MOVE
        ADD R1, R0, #0
        BRz MAIN_DRAW
        ADD R1, R0, #-1
        BRz GAME_OVER
        BR WIN_GAME
MAIN_DRAW
        JSR DRAW
        BR MAIN_LOOP
GAME_OVER
        LDR R0, R6, #17
        TRAP x22
        LDR R0, R6, #0
        JSR PRINT_NUM
        LDR R0, R6, #20
        TRAP x22
        HALT
WIN_GAME
        LDR R0, R6, #18
        TRAP x22
        LDR R0, R6, #0
        JSR PRINT_NUM
        LDR R0, R6, #20
        TRAP x22
        HALT
QUIT_GAME
        LDR R0, R6, #19
        TRAP x22
        HALT
CLEAR_BOARD
        LDR R1, R6, #22
        AND R2, R2, #0
CLEAR_LOOP
        STR R2, R0, #0
        ADD R0, R0, #1
        ADD R1, R1, #-1
        BRp CLEAR_LOOP
        RET
SPAWN_FOOD
        LDR R0, R6, #4
        ADD R1, R0, R0
        ADD R1, R1, R1
        ADD R1, R1, R0
        ADD R1, R1, #1
        STR R1, R6, #4
        LDR R2, R6, #24
        AND R0, R1, R2
        LDR R2, R6, #22
        NOT R2, R2
        ADD R2, R2, #1
        ADD R3, R0, R2
        BRn SPAWN_READY
        ADD R0, R0, R2
SPAWN_READY
        LDR R3, R6, #5
        ADD R3, R3, R0
        LDR R4, R3, #0
        BRnp SPAWN_FOOD
        AND R4, R4, #0
        ADD R4, R4, #2
        STR R4, R3, #0
        RET
PRINT_NUM
        LDR R3, R6, #28
        ADD R1, R0, #0
        ADD R2, R0, #-10
        BRn PRINT_ONES
        AND R2, R2, #0
PRINT_TENS_LOOP
        ADD R1, R1, #-10
        ADD R2, R2, #1
        ADD R0, R1, #-10
        BRzp PRINT_TENS_LOOP
        ADD R0, R2, R3
        TRAP x21
PRINT_ONES
        ADD R0, R1, R3
        TRAP x21
        RET
DELAY
        LDR R1, R6, #8
DELAY_OUTER
        LDR R2, R6, #9
DELAY_INNER
        ADD R2, R2, #-1
        BRp DELAY_INNER
        ADD R1, R1, #-1
        BRp DELAY_OUTER
        RET
DRAW
        STR R7, R6, #7
        LDR R0, R6, #10
        TRAP x22
        LDR R0, R6, #11
        TRAP x22
        LDR R0, R6, #0
        JSR PRINT_NUM
        LDR R0, R6, #12
        TRAP x22
        LDR R0, R6, #13
        TRAP x22
        LDR R1, R6, #5
        LDR R3, R6, #29
DRAW_ROW
        LDR R0, R6, #15
        TRAP x22
        LDR R2, R6, #25
DRAW_COL
        LDR R5, R1, #0
        BRz DRAW_EMPTY
        ADD R5, R5, #-1
        BRz DRAW_SNAKE
        LD R5, C_STAR
        BR DRAW_CHAR
DRAW_SNAKE
        LD R5, C_HASH
        BR DRAW_CHAR
DRAW_EMPTY
        LD R5, C_SPACE
DRAW_CHAR
        ADD R0, R5, #0
        TRAP x21
        ADD R1, R1, #1
        ADD R2, R2, #-1
        BRp DRAW_COL
        LDR R0, R6, #16
        TRAP x22
        ADD R3, R3, #-1
        BRp DRAW_ROW
        LDR R0, R6, #13
        TRAP x22
        LDR R0, R6, #14
        TRAP x22
        LDR R7, R6, #7
        RET
READ_KEY
        TRAP x26
        ADD R1, R0, #0
        BRz READ_NO_KEY
        LD R1, C_NEG_97
        ADD R1, R0, R1
        BRn READ_UPPER
        LD R1, C_NEG_123
        ADD R1, R0, R1
        BRzp READ_UPPER
        LD R1, C_NEG_32
        ADD R0, R0, R1
READ_UPPER
        LD R1, C_NEG_Q
        ADD R1, R0, R1
        BRz READ_QUIT
        LD R1, C_NEG_A
        ADD R1, R0, R1
        BRz READ_A
        LD R1, C_NEG_S
        ADD R1, R0, R1
        BRz READ_S
        LD R1, C_NEG_D
        ADD R1, R0, R1
        BRz READ_D
        LD R1, C_NEG_W
        ADD R1, R0, R1
        BRz READ_W
        BR READ_KEY
READ_W
        AND R2, R2, #0
        BR READ_CHECK
READ_D
        AND R2, R2, #0
        ADD R2, R2, #1
        BR READ_CHECK
READ_S
        AND R2, R2, #0
        ADD R2, R2, #2
        BR READ_CHECK
READ_A
        AND R2, R2, #0
        ADD R2, R2, #3
        BR READ_CHECK
READ_QUIT
        AND R0, R0, #0
        ADD R0, R0, #4
        RET
READ_CHECK
        LDR R1, R6, #3
        LEA R3, OPPOSITE
        ADD R3, R3, R1
        LDR R3, R3, #0
        ADD R4, R2, #0
        NOT R4, R4
        ADD R4, R4, #1
        ADD R4, R4, R3
        BRz READ_KEY
        STR R2, R6, #3
READ_NO_KEY
        AND R0, R0, #0
        RET
MOVE
        STR R7, R6, #7
        LDR R0, R6, #6
        LDR R1, R6, #1
        ADD R0, R0, R1
        LDR R2, R0, #0
        LDR R3, R6, #3
        ADD R4, R3, #-1
        BRz MOVE_RIGHT
        ADD R4, R3, #-2
        BRz MOVE_DOWN
        ADD R4, R3, #-3
        BRz MOVE_LEFT
        ADD R4, R2, #-16
        BRn MOVE_HIT
        ADD R2, R2, #-16
        BR MOVE_CHECK
MOVE_RIGHT
        LDR R4, R6, #27
        AND R5, R2, R4
        ADD R5, R5, #-15
        BRz MOVE_HIT
        ADD R2, R2, #1
        BR MOVE_CHECK
MOVE_DOWN
        LDR R4, R6, #26
        NOT R4, R4
        ADD R4, R4, #1
        ADD R5, R2, R4
        BRzp MOVE_HIT
        LDR R4, R6, #25
        ADD R2, R2, R4
        BR MOVE_CHECK
MOVE_LEFT
        LDR R4, R6, #27
        AND R5, R2, R4
        BRz MOVE_HIT
        ADD R2, R2, #-1
MOVE_CHECK
        LDR R0, R6, #6
        LDR R1, R6, #2
        ADD R0, R0, R1
        LDR R3, R0, #0
        LDR R4, R6, #5
        ADD R5, R4, R2
        LDR R0, R5, #0
        ADD R1, R2, #0
        NOT R1, R1
        ADD R1, R1, #1
        ADD R1, R1, R3
        BRz MOVE_EMPTY
        ADD R0, R0, #0
        BRz MOVE_EMPTY
        ADD R0, R0, #-2
        BRz MOVE_FOOD
        BR MOVE_HIT
MOVE_EMPTY
        ADD R0, R4, R3
        AND R1, R1, #0
        STR R1, R0, #0
        LDR R1, R6, #2
        ADD R1, R1, #1
        LD R0, C_63
        AND R1, R1, R0
        STR R1, R6, #2
        LDR R1, R6, #1
        ADD R1, R1, #1
        AND R1, R1, R0
        STR R1, R6, #1
        LDR R0, R6, #6
        ADD R0, R0, R1
        STR R2, R0, #0
        ADD R0, R4, R2
        AND R1, R1, #0
        ADD R1, R1, #1
        STR R1, R0, #0
        AND R0, R0, #0
        LDR R7, R6, #7
        RET
MOVE_FOOD
        LDR R1, R6, #1
        ADD R1, R1, #1
        LD R0, C_63
        AND R1, R1, R0
        STR R1, R6, #1
        LDR R0, R6, #6
        ADD R0, R0, R1
        STR R2, R0, #0
        ADD R0, R4, R2
        AND R1, R1, #0
        ADD R1, R1, #1
        STR R1, R0, #0
        LDR R1, R6, #0
        ADD R1, R1, #1
        STR R1, R6, #0
        LDR R0, R6, #23
        NOT R0, R0
        ADD R0, R0, #1
        ADD R0, R1, R0
        BRz MOVE_WIN
        JSR SPAWN_FOOD
        AND R0, R0, #0
        LDR R7, R6, #7
        RET
MOVE_WIN
        AND R0, R0, #0
        ADD R0, R0, #2
        LDR R7, R6, #7
        RET
MOVE_HIT
        AND R0, R0, #0
        ADD R0, R0, #1
        LDR R7, R6, #7
        RET
C_STAR
        .FILL #42
C_HASH
        .FILL #35
C_SPACE
        .FILL #32
C_63
        .FILL #63
C_NEG_W
        .FILL #-87
C_NEG_A
        .FILL #-65
C_NEG_S
        .FILL #-83
C_NEG_D
        .FILL #-68
C_NEG_Q
        .FILL #-81
C_NEG_97
        .FILL #-97
C_NEG_123
        .FILL #-123
C_NEG_32
        .FILL #-32
OPPOSITE
        .FILL #2
        .FILL #3
        .FILL #0
        .FILL #1
S_CLEAR
        .FILL x001B
        .FILL x005B
        .FILL x0032
        .FILL x004A
        .FILL x001B
        .FILL x005B
        .FILL x0048
        .FILL #0
S_STATUS
        .FILL x0053
        .FILL x004E
        .FILL x0041
        .FILL x004B
        .FILL x0045
        .FILL x0020
        .FILL x0020
        .FILL x004C
        .FILL x0065
        .FILL x006E
        .FILL x0067
        .FILL x0074
        .FILL x0068
        .FILL x003A
        .FILL x0020
        .FILL #0
S_MAX
        .FILL x002F
        .FILL x0036
        .FILL x0034
        .FILL x000A
        .FILL #0
S_BORDER
        .FILL x002B
        .FILL x002D
        .FILL x002D
        .FILL x002D
        .FILL x002D
        .FILL x002D
        .FILL x002D
        .FILL x002D
        .FILL x002D
        .FILL x002D
        .FILL x002D
        .FILL x002D
        .FILL x002D
        .FILL x002D
        .FILL x002D
        .FILL x002D
        .FILL x002D
        .FILL x002B
        .FILL x000A
        .FILL #0
S_PROMPT
        .FILL x004D
        .FILL x006F
        .FILL x0076
        .FILL x0065
        .FILL x0020
        .FILL x005B
        .FILL x0057
        .FILL x0041
        .FILL x0053
        .FILL x0044
        .FILL x002C
        .FILL x0020
        .FILL x0051
        .FILL x005D
        .FILL x003A
        .FILL x0020
        .FILL #0
S_PIPE
        .FILL x007C
        .FILL #0
S_ROWEND
        .FILL x007C
        .FILL x000A
        .FILL #0
S_GAMEOVER
        .FILL x000A
        .FILL x0047
        .FILL x0061
        .FILL x006D
        .FILL x0065
        .FILL x0020
        .FILL x006F
        .FILL x0076
        .FILL x0065
        .FILL x0072
        .FILL x0021
        .FILL x0020
        .FILL x004C
        .FILL x0065
        .FILL x006E
        .FILL x0067
        .FILL x0074
        .FILL x0068
        .FILL x003A
        .FILL x0020
        .FILL #0
S_WIN
        .FILL x000A
        .FILL x0059
        .FILL x006F
        .FILL x0075
        .FILL x0020
        .FILL x0077
        .FILL x0069
        .FILL x006E
        .FILL x0021
        .FILL x0020
        .FILL x004C
        .FILL x0065
        .FILL x006E
        .FILL x0067
        .FILL x0074
        .FILL x0068
        .FILL x003A
        .FILL x0020
        .FILL #0
S_QUIT
        .FILL x000A
        .FILL x0042
        .FILL x0079
        .FILL x0065
        .FILL x0021
        .FILL x000A
        .FILL #0
S_NEWLINE
        .FILL x000A
        .FILL #0
BOARD
        .BLKW 192
BODY
        .BLKW 64
.END
