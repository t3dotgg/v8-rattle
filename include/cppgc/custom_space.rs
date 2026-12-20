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
pub struct CustomSpaceBase {
    pub vptr: *const rt::Table,
}

impl CustomSpaceBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const CUSTOM_SPACE_BASE_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceBaseVtable {
    pub destroy: unsafe fn(*mut CustomSpaceBase),
    pub delete: unsafe fn(*mut CustomSpaceBase),
    pub get_custom_space_index: unsafe fn(*const CustomSpaceBase) -> CustomSpaceIndex,
    pub is_compactable: unsafe fn(*const CustomSpaceBase) -> bool,
}

pub static CUSTOM_SPACE_BASE_VTABLE: rt::Const<(rt::VTable<CustomSpaceBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpaceBaseVtable {
        destroy: CustomSpaceBase::destroy,
        delete: |p0| unsafe {
            CustomSpaceBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_custom_space_index: |p0| rt::pure_virtual(),
        is_compactable: |p0| rt::pure_virtual(),
    },
},));

/// *
/// Base class custom spaces should directly inherit from. The class inheriting
/// from `CustomSpace` must define `SPACE_INDEX` as unique space index. These
/// indices need for form a sequence starting at 0.
///
/// Example:
/// \code
/// class CustomSpace1 : public CustomSpace<CustomSpace1> {
/// public:
///  static constexpr CustomSpaceIndex SPACE_INDEX = 0;
/// };
/// class CustomSpace2 : public CustomSpace<CustomSpace2> {
/// public:
///  static constexpr CustomSpaceIndex SPACE_INDEX = 1;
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
pub struct CustomSpace_2<ConcreteCustomSpace> {
    pub destroy: unsafe fn(*mut CustomSpace<ConcreteCustomSpace>),
    pub delete: unsafe fn(*mut CustomSpace<ConcreteCustomSpace>),
    pub get_custom_space_index: unsafe fn(*const CustomSpace<ConcreteCustomSpace>) -> CustomSpaceIndex,
    pub is_compactable: unsafe fn(*const CustomSpace<ConcreteCustomSpace>) -> bool,
    pub _of: std::marker::PhantomData<ConcreteCustomSpace>,
}
