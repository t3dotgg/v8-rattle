//! What only the output of cpp2rt uses: tables of virtual functions, and variables of libraries.

use crate::{Global, Made, MadeConst, TypeInfo, c_void, made, made_const};

/// A table of virtual functions as C++ lays it out: the pointer in an object goes to `slots`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VTable<T> {
    /// From this part of an object to its start.
    pub offset_to_top: isize,
    /// Null without RTTI.
    pub type_info: *const TypeInfo,
    pub slots: T,
}

unsafe impl<T> Sync for VTable<T> {}

/// The same for a class with virtual bases. The numbers in front, in C++'s order, are how far casts to them and calls through them have to move.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VTableOf<T, const N: usize> {
    pub offsets: [isize; N],
    pub offset_to_top: isize,
    /// Null without RTTI.
    pub type_info: *const TypeInfo,
    pub slots: T,
}

unsafe impl<T, const N: usize> Sync for VTableOf<T, N> {}

/// What an object points to: `rt::table!(SQUARE_VTABLE)`. For another base that has a table of its own it is the one at that place, `rt::table!(SQUARE_VTABLE, 1)`.
#[macro_export]
macro_rules! table {
    ($all:expr) => {
        $crate::table!($all, 0)
    };
    ($all:expr, $at:tt) => {
        &raw const ($all.0).$at.slots as *const $crate::Table
    };
}

/// A virtual base of `object`: how far away it is says word `at` of the object's table.
#[inline(always)]
pub unsafe fn virtual_base<T, Base>(object: *mut T, at: isize) -> *mut Base {
    let table = *object.cast::<*const isize>();
    object.cast::<u8>().offset(*table.offset(at)).cast::<Base>()
}

#[inline(always)]
pub unsafe fn virtual_base_const<T, Base>(object: *const T, at: isize) -> *const Base {
    virtual_base::<T, Base>(object.cast_mut(), at)
}

/// A variable that a library defines. Rust can't name it, so a function of C gives its address.
pub struct Extern<T> {
    address: unsafe extern "C" fn() -> *mut c_void,
    known: Global<*mut T>,
}

unsafe impl<T> Sync for Extern<T> {}

impl<T> Extern<T> {
    pub const fn new(address: unsafe extern "C" fn() -> *mut c_void) -> Self {
        Extern { address, known: Global::new(core::ptr::null_mut()) }
    }

    #[inline(always)]
    pub fn p(&self) -> Made<T> {
        let known = unsafe { crate::atomic_load_undivided(crate::Pointer::address(self.known.p())) };
        made(if known.is_null() { self.find() } else { known })
    }

    // Several threads may do this at once, and find the same.
    #[cold]
    #[inline(never)]
    fn find(&self) -> *mut T {
        unsafe {
            let found = (self.address)().cast::<T>();
            crate::atomic_store(self.known.p(), found, crate::RELAXED);
            found
        }
    }
}

impl<T> core::ops::Deref for Extern<T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        unsafe { &*crate::Pointer::address(self.p()) }
    }
}

/// The same for a constant.
pub struct ExternConst<T>(Extern<T>);

impl<T> ExternConst<T> {
    pub const fn new(address: unsafe extern "C" fn() -> *mut c_void) -> Self {
        ExternConst(Extern::new(address))
    }

    #[inline]
    pub fn p(&self) -> MadeConst<T> {
        self.0.p()
    }
}

/// The same for a `thread_local` one, which has another place in each thread.
pub struct ExternLocal<T> {
    address: unsafe extern "C" fn() -> *mut c_void,
    _of: core::marker::PhantomData<*mut T>,
}

unsafe impl<T> Sync for ExternLocal<T> {}

impl<T> ExternLocal<T> {
    pub const fn new(address: unsafe extern "C" fn() -> *mut c_void) -> Self {
        ExternLocal { address, _of: core::marker::PhantomData }
    }

    #[inline]
    pub fn p(&self) -> Made<T> {
        made(unsafe { (self.address)().cast::<T>() })
    }
}

/// A constant in a section that has a name, `__attribute__((section("..")))`, or one of the section's ends. `cpp2rt` makes an array of each
/// section, and this is a place in it.
pub struct InSection<T>(*const T);

unsafe impl<T> Sync for InSection<T> {}

impl<T> InSection<T> {
    /// `all` has every constant of the section.
    pub const fn new<Element, const N: usize>(all: MadeConst<[Element; N]>, index: usize) -> Self {
        InSection(unsafe { crate::pointer::plain(all).cast::<Element>().add(index).cast() })
    }

    #[inline(always)]
    pub fn p(&self) -> MadeConst<T> {
        made_const(self.0)
    }
}

/// What a type has for a trait is a function that is there already: `forward!(Vector<u8> as Length: length(this: *mut Self) -> usize = Vector::<u8>::size)`.
#[macro_export]
macro_rules! forward {
    ($type:ty as $trait:path: $name:ident() -> $result:ty = &$value:expr) => {
        impl $trait for $type {
            #[inline(always)]
            unsafe fn $name() -> $result { &$value }
        }
    };
    ($type:ty as $trait:path: $name:ident() -> $result:ty = const $value:expr) => {
        impl $trait for $type {
            #[inline(always)]
            unsafe fn $name() -> $result { $value }
        }
    };
    ($type:ty as $trait:path: $name:ident($($argument:ident: $of:ty),*) $(-> $result:ty)? = $function:expr) => {
        impl $trait for $type {
            #[inline(always)]
            unsafe fn $name($($argument: $of),*) $(-> $result)? { $function($($argument),*) }
        }
    };
    ($type:ty as $trait:path: $name:ident(&self $(, $argument:ident: $of:ty)*) $(-> $result:ty)? = $function:expr) => {
        impl $trait for $type {
            #[inline(always)]
            unsafe fn $name(&self $(, $argument: $of)*) $(-> $result)? { $function(self $(, $argument)*) }
        }
    };
    // The trait's method takes a reference for all types, and this type's own takes the value.
    ($type:ty as $trait:path: $name:ident(self $(, $argument:ident: $of:ty)*) $(-> $result:ty)? = $function:expr) => {
        impl $trait for $type {
            #[inline(always)]
            unsafe fn $name(&self $(, $argument: $of)*) $(-> $result)? { $function(*self $(, $argument)*) }
        }
    };
}
