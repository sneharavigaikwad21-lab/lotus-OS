# Makefile for Lotus OS

KERNEL_LIB = target/i686-lotus/release/libkernel.a
KERNEL_BIN = kernel.bin
USER_BIN = target/i686-lotus/release/userspace
ISO = lotus-os.iso

LINKER_SCRIPT = kernel/linker.ld

# Force 32-bit ELF linking and static linking
LDFLAGS = -m elf_i386 -static

.PHONY: all build_kernel build_userspace iso run clean

all: iso

iso: $(ISO)

build_kernel:
	cd kernel && cargo build --release --target ../i686-lotus.json -Z build-std=core,alloc,compiler_builtins
	ld $(LDFLAGS) -n -T $(LINKER_SCRIPT) -o $(KERNEL_BIN) $(KERNEL_LIB) --gc-sections -z max-page-size=0x1000

build_userspace:
	cd userspace && cargo build --release --target ../i686-lotus.json -Z build-std=core,alloc,compiler_builtins --config 'target.i686-lotus.rustflags = ["-C", "link-arg=-Tuserspace/linker.ld"]'

$(ISO): build_kernel build_userspace
	mkdir -p isodir/boot/grub
	cp $(KERNEL_BIN) isodir/boot/kernel.bin
	cp $(USER_BIN) isodir/boot/drivers.bin
	cp bootloader/grub.cfg isodir/boot/grub/grub.cfg
	grub-mkrescue -o $(ISO) isodir

run: $(ISO)
	qemu-system-i386 -cdrom $(ISO) -serial stdio -display none

clean:
	cargo clean
	rm -rf isodir $(ISO) $(KERNEL_BIN)
