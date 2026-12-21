// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/externalize-string-extension.cc, src/extensions/externalize-string-extension.h
// What libv8.so has in another form than src/extensions/externalize_string_extension.rs, or alone.

use super::*;
use crate::src::strings::owning_external_string_resource::{
    OwningExternalOneByteStringResourceVtable, OwningExternalStringResourceVtable,
};

impl ExternalizeStringExtension {
    pub unsafe extern "C" fn externalize_c(p0: *const FunctionCallbackInfo<Value>) { Self::externalize(Ptr::new(p0)) }

    pub unsafe extern "C" fn create_externalizable_string_c(p0: *const FunctionCallbackInfo<Value>) {
        Self::create_externalizable_string(Ptr::new(p0))
    }

    pub unsafe extern "C" fn create_externalizable_two_byte_string_c(p0: *const FunctionCallbackInfo<Value>) {
        Self::create_externalizable_two_byte_string(Ptr::new(p0))
    }

    pub unsafe extern "C" fn is_one_byte_c(p0: *const FunctionCallbackInfo<Value>) { Self::is_one_byte(Ptr::new(p0)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalizeStringExtensionVtable {
    pub destroy: unsafe extern "C" fn(*mut ExternalizeStringExtension),
    pub delete: unsafe extern "C" fn(*mut ExternalizeStringExtension),
    pub get_native_function_template: unsafe extern "C" fn(*mut ExternalizeStringExtension, *mut Isolate, u64) -> u64,
}

unsafe extern "C" fn externalize_string_extension_vtable_destroy(p0: *mut ExternalizeStringExtension) {
    (*p0).destroy()
}

unsafe extern "C" fn externalize_string_extension_vtable_delete(p0: *mut ExternalizeStringExtension) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn externalize_string_extension_vtable_get_native_function_template(
    p0: *mut ExternalizeStringExtension,
    p1: *mut Isolate,
    p2: u64,
) -> u64 {
    rt::same_bytes((*p0).get_native_function_template(Ptr::new(p1), rt::same_bytes(p2)))
}

pub static EXTERNALIZE_STRING_EXTENSION_VTABLE: rt::Const<(rt::VTable<ExternalizeStringExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ExternalizeStringExtensionVtable {
            destroy: externalize_string_extension_vtable_destroy,
            delete: externalize_string_extension_vtable_delete,
            get_native_function_template: externalize_string_extension_vtable_get_native_function_template,
        },
    },));

impl ExternalizeStringExtension {
    pub unsafe fn get_native_function_template(
        &self,
        isolate: Ptr<Isolate>,
        str_: Local<String>,
    ) -> Local<FunctionTemplate> {
        if {
            rt::object!(t = Utf8Value::construct(isolate, Local::from_local(str_)));
            strcmp((*t).deref_mut().raw(), c"externalizeString".as_ptr()) == 0
        } {
            FunctionTemplate::make(
                isolate,
                Some(Self::externalize_c),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )
        } else if {
            rt::object!(t = Utf8Value::construct(isolate, Local::from_local(str_)));
            strcmp((*t).deref_mut().raw(), c"createExternalizableString".as_ptr()) == 0
        } {
            FunctionTemplate::make(
                isolate,
                Some(Self::create_externalizable_string_c),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )
        } else if {
            rt::object!(t = Utf8Value::construct(isolate, Local::from_local(str_)));
            strcmp((*t).deref_mut().raw(), c"createExternalizableTwoByteString".as_ptr()) == 0
        } {
            FunctionTemplate::make(
                isolate,
                Some(Self::create_externalizable_two_byte_string_c),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )
        } else {
            FunctionTemplate::make(
                isolate,
                Some(Self::is_one_byte_c),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )
        }
    }
}

impl ExternalizeStringExtension {
    pub unsafe fn externalize(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() < 1 || !info.index(0).is_string() {
            info.get_isolate().throw_error::<57, 57>(Ptr::new(rt::literal(
                b"First parameter to externalizeString() must be a string.\0",
            )));
            return;
        }
        let string = Utils::open_direct_handle_string(info.index(0).as_string().deref());
        let externalize_as_one_byte = string.is_one_byte_representation();
        if !string.supports_externalization(if externalize_as_one_byte {
            StringEncoding::ONE_BYTE_ENCODING
        } else {
            StringEncoding::TWO_BYTE_ENCODING
        }) {
            // If the string is shared, testing with the combination of
            // --shared-string-table and --isolate in d8 may result in races to
            // externalize the same string. If GC is stressed in addition, this test
            // might fail as the string was already externalized (marked for
            // externalization by another thread and externalized during GC).
            if !StringShape::new(string.deref()).is_external() {
                info.get_isolate()
                    .throw_error::<41, 41>(Ptr::new(rt::literal(b"string does not support externalization.\0")));
            }
            return;
        }
        let result: bool;
        if externalize_as_one_byte {
            let resource = rt::new_at(
                rt::operator_new(size_of::<OwningExternalOneByteStringResource>())
                    .cast::<OwningExternalOneByteStringResource>(),
                OwningExternalOneByteStringResource::from_string(string.deref()),
            );
            synchronization_point!(string_view::of(c"ExternalizeStringExtensionMakeExternalOneByte"));
            result = Utils::to_local_string(string)
                .make_external_isolate_external_one_byte_string_resource(info.get_isolate(), resource.cast());
            if !result {
                if !resource.is_null() {
                    ((*resource.cast::<Ptr<OwningExternalOneByteStringResourceVtable>>()).delete)(resource.raw());
                }
            }
        } else {
            let resource = rt::new_at(
                rt::operator_new(size_of::<OwningExternalStringResource>()).cast::<OwningExternalStringResource>(),
                OwningExternalStringResource::from_string(string.deref()),
            );
            synchronization_point!(string_view::of(c"ExternalizeStringExtensionMakeExternalTwoByte"));
            result = Utils::to_local_string(string).make_external_isolate(info.get_isolate(), resource.cast());
            if !result {
                if !resource.is_null() {
                    ((*resource.cast::<Ptr<OwningExternalStringResourceVtable>>()).delete)(resource.raw());
                }
            }
        }
        // If the string is shared, testing with the combination of
        // --shared-string-table and --isolate in d8 may result in races to
        // externalize the same string. Those races manifest as externalization
        // sometimes failing if another thread won and already forwarded the string to
        // the external resource. Don't consider those races as failures.
        if !result && !has_external_forwarding_index(string) {
            info.get_isolate().throw_error::<28, 28>(Ptr::new(rt::literal(b"externalizeString() failed.\0")));
        }
    }
}
