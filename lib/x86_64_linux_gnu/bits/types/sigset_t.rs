// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/types/__sigset_t.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __sigset_t {
    pub __val: [usize; 1024 / (8 * size_of::<usize>())],
}
