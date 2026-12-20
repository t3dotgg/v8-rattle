// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/custom-space.h
// What libv8.so has in another form than include/cppgc/custom_space.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceBaseVtable {
    pub destroy: unsafe extern "C" fn(*mut CustomSpaceBase),
    pub delete: unsafe extern "C" fn(*mut CustomSpaceBase),
    pub get_custom_space_index: unsafe extern "C" fn(*const CustomSpaceBase) -> usize,
    pub is_compactable: unsafe extern "C" fn(*const CustomSpaceBase) -> bool,
}

unsafe extern "C" fn custom_space_base_vtable_destroy(p0: *mut CustomSpaceBase) { CustomSpaceBase::destroy(p0) }

unsafe extern "C" fn custom_space_base_vtable_delete(p0: *mut CustomSpaceBase) {
    CustomSpaceBase::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn custom_space_base_vtable_get_custom_space_index(p0: *const CustomSpaceBase) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn custom_space_base_vtable_is_compactable(p0: *const CustomSpaceBase) -> bool { rt::pure_virtual() }

pub static CUSTOM_SPACE_BASE_VTABLE: rt::Const<(rt::VTable<CustomSpaceBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpaceBaseVtable {
        destroy: custom_space_base_vtable_destroy,
        delete: custom_space_base_vtable_delete,
        get_custom_space_index: custom_space_base_vtable_get_custom_space_index,
        is_compactable: custom_space_base_vtable_is_compactable,
    },
},));

impl<ConcreteCustomSpace: Copy> CustomSpace<ConcreteCustomSpace> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpaceBase::destroy(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn get_custom_space_index<const N: usize>(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(N)
    }

    #[inline]
    pub unsafe fn is_compactable<const N: bool>(this: *const Self) -> bool { N }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceVtable<ConcreteCustomSpace> {
    pub destroy: unsafe extern "C" fn(*mut CustomSpace<ConcreteCustomSpace>),
    pub delete: unsafe extern "C" fn(*mut CustomSpace<ConcreteCustomSpace>),
    pub get_custom_space_index: unsafe extern "C" fn(*const CustomSpace<ConcreteCustomSpace>) -> usize,
    pub is_compactable: unsafe extern "C" fn(*const CustomSpace<ConcreteCustomSpace>) -> bool,
    pub _of: std::marker::PhantomData<ConcreteCustomSpace>,
}
