// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/name-provider.h

/// *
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
/// them with HIDDEN_NAME, of case b. to avoid exposing internal details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameProvider {
    pub vptr: *const rt::Table,
}

impl NameProvider {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const NAME_PROVIDER_VTABLE.0.0.slots as *const rt::Table } }
}

/// *
/// Name that is used when hiding internals.
pub static HIDDEN_NAME: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"InternalNode"));

/// *
/// Name that is used in case compiler support is missing for composing a name
/// from C++ types.
pub static NO_NAME_DEDUCIBLE: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"<No name>"));

impl NameProvider {
    /// *
    /// Indicating whether the build supports extracting C++ names as object names.
    ///
    /// @returns true if C++ names should be hidden and represented by HIDDEN_NAME.
    #[inline]
    pub unsafe fn supports_cpp_class_names_as_object_names() -> bool { true }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameProviderVtable {
    pub destroy: unsafe fn(*mut NameProvider),
    pub delete: unsafe fn(*mut NameProvider),
    pub get_human_readable_name: unsafe fn(*const NameProvider) -> *const i8,
}

pub static NAME_PROVIDER_VTABLE: rt::Const<(rt::VTable<NameProviderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NameProviderVtable {
        destroy: NameProvider::destroy,
        delete: |p0| unsafe {
            NameProvider::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_human_readable_name: |p0| rt::pure_virtual(),
    },
},));
