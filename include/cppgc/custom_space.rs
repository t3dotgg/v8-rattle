// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/custom-space.h

/// *
/// Index identifying a custom space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceIndex {
    pub value: usize,
}

impl CustomSpaceIndex {
    /// NOLINT
    #[inline]
    pub unsafe fn new(value: usize) -> Self { Self { value } }
}

/// *
/// Top-level base class for custom spaces. Users must inherit from CustomSpace
/// below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceBase_vtable {
    pub destroy: unsafe fn(*mut CustomSpaceBase),
    pub delete: unsafe fn(*mut CustomSpaceBase),
    pub GetCustomSpaceIndex: unsafe fn(*const CustomSpaceBase) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const CustomSpaceBase) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceBase {
    pub vptr: *const rt::Table,
}

pub static CustomSpaceBase_VTABLE: rt::Const<(rt::VTable<CustomSpaceBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpaceBase_vtable {
        destroy: CustomSpaceBase::dtor,
        delete: |p0| unsafe {
            CustomSpaceBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCustomSpaceIndex: |p0| rt::pure_virtual(),
        IsCompactable: |p0| rt::pure_virtual(),
    },
},));

impl CustomSpaceBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const CustomSpaceBase_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// *
/// Base class custom spaces should directly inherit from. The class inheriting
/// from `CustomSpace` must define `kSpaceIndex` as unique space index. These
/// indices need for form a sequence starting at 0.
///
/// Example:
/// \code
/// class CustomSpace1 : public CustomSpace<CustomSpace1> {
/// public:
///  static constexpr CustomSpaceIndex kSpaceIndex = 0;
/// };
/// class CustomSpace2 : public CustomSpace<CustomSpace2> {
/// public:
///  static constexpr CustomSpaceIndex kSpaceIndex = 1;
/// };
/// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace<ConcreteCustomSpace> {
    pub base: CustomSpaceBase,
    pub _of: std::marker::PhantomData<ConcreteCustomSpace>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace_vtable<ConcreteCustomSpace> {
    pub destroy: unsafe fn(*mut CustomSpace<ConcreteCustomSpace>),
    pub delete: unsafe fn(*mut CustomSpace<ConcreteCustomSpace>),
    pub GetCustomSpaceIndex: unsafe fn(*const CustomSpace<ConcreteCustomSpace>) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const CustomSpace<ConcreteCustomSpace>) -> bool,
    pub _of: std::marker::PhantomData<ConcreteCustomSpace>,
}
