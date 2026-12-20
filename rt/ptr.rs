//! Pointers.
//!
//! `p.offset(n)`, `p.add(n)` and `p.sub(n)` are C++'s `p + n` and `p - n`, `p.offset_from(q)` is `p - q`, and `<` compares addresses. `read_unaligned` and
//! `write_unaligned` are for packed fields. Here is the rest.
//!
//! PERF: Rattle keeps a local object in registers only if its address is used in ways that it can follow. A cast is one, and so is the address of a
//! field. Arithmetic with bytes isn't, not even with zero bytes, and neither is a test for null. So a distance of zero is a cast here.

/// `reinterpret_cast<T*>(reinterpret_cast<char*>(p) + n)`
#[inline(always)]
pub fn byte_offset<T, P>(p: *mut P, n: isize) -> *mut T {
    if n == 0 { p.cast::<T>() } else { p.cast::<u8>().wrapping_offset(n).cast::<T>() }
}

#[inline(always)]
pub fn byte_offset_const<T, P>(p: *const P, n: isize) -> *const T {
    if n == 0 { p.cast::<T>() } else { p.cast::<u8>().wrapping_offset(n).cast::<T>() }
}

/// The object whose member at offset `N` is at `p`: a `static_cast` to a derived class, or a thunk's adjustment.
#[inline(always)]
pub fn downcast<T, P>(p: *mut P, n: usize) -> *mut T {
    if n == 0 { p.cast::<T>() } else { p.cast::<u8>().wrapping_sub(n).cast::<T>() }
}

/// The same for a pointer that may be null.
#[inline(always)]
pub fn downcast_or_null<T, P>(p: *mut P, n: usize) -> *mut T {
    if n != 0 && p.is_null() { core::ptr::null_mut() } else { downcast(p, n) }
}

/// The base at offset `n` of the object at `p`, or null.
#[inline(always)]
pub fn upcast_or_null<T, P>(p: *mut P, n: usize) -> *mut T {
    if n != 0 && p.is_null() { core::ptr::null_mut() } else { byte_offset(p, n as isize) }
}

/// The base class that stands behind the first one, `First`, of an object: C++'s conversion to it where generic code doesn't know the object's class.
#[inline(always)]
pub unsafe fn base_after<First, Whole, Base>(p: *mut Whole) -> *mut Base { p.cast::<u8>().add(size_of::<First>()).cast::<Base>() }

/// `a - b`, in objects. The distance has to be a whole number of them, as in C++.
#[inline(always)]
pub fn ptr_diff<T>(a: *const T, b: *const T) -> isize {
    // PERF: `offset_from` rounds a distance that isn't. This is a shift for a power of two, and a product for all else.
    let bytes = (a as usize).wrapping_sub(b as usize) as isize;
    let shift = size_of::<T>().trailing_zeros();
    let odd = size_of::<T>().wrapping_shr(shift);
    bytes.wrapping_shr(shift).wrapping_mul(inverse(odd) as isize)
}

/// What an odd number has to be multiplied with to give 1, in 64 bits.
#[inline(always)]
const fn inverse(odd: usize) -> usize {
    let once = odd.wrapping_mul(2usize.wrapping_sub(odd.wrapping_mul(odd)));
    let twice = once.wrapping_mul(2usize.wrapping_sub(odd.wrapping_mul(once)));
    let thrice = twice.wrapping_mul(2usize.wrapping_sub(odd.wrapping_mul(twice)));
    let last = thrice.wrapping_mul(2usize.wrapping_sub(odd.wrapping_mul(thrice)));
    last.wrapping_mul(2usize.wrapping_sub(odd.wrapping_mul(last)))
}

/// Reads a `T` at any address.
#[inline(always)]
pub unsafe fn load<T: Copy, P>(p: *const P) -> T {
    p.cast::<T>().read_unaligned()
}

/// Writes a `T` to any address.
#[inline(always)]
pub unsafe fn store<T: Copy, P>(p: *mut P, value: T) {
    p.cast::<T>().write_unaligned(value)
}

/// `std::exchange`, and what `x++` needs.
#[inline(always)]
pub unsafe fn exchange<T: Copy>(p: *mut T, value: T) -> T {
    let old = *p;
    *p = value;
    old
}

/// `*const T` and `*mut T`.
pub trait Walk: Copy + PartialEq {
    type Of;
    fn following(self) -> Self;
    unsafe fn value(self) -> Self::Of
    where
        Self::Of: Copy;
}
macro_rules! walk {
    ($($pointer:ty)*) => { $(
        impl<T> Walk for $pointer {
            type Of = T;
            #[inline(always)]
            fn following(self) -> Self { self.wrapping_add(1) }
            #[inline(always)]
            unsafe fn value(self) -> T
            where
                T: Copy,
            {
                *self
            }
        }
    )* };
}
walk!(*const T *mut T);

pub struct Each<P> { at: P, end: P }
pub struct Values<P> { at: P, end: P }

/// `for (auto& x : v)` is `for x in rt::each(v.begin(), v.end())`: a pointer to each object.
#[inline(always)]
pub fn each<P: Walk>(begin: P, end: P) -> Each<P> { Each { at: begin, end } }

/// `for (auto x : v)`: a copy of each.
#[inline(always)]
pub fn values<P: Walk>(begin: P, end: P) -> Values<P> { Values { at: begin, end } }

/// The same for an array: `rt::each_in(&raw mut a)`.
#[inline(always)]
pub fn each_in<A: WalkArray>(array: A) -> Each<A::At> {
    let (at, end) = array.ends();
    Each { at, end }
}
#[inline(always)]
pub fn values_in<A: WalkArray>(array: A) -> Values<A::At> {
    let (at, end) = array.ends();
    Values { at, end }
}

/// How many elements an array has: `rt::len(&raw const a)`. The array itself isn't read.
#[inline(always)]
pub const fn len<A: WalkArray + Copy>(_array: A) -> usize { A::LEN }

/// A pointer to an array.
pub trait WalkArray {
    type At;
    const LEN: usize;
    fn ends(self) -> (Self::At, Self::At);
}
impl<T, const N: usize> WalkArray for *const [T; N] {
    type At = *const T;
    const LEN: usize = N;
    #[inline(always)]
    fn ends(self) -> (*const T, *const T) { (self.cast::<T>(), self.cast::<T>().wrapping_add(N)) }
}
impl<T, const N: usize> WalkArray for *mut [T; N] {
    type At = *mut T;
    const LEN: usize = N;
    #[inline(always)]
    fn ends(self) -> (*mut T, *mut T) { (self.cast::<T>(), self.cast::<T>().wrapping_add(N)) }
}

impl<P: Walk> Iterator for Each<P> {
    type Item = P;
    #[inline(always)]
    fn next(&mut self) -> Option<P> {
        if self.at == self.end {
            return None;
        }
        let at = self.at;
        self.at = at.following();
        Some(at)
    }
}

impl<P: Walk> Iterator for Values<P>
where
    P::Of: Copy,
{
    type Item = P::Of;
    #[inline(always)]
    fn next(&mut self) -> Option<P::Of> {
        if self.at == self.end {
            return None;
        }
        let at = self.at;
        self.at = at.following();
        Some(unsafe { at.value() })
    }
}
