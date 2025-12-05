# Makefile for Lotus OS

KERNEL_DIR = kernel
KERNEL_BIN = $(KERNEL_DIR)/target/i686-unknown-none-gnu/release/libkernel.a
USERSPACE_DIR = userspace
USERSPACE_BIN = $(USERSPACE_DIR)/target/i686-unknown-linux-gnu/release/userspace
ISO_DIR = iso
BOOT_DIR = $(ISO_DIR)/boot
GRUB_DIR = $(BOOT_DIR)/grub
ISO_NAME = lotus-os.iso

.PHONY: all kernel userspace iso run clean

all: iso

kernel:
	cd $(KERNEL_DIR) && RUST_TARGET_PATH=. cargo build --release --target i686-unknown-none-gnu.json -Z build-std=core,compiler_builtins,alloc

userspace:
	cd $(USERSPACE_DIR) && RUSTFLAGS="-C panic=abort -C link-arg=-nostartfiles -C link-arg=-nodefaultlibs -C link-arg=-static" cargo build --release -Z build-std=core,alloc,compiler_builtins

$(ISO_NAME): kernel userspace
	mkdir -p $(GRUB_DIR)
	# Link kernel
	ld -m elf_i386 -n -T $(KERNEL_DIR)/linker.ld -o $(BOOT_DIR)/kernel.bin $(KERNEL_BIN)
	# Copy userspace drivers
	cp $(USERSPACE_BIN) $(BOOT_DIR)/drivers.bin
	cp bootloader/grub.cfg $(GRUB_DIR)/grub.cfg
	grub-mkrescue -o $(ISO_NAME) $(ISO_DIR)

iso: $(ISO_NAME)

run: iso
	qemu-system-i386 -cdrom $(ISO_NAME)

clean:
	cd $(KERNEL_DIR) && cargo clean
	cd $(USERSPACE_DIR) && cargo clean
	rm -rf $(ISO_DIR) $(ISO_NAME)
