//! Function pointers and pointers to members.
//!
//! A function pointer of C++ is an `Option<unsafe fn(..)>`, with `None` for null. In Rattle that is not the address of the function's first instruction, but
//! that of a record from which its callers take it. So its address is only good for comparing and for getting the same pointer back. Machine code and
//! C libraries need another address: `stub` in `machine_code.rs`, or an `extern "C"` function.

use crate::{Signature, plain, plain_address};

/// The address that stands for a function, and 0 for `None`. `P` is a function pointer or an `Option` of one.
#[inline(always)]
pub fn fn_address<P: Copy>(function: P) -> usize {
    unsafe { plain::transmute::<P, usize>(function) }
}

/// The function pointer of an address that `fn_address` gave, or that of machine code or a function of C, which is then called as C does it. For address 0, `P`
/// has to be an `Option`.
#[inline]
pub unsafe fn fn_from_address<P: Copy>(address: usize) -> P {
    plain::transmute::<usize, P>(plain_address(address, Signature::WORDS))
}

/// The same for a function with floats, which C has in other registers.
#[inline]
pub unsafe fn fn_from_address_with<P: Copy>(address: usize, signature: Signature) -> P {
    plain::transmute::<usize, P>(plain_address(address, signature))
}

/// An address in the place of a function pointer, for code that only takes the address from it again.
#[inline(always)]
pub unsafe fn fn_from_word<P: Copy>(address: usize) -> P {
    plain::transmute::<usize, P>(address)
}

/// A function pointer that isn't null, to call it. Rattle calls a function that it knows here directly, or inlines it. After a `transmute` alone it wouldn't,
/// and with `unwrap_unchecked` it would test the others for null.
#[inline(always)]
pub unsafe fn known<F: Copy>(function: Option<F>) -> F {
    match function {
        Some(function) => function,
        None => plain::transmute::<Option<F>, F>(function),
    }
}

/// A pointer to a member function: what to call, with `this` moved by `adjustment` bytes. For a virtual function, `function` is one that makes
/// the virtual call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberFn {
    function: Option<unsafe fn()>,
    adjustment: isize,
}

impl MemberFn {
    pub const NULL: MemberFn = MemberFn { function: None, adjustment: 0 };

    /// `F` is an `unsafe fn(*mut Class, ..)`.
    #[inline(always)]
    pub const fn new<F: Copy>(function: F) -> Self {
        MemberFn { function: unsafe { plain::transmute::<F, Option<unsafe fn()>>(function) }, adjustment: 0 }
    }

    /// The same function for a class in which its own class is a base at `offset`.
    #[inline(always)]
    pub const fn of_derived(self, offset: isize) -> Self {
        MemberFn { function: self.function, adjustment: self.adjustment.wrapping_add(offset) }
    }

    #[inline(always)]
    pub fn is_some(self) -> bool {
        self.function.is_some()
    }

    #[inline(always)]
    pub fn is_none(self) -> bool {
        self.function.is_none()
    }

    /// `==`
    #[inline(always)]
    pub fn is(self, other: Self) -> bool {
        fn_address(self.function) == fn_address(other.function) && (self.adjustment == other.adjustment || self.is_none())
    }

    /// What to call for `object`, if this isn't null.
    #[inline(always)]
    pub unsafe fn get<F: Copy, P>(self, _object: P) -> F {
        plain::transmute::<Option<unsafe fn()>, F>(self.function)
    }

    /// The `this` that the function gets.
    #[inline(always)]
    pub fn adjust<P: crate::Pointer>(self, object: P) -> P {
        P::make(crate::byte_offset(object.address(), self.adjustment))
    }
}

/// A pointer to a data member is its offset, and -1 for null.
#[inline(always)]
pub fn member_at<T, C>(object: *mut C, offset: isize) -> *mut T {
    object.cast::<u8>().wrapping_offset(offset).cast::<T>()
}
