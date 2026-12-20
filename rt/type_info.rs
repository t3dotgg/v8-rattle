//! `typeid` and `dynamic_cast`, for the units that are compiled with RTTI: of V8 only Torque and the debug helper.
//!
//! In front of its functions, a table of virtual functions has a pointer to the class's `TypeInfo`, and the way from this part of an object to its start.
//! In tables that a unit without RTTI made it is null.

use crate::{c_void, gap};

/// `std::type_info`, and for a class with bases what C++ derives from it. The address of the type's name tells it from others. The layout is C++'s.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfo<B = ()> {
    /// Of what form `bases` is. In C++ it is a pointer to the virtual functions of one of three classes, which nothing here calls.
    kind: usize,
    name: *const i8,
    bases: B,
}

const NO_BASE: usize = 0;
const ONE_BASE: usize = 1;
const MANY_BASES: usize = 2;

impl TypeInfo {
    /// With the name that C++ has for the type in object files.
    pub const fn new(name: &'static core::ffi::CStr) -> Self {
        TypeInfo { kind: NO_BASE, name: name.as_ptr(), bases: () }
    }

    /// A class with one public base, at its start.
    pub const fn with_base(name: &'static core::ffi::CStr, base: *const TypeInfo) -> TypeInfo<*const TypeInfo> {
        TypeInfo { kind: ONE_BASE, name: name.as_ptr(), bases: base }
    }

    /// `twice` says whether a class is a base more than once: 1, as different parts, 2, as the same virtual one.
    pub const fn with_bases<const N: usize>(name: &'static core::ffi::CStr, twice: u32, all: [BaseInfo; N]) -> TypeInfo<Bases<N>> {
        TypeInfo { kind: MANY_BASES, name: name.as_ptr(), bases: Bases { twice, count: N as u32, all } }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bases<const N: usize> {
    twice: u32,
    count: u32,
    all: [BaseInfo; N],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseInfo {
    class: *const TypeInfo,
    place: isize,
}

impl BaseInfo {
    const VIRTUAL: isize = 1;
    const PUBLIC: isize = 2;

    /// A base that starts so many bytes into the class.
    pub const fn at(class: *const TypeInfo, bytes: isize, is_public: bool) -> Self {
        BaseInfo { class, place: bytes << 8 | if is_public { Self::PUBLIC } else { 0 } }
    }

    /// A virtual one. Where it is stands in the object's table, so many bytes from where its pointer points.
    pub const fn virtual_at(class: *const TypeInfo, bytes: isize, is_public: bool) -> Self {
        BaseInfo { class, place: bytes << 8 | Self::VIRTUAL | if is_public { Self::PUBLIC } else { 0 } }
    }
}

/// `dynamic_cast<void *>(part)`: the object that it is a part of.
pub unsafe fn whole_object(part: *const c_void) -> *mut c_void {
    if part.is_null() {
        return core::ptr::null_mut();
    }
    let table = *part.cast::<*const isize>();
    part.cast::<u8>().offset(*table.sub(2)).cast_mut().cast()
}

/// `typeid(*part)`: what the object is that it is a part of.
pub unsafe fn type_of_whole(part: *const c_void) -> *const TypeInfo {
    if part.is_null() {
        gap::<()>("std::bad_typeid");
    }
    let found = *(*part.cast::<*const *const TypeInfo>()).sub(1);
    // In swap mode it is C++'s own, where `kind` is that pointer.
    if found.is_null() || ((*found).kind > MANY_BASES && !cfg!(feature = "swap")) {
        gap::<()>("typeid of an object whose class was compiled without RTTI, or by a library");
    }
    found
}

/// A part of an object, if it is the only one of its kind.
struct Found {
    at: *const c_void,
    is_public: bool,
    is_one_of_many: bool,
}

impl Found {
    const NOTHING: Found = Found { at: core::ptr::null(), is_public: false, is_one_of_many: false };

    /// A virtual base is found on each way to it.
    fn add(&mut self, at: *const c_void, is_public: bool) {
        self.is_one_of_many |= !self.at.is_null() && self.at != at;
        self.is_public |= is_public;
        self.at = at;
    }

    fn get(&self) -> Option<*const c_void> {
        (!self.at.is_null() && self.is_public && !self.is_one_of_many).then_some(self.at)
    }
}

/// Calls `see(class, place, whether all may see it)` for an object and all of its bases.
unsafe fn walk<F: FnMut(*const TypeInfo, *const c_void, bool)>(class: *const TypeInfo, at: *const c_void, is_public: bool, see: &mut F) {
    see(class, at, is_public);
    if (*class).kind == ONE_BASE {
        walk((*class.cast::<TypeInfo<*const TypeInfo>>()).bases, at, is_public, see);
    } else if (*class).kind == MANY_BASES {
        let bases = &raw const (*class.cast::<TypeInfo<Bases<0>>>()).bases;
        for i in 0..(*bases).count as usize {
            let base = *(&raw const (*bases).all).cast::<BaseInfo>().add(i);
            let bytes = base.place >> 8;
            let by = if base.place & BaseInfo::VIRTUAL != 0 { *(*at.cast::<*const u8>()).offset(bytes).cast::<isize>() } else { bytes };
            walk(base.class, at.cast::<u8>().offset(by).cast(), is_public && base.place & BaseInfo::PUBLIC != 0, see);
        }
    }
}

#[cfg(feature = "swap")]
pub use crate::swap::dynamic_cast;

/// `dynamic_cast<To *>(part)`, where `part` is a `From *`: the `To` that this part belongs to, or else the only one of the whole object. Or null.
#[cfg(not(feature = "swap"))]
pub unsafe fn dynamic_cast(part: *const c_void, from: *const TypeInfo, to: *const TypeInfo) -> *mut c_void {
    if part.is_null() {
        return core::ptr::null_mut();
    }
    let (mut around, mut beside, mut is_seen) = (Found::NOTHING, Found::NOTHING, false);
    walk(type_of_whole(part), whole_object(part), true, &mut |class, at, is_public| {
        is_seen |= is_public && class == from && at == part;
        if class != to {
            return;
        }
        beside.add(at, is_public);
        walk(to, at, true, &mut |class, inner, is_public| {
            if class == from && inner == part {
                around.add(at, is_public);
            }
        });
    });
    around.get().or(if is_seen { beside.get() } else { None }).unwrap_or(core::ptr::null()).cast_mut()
}

/// `dynamic_cast<To &>(part)`
pub unsafe fn dynamic_cast_ref(part: *const c_void, from: *const TypeInfo, to: *const TypeInfo) -> *mut c_void {
    let found = dynamic_cast(part, from, to);
    if found.is_null() {
        gap::<()>("std::bad_cast");
    }
    found
}
