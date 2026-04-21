INCLUDE memory.x

ENTRY(Reset_Handler);

SECTIONS{
    .vector_table ORIGIN(FLASH) :
    {
        LONG(ORIGIN(RAM) + LENGTH(RAM));
        LONG(Reset_Handler |1);
    } > FLASH

    .text :
    {
        *.(.text .text.*);
    } > FLASH

    _sidata = LOADADDR(.data);

    .data :
    {
        _sdata = .;
        *(.data .data.*);
        _edata = .;
    } > RAM AT > FLASH

    .bss :
    {
        _sbss = .;
        *(.bss .bss.*);
        _ebss = .;
    } > RAM

    _stack_top = ORIGIN(RAM)+LENGTH(RAM);
}