/* Linker script for MSPM0G5187 */
MEMORY
{
    /* Flash: 128KB at 0x00000000 */
    FLASH : ORIGIN = 0x00000000, LENGTH = 128K

    /* RAM: 32KB at 0x20200000 */
    RAM   : ORIGIN = 0x20200000, LENGTH = 32K
}

/* Stack starts at end of RAM */
_stack_start = ORIGIN(RAM) + LENGTH(RAM);
