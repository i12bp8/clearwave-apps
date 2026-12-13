/* SPDX-License-Identifier: Apache-2.0
 * Big ClearWave app (API level 4, `big = true`): runs in app mode, where the
 * radio restarts into a lean boot and loads the whole RAM image from
 * clearwave_core::app::CODE_BASE. Code, constants and initialised data are
 * stored in the slot; zero-initialised data is cleared by the radio.
 * Static variables are allowed. Keep the image within BIG_RAM_MAX (9 KiB);
 * the radio refuses an image that would leave less than 2 KiB of stack. */
MEMORY
{
  RAM (rwx) : ORIGIN = 0x20000000, LENGTH = 9K
}

ENTRY(cw_app_main);

SECTIONS
{
  .text ORIGIN(RAM) :
  {
    KEEP(*(.text.cw_app_main));
    *(.text .text.*);
    *(.rodata .rodata.*);
    . = ALIGN(4);
    *(.data .data.*);
    . = ALIGN(4);
  } > RAM

  .bss (NOLOAD) :
  {
    *(.bss .bss.* COMMON);
    . = ALIGN(4);
    /* The SDK's API pointer, for the panic screen. */
    __cw_api_slot = .;
    . += 4;
  } > RAM
  __cw_ram_end = .;

  /DISCARD/ : { *(.ARM.exidx .ARM.exidx.* .ARM.extab.* .comment .note.*); }
}

ASSERT(__cw_ram_end - ORIGIN(RAM) <= 9216, "A big app's RAM image is limited to 9 KiB.");
