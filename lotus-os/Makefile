# Makefile for Lotus OS

KERNEL_DIR = kernel
KERNEL_BIN = $(KERNEL_DIR)/target/i686-unknown-none-gnu/release/libkernel.a
ISO_DIR = iso
BOOT_DIR = $(ISO_DIR)/boot
GRUB_DIR = $(BOOT_DIR)/grub
ISO_NAME = lotus-os.iso

.PHONY: all kernel iso run clean

all: iso

kernel:
	cd $(KERNEL_DIR) && RUST_TARGET_PATH=. cargo build --release --target i686-unknown-none-gnu.json -Z build-std=core,compiler_builtins,alloc

$(ISO_NAME): kernel
	mkdir -p $(GRUB_DIR)
	# Since cargo produces a library, we need to link it into an executable
	# We use ld to link the static lib with no std
	ld -n -T $(KERNEL_DIR)/linker.ld -o $(BOOT_DIR)/kernel.bin $(KERNEL_BIN)
	cp bootloader/grub.cfg $(GRUB_DIR)/grub.cfg
	grub-mkrescue -o $(ISO_NAME) $(ISO_DIR)

iso: $(ISO_NAME)

run: iso
	qemu-system-i386 -cdrom $(ISO_NAME)

clean:
	cd $(KERNEL_DIR) && cargo clean
	rm -rf $(ISO_DIR) $(ISO_NAME)
