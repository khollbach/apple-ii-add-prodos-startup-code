; inputs
;start_addr equ ???
;payload_len equ ???

; builtin MOVE routine
MOVE equ $fe2c
A1 equ $3c
A2 equ $3e
A4 equ $42

    org $2000

    ; dest
    lda #<start_addr
    sta A4
    lda #>start_addr
    sta A4+1

    ; src
    lda #<payload_start
    sta A1
    lda #>payload_start
    sta A1+1

    ; src_end_inclusive
    lda #<payload_end_minus_one
    sta A2
    lda #>payload_end_minus_one
    sta A2+1

    ldy #$00
    jsr MOVE

    jmp start_addr

payload_start
payload_end equ payload_start + payload_len
payload_end_minus_one equ payload_end - 1
