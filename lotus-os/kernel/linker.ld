ENTRY(_start)

SECTIONS {
    . = 1M; /* Load kernel at 1MB */

    .boot :
    {
        /* Ensure the multiboot header comes first */
        KEEP(*(.multiboot))
    }

    .text :
    {
        *(.text)
    }

    .rodata :
    {
        *(.rodata)
    }

    .data :
    {
        *(.data)
    }

    .bss :
    {
        *(.bss)
    }
}
