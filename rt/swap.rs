//! Swap mode: translated functions inside of a program that clang compiled (docs/swap.md).
//!
//! Such a program is linked at a fixed address, so everything of it that a function of ours needs has an address that cpp2rt knows: functions, variables,
//! tables of virtual functions. A function pointer is C's there, the address of the code, also inside of Rust's `Option<unsafe fn(..)>`. So nothing may call
//! such a pointer but the functions here.
//!
//! What a C++ program calls runs on its own stack, with whatever is in the registers r14 and r15, which Rattle has for its thread locals and its stack's
//! limit. So nothing in swap mode may use Rattle's thread locals, its heap, `std`, or an `extern "C"` function.
//!
//! A C function that takes and gives only words is called as a function of Rattle: both have the same registers for them, and the same place on the stack.
//! Where floats are among them, a stub is between the two (tools/swap/link.py).

use crate::{Made, MadeConst, c_void, made, made_const, plain};
use core::marker::PhantomData;

/// Where tools/swap/native.c puts the addresses of the functions that this crate calls.
pub const HELPERS: usize = 0x54f0_0000_0000;

/// The place of one of them.
#[inline(always)]
pub const fn helper(number: usize) -> usize {
    HELPERS + 8 * number
}

/// `__builtin_assume`, which other builds leave out: what C++ only promises to its compiler is checked here.
#[inline(always)]
pub fn assume(condition: bool) {
    if !condition {
        crate::trap();
    }
}

/// What a function pointer of Rattle points to: the word before it is the code's address.
#[repr(C)]
pub struct Record([usize; 2]);

impl Record {
    pub const fn new(code: usize) -> Self {
        Record([code, 0])
    }

    #[inline(always)]
    pub unsafe fn get<F: Copy>(&'static self) -> F {
        plain::transmute::<*const usize, F>((&raw const self.0).cast::<usize>().add(1))
    }
}

/// `rt::code_at!(0x550000001230, unsafe fn(usize) -> usize)` is that function of the program.
#[macro_export]
macro_rules! code_at {
    ($address:expr, $type:ty) => {{
        static RECORD: $crate::swap::Record = $crate::swap::Record::new($address);
        RECORD.get::<$type>()
    }};
}

/// The function whose address is in the word at `slot`: in a table of virtual functions, or in the program's table of what it takes from libraries.
#[inline(always)]
pub unsafe fn code_in<F: Copy>(slot: usize) -> F {
    plain::transmute::<usize, F>(slot.wrapping_add(8))
}

/// `rt::call_code!(address, unsafe fn(usize) -> usize, x)` calls the function at an address that is only known now.
// The record must be there when the call reads it, which the compiler doesn't know: so the write is a volatile one.
#[macro_export]
macro_rules! call_code {
    ($address:expr, $type:ty $(, $given:expr)*) => {{
        let mut record = [0usize; 2];
        $crate::store_volatile((&raw mut record).cast::<usize>(), $address);
        $crate::swap::code_in::<$type>((&raw mut record) as usize)($($given),*)
    }};
}

/// A variable of the program.
pub struct Place<T>(usize, PhantomData<*mut T>);

unsafe impl<T> Sync for Place<T> {}

impl<T> Place<T> {
    pub const fn new(address: usize) -> Self {
        Place(address, PhantomData)
    }

    #[inline(always)]
    pub const fn p(&self) -> Made<T> {
        made(self.0 as *mut T)
    }
}

/// One that nothing writes to.
pub struct ConstPlace<T>(usize, PhantomData<*const T>);

unsafe impl<T> Sync for ConstPlace<T> {}

impl<T> ConstPlace<T> {
    pub const fn new(address: usize) -> Self {
        ConstPlace(address, PhantomData)
    }

    #[inline(always)]
    pub const fn p(&self) -> MadeConst<T> {
        made_const(self.0 as *const T)
    }

    /// For the code that gives it its value.
    #[inline(always)]
    pub const fn start(&self) -> *mut T {
        self.0 as *mut T
    }
}

/// A variable of a library: the program has its address in the word at this one.
pub struct Far<T>(usize, PhantomData<*mut T>);

unsafe impl<T> Sync for Far<T> {}

impl<T> Far<T> {
    pub const fn new(slot: usize) -> Self {
        Far(slot, PhantomData)
    }

    #[inline(always)]
    pub fn p(&self) -> Made<T> {
        made(unsafe { *(self.0 as *const *mut T) })
    }
}

/// A variable that each thread of the program has: its distance from the thread pointer.
pub struct Local<T>(isize, PhantomData<*mut T>);

unsafe impl<T> Sync for Local<T> {}

impl<T> Local<T> {
    pub const fn new(distance: isize) -> Self {
        Local(distance, PhantomData)
    }

    #[inline(always)]
    pub fn p(&self) -> Made<T> {
        made(unsafe { code_in::<unsafe fn() -> usize>(helper(0))().wrapping_add_signed(self.0) as *mut T })
    }
}

/// One that code starts at the first use in a thread: the program's function that does so, and gives the address.
pub struct Wrapped<T>(usize, PhantomData<*mut T>);

unsafe impl<T> Sync for Wrapped<T> {}

impl<T> Wrapped<T> {
    pub const fn new(function: usize) -> Self {
        Wrapped(function, PhantomData)
    }

    #[inline(always)]
    pub fn p(&self) -> Made<T> {
        made(unsafe { crate::call_code!(self.0, unsafe fn() -> usize) as *mut T })
    }
}

/// Whether a variable inside of a function has its value yet, as C++ keeps it.
pub struct Guard(usize);

impl Guard {
    pub const fn new(address: usize) -> Self {
        Guard(address)
    }

    /// Whether the caller has to make the value and then call `end`.
    #[inline(always)]
    pub fn begin(&self) -> bool {
        unsafe {
            let first = &*(self.0 as *const core::sync::atomic::AtomicU8);
            first.load(core::sync::atomic::Ordering::Acquire) == 0 && code_in::<unsafe fn(usize) -> usize>(helper(1))(self.0) as i32 != 0
        }
    }

    #[inline(always)]
    pub fn end(&self) {
        unsafe { code_in::<unsafe fn(usize) -> usize>(helper(2))(self.0) };
    }
}

/// The same where the compiler knew the value.
pub struct Done;

impl Done {
    #[inline(always)]
    pub fn begin(&self) -> bool {
        false
    }
    #[inline(always)]
    pub fn end(&self) {}
}

/// The address of the code of a function of ours, for C to call it. It has to be one of words.
#[inline(always)]
pub unsafe fn code_of(f: unsafe fn(usize) -> usize) -> usize {
    *plain::transmute::<unsafe fn(usize) -> usize, *const usize>(f).sub(1)
}

/// Destroys the object when the program ends.
pub unsafe fn at_exit<T>(object: *mut T, destroy: unsafe fn(*mut T)) {
    // C can't call `destroy` itself: that may find its types with what Rattle has in r10.
    struct Row(unsafe fn(*mut c_void), *mut c_void);
    unsafe fn run(row: usize) -> usize {
        let row = row as *const Row;
        ((*row).0)((*row).1);
        0
    }
    let row = operator_new(size_of::<Row>()).cast::<Row>();
    row.write(Row(crate::same_bytes(destroy), object.cast()));
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(3))(code_of(run), row as usize, 0);
}

#[inline(always)]
pub unsafe fn operator_new(size: usize) -> *mut c_void {
    code_in::<unsafe fn(usize) -> usize>(helper(8))(size) as *mut c_void
}
#[inline(always)]
pub unsafe fn operator_delete(p: *mut c_void) {
    code_in::<unsafe fn(usize) -> usize>(helper(9))(p as usize);
}
#[inline(always)]
pub unsafe fn operator_new_aligned(size: usize, align: usize) -> *mut c_void {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(10))(size, align) as *mut c_void
}
#[inline(always)]
pub unsafe fn operator_delete_aligned(p: *mut c_void, align: usize) {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(11))(p as usize, align);
}

/// With `std::nothrow`, whose address nobody looks at.
#[inline(always)]
pub unsafe fn new_nothrow(size: usize) -> *mut c_void {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(17))(size, HELPERS) as *mut c_void
}
#[inline(always)]
pub unsafe fn new_aligned_nothrow(size: usize, align: usize) -> *mut c_void {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(18))(size, align, HELPERS) as *mut c_void
}

/// Those for arrays.
#[inline(always)]
pub unsafe fn operator_new_array(size: usize) -> *mut c_void {
    code_in::<unsafe fn(usize) -> usize>(helper(20))(size) as *mut c_void
}
#[inline(always)]
pub unsafe fn operator_delete_array(p: *mut c_void) {
    code_in::<unsafe fn(usize) -> usize>(helper(21))(p as usize);
}
#[inline(always)]
pub unsafe fn operator_new_array_aligned(size: usize, align: usize) -> *mut c_void {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(22))(size, align) as *mut c_void
}
#[inline(always)]
pub unsafe fn operator_delete_array_aligned(p: *mut c_void, align: usize) {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(23))(p as usize, align);
}
#[inline(always)]
pub unsafe fn operator_new_array_nothrow(size: usize) -> *mut c_void {
    code_in::<unsafe fn(usize, usize) -> usize>(helper(24))(size, HELPERS) as *mut c_void
}
#[inline(always)]
pub unsafe fn operator_new_array_aligned_nothrow(size: usize, align: usize) -> *mut c_void {
    code_in::<unsafe fn(usize, usize, usize) -> usize>(helper(25))(size, align, HELPERS) as *mut c_void
}

/// `dynamic_cast<To *>(part)` by C++'s function, since the objects have C++'s type infos.
pub unsafe fn dynamic_cast(part: *const c_void, from: *const crate::TypeInfo, to: *const crate::TypeInfo) -> *mut c_void {
    if part.is_null() {
        return core::ptr::null_mut();
    }
    // -1: nothing is known about where the one is in the other.
    code_in::<unsafe fn(usize, usize, usize, usize) -> usize>(helper(19))(part as usize, from as usize, to as usize, usize::MAX) as *mut c_void
}

/// A function of the program as the value of a function pointer.
#[inline(always)]
pub const unsafe fn function<F: Copy>(address: usize) -> F {
    plain::transmute::<usize, F>(address)
}

/// A pointer to a member function as C++ has it: the address of its code, or 1 more than its place in the table of virtual functions.
#[inline(always)]
pub const fn member(function: usize, adjustment: isize) -> crate::MemberFn {
    unsafe { plain::transmute::<[usize; 2], crate::MemberFn>([function, adjustment as usize]) }
}

/// The code that such a pointer stands for. `object` is adjusted already.
#[inline(always)]
pub unsafe fn member_code<P>(f: crate::MemberFn, object: *const P) -> usize {
    let [function, _] = plain::transmute::<crate::MemberFn, [usize; 2]>(f);
    if function & 1 == 0 { function } else { *((*object.cast::<usize>()).wrapping_add(function).wrapping_sub(1) as *const usize) }
}

/// One function that takes the place of the program's: that one's address, ours, and what is between them or 0. tools/swap/native.c has the same.
#[repr(C)]
pub struct Row {
    at: usize,
    ours: Option<unsafe fn()>,
    stub: usize,
}

unsafe impl Sync for Row {}

impl Row {
    /// `ours` is a function of words.
    pub const fn new<F: Copy>(at: usize, stub: usize, ours: F) -> Self {
        Row { at, ours: unsafe { plain::transmute::<F, Option<unsafe fn()>>(ours) }, stub }
    }
}
