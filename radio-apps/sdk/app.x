/* SPDX-License-Identifier: Apache-2.0
 * Installable ClearWave app: all code and constants run from the 4 KiB RAM
 * window the firmware copies the app into (clearwave_core::app::CODE_BASE).
 * Apps keep state on the stack or in their 32-byte store: no static data. */
MEMORY
{
  /* The last word is the SDK's API pointer slot. */
  CODE (rwx) : ORIGIN = 0x20000000, LENGTH = 4K - 4
}

ENTRY(cw_app_main);

/* The SDK's API pointer, for the panic screen: the window's last word. */
__cw_api_slot = ORIGIN(CODE) + LENGTH(CODE);

SECTIONS
{
  .text ORIGIN(CODE) :
  {
    KEEP(*(.text.cw_app_main));
    *(.text .text.*);
    *(.rodata .rodata.*);
    . = ALIGN(4);
  } > CODE

  .data : { *(.data .data.*); } > CODE
  .bss (NOLOAD) : { *(.bss .bss.* COMMON); } > CODE

  /DISCARD/ : { *(.ARM.exidx .ARM.exidx.* .ARM.extab.* .comment .note.*); }
}

ASSERT(SIZEOF(.data) == 0 && SIZEOF(.bss) == 0,
  "Installed apps cannot have static data: keep state on the stack or in the store.");
