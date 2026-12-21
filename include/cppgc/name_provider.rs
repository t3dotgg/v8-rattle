// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/name-provider.h

use std::ptr;
use rt::{Place as _, Ptr, Text as _};

#[cfg(not(feature = "libv8.so"))]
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
    pub vptr: Ptr<rt::Table>,
}

impl NameProvider {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(NAME_PROVIDER_VTABLE)) } }
}

#[cfg(not(feature = "libv8.so"))]
/// Name that is used when hiding internals.
pub static HIDDEN_NAME: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"InternalNode"));

#[cfg(not(feature = "libv8.so"))]
/// Name that is used in case compiler support is missing for composing a name
/// from C++ types.
pub static NO_NAME_DEDUCIBLE: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"<No name>"));

impl NameProvider {
    #[cfg(not(feature = "libv8.so"))]
    /// Indicating whether the build supports extracting C++ names as object names.
    ///
    /// @returns true if C++ names should be hidden and represented by HIDDEN_NAME.
    #[inline]
    pub unsafe fn supports_cpp_class_names_as_object_names() -> bool { true }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// Specifies a name for the garbage-collected object. Such names will never
    /// be hidden, as they are explicitly specified by the user of this API.
    ///
    /// Implementations of this function must not allocate garbage-collected
    /// objects or otherwise modify the cppgc heap.
    ///
    /// V8 may call this function while generating a heap snapshot or at other
    /// times. If V8 is currently generating a heap snapshot (according to
    /// HeapProfiler::is_taking_snapshot), then the returned string must stay alive
    /// until the snapshot generation has completed. Otherwise, the returned string
    /// must stay alive forever. If you need a place to store a temporary string
    /// during snapshot generation, use HeapProfiler::copy_name_for_heap_snapshot.
    ///
    /// @returns a human readable name for the object.
    #[inline(always)]
    pub unsafe fn get_human_readable_name(&self) -> Ptr<i8> {
        Ptr::new(((*self.p().cast::<Ptr<NameProviderVtable>>()).get_human_readable_name)(self.p().raw()))
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameProviderVtable {
    pub destroy: unsafe fn(*mut NameProvider),
    pub delete: unsafe fn(*mut NameProvider),
    pub get_human_readable_name: unsafe fn(*const NameProvider) -> *const i8,
}

#[cfg(not(feature = "libv8.so"))]
pub static NAME_PROVIDER_VTABLE: rt::Const<(rt::VTable<NameProviderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NameProviderVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_human_readable_name: |p0| rt::pure_virtual(),
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/name_provider.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
