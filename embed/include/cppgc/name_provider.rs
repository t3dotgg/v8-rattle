// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/name-provider.h
// What libv8.so has in another form than include/cppgc/name_provider.rs, or alone.

use super::*;

/// NameProvider allows for providing a human-readable name for garbage-collected
/// objects.
///
/// There's two cases of names to distinguish:
/// a. Explicitly specified names via using NameProvider. Such names are always
///   preserved in the system.
/// b. Internal names that Oilpan infers from a C++ type on the class hierarchy
///   of the object. This is not necessarily the type of the actually
///   instantiated object.
///
/// Depending on the build configuration, Oilpan may hide names, i.e., represent
/// them with k_hidden_name, of case b. to avoid exposing internal details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameProvider {
    pub vptr: *const rt::Table,
}

impl NameProvider {
    /// Indicating whether the build supports extracting C++ names as object names.
    ///
    /// @returns true if C++ names should be hidden and represented by k_hidden_name.
    #[inline]
    pub unsafe fn supports_cpp_class_names_as_object_names() -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameProviderVtable {
    pub destroy: unsafe extern "C" fn(*mut NameProvider),
    pub delete: unsafe extern "C" fn(*mut NameProvider),
    pub get_human_readable_name: unsafe extern "C" fn(*const NameProvider) -> *const i8,
}

unsafe extern "C" fn name_provider_vtable_destroy(p0: *mut NameProvider) { NameProvider::destroy(p0) }

unsafe extern "C" fn name_provider_vtable_delete(p0: *mut NameProvider) {
    NameProvider::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn name_provider_vtable_get_human_readable_name(p0: *const NameProvider) -> *const i8 {
    rt::pure_virtual()
}

pub static NAME_PROVIDER_VTABLE: rt::Const<(rt::VTable<NameProviderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NameProviderVtable {
        destroy: name_provider_vtable_destroy,
        delete: name_provider_vtable_delete,
        get_human_readable_name: name_provider_vtable_get_human_readable_name,
    },
},));
