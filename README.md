cargo build --target x86_64-unknown-uefi
copy target\x86_64-unknown-uefi\debug\OxideOS.efi esp\EFI\BOOT\BOOTX64.EFI
qemu-system-x86_64.exe `                                                                                        
-drive if=pflash,format=raw,readonly=on,file="C:\Program Files\qemu\share\edk2-x86_64-code.fd" `
-drive format=raw,file=fat:rw:esp