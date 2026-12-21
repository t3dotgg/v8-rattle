// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/externalize-string-extension.cc, src/extensions/externalize-string-extension.h

use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_data::Data;
use crate::include::v8_extension::Extension;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::{ExternalOneByteStringResource, String, StringEncoding, Utf8Value};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_value::Value;
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::strings::snprintf;
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::base::vector::vector_of_with_size;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{ACQUIRE_LOAD, AllocationHint, AllocationType, EXTERNAL_POINTER_SLOT_SIZE, TAGGED_SIZE};
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, Handle_2, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::string;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_cons_string;
use crate::src::objects::name::Name;
use crate::src::objects::string::{ConsString, SeqOneByteString, SeqTwoByteString, StringShape};
use crate::src::objects::tagged::TaggedObject;
use crate::src::strings::owning_external_string_resource::{
    OwningExternalOneByteStringResource, OwningExternalStringResource,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::api::api::validate_callback_info_value};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalizeStringExtension {
    pub vptr: Ptr<rt::Table>,
    pub name: Ptr<i8>,
    pub source: Ptr<ExternalOneByteStringResource>,
    pub dep_count: i32,
    pub deps: Ptr<Ptr<i8>>,
    pub auto_enable: bool,
    pub buffer: [i8; 400],
}

impl ExternalizeStringExtension {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExternalizeStringExtensionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Extension::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(EXTERNALIZE_STRING_EXTENSION_VTABLE));
        Extension::construct(
            self,
            c"v8/externalize".p(),
            Self::build_source(self.buffer.p().cast(), rt::len(self.buffer.p())),
            0,
            Ptr::null(),
            -1,
        );
        self.m().vptr = Ptr::new(rt::table!(EXTERNALIZE_STRING_EXTENSION_VTABLE));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn externalize_plain(p0: *const FunctionCallbackInfo<Value>) { Self::externalize(Ptr::new(p0)) }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn create_externalizable_string_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::create_externalizable_string(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn create_externalizable_two_byte_string_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::create_externalizable_two_byte_string(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn is_one_byte_plain(p0: *const FunctionCallbackInfo<Value>) { Self::is_one_byte(Ptr::new(p0)) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalizeStringExtensionVtable {
    pub destroy: unsafe fn(*mut ExternalizeStringExtension),
    pub delete: unsafe fn(*mut ExternalizeStringExtension),
    pub get_native_function_template:
        unsafe fn(*mut ExternalizeStringExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

#[cfg(not(feature = "libv8.so"))]
pub static EXTERNALIZE_STRING_EXTENSION_VTABLE: rt::Const<(rt::VTable<ExternalizeStringExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ExternalizeStringExtensionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_native_function_template: |p0, p1, p2| unsafe {
                (*p0).get_native_function_template(Ptr::new(p1), rt::same_bytes(p2))
            },
        },
    },));

rt::derives!(ExternalizeStringExtension as Extension);

pub const MIN_ONE_BYTE_LENGTH: i32 = EXTERNAL_POINTER_SLOT_SIZE - TAGGED_SIZE + 1;

pub const MIN_TWO_BYTE_LENGTH: i32 =
    ((EXTERNAL_POINTER_SLOT_SIZE - TAGGED_SIZE) as usize / size_of::<u16>() + 1) as i32;

pub const MIN_ONE_BYTE_CACHED_LENGTH: i32 = 2 * EXTERNAL_POINTER_SLOT_SIZE - TAGGED_SIZE + 1;

pub const MIN_TWO_BYTE_CACHED_LENGTH: i32 =
    ((2 * EXTERNAL_POINTER_SLOT_SIZE - TAGGED_SIZE) as usize / size_of::<u16>() + 1) as i32;

impl ExternalizeStringExtension {
    pub unsafe fn build_source(buf: Ptr<i8>, size: usize) -> Ptr<i8> {
        snprintf(span::from_value(vector_of_with_size(buf, size)), c"native function externalizeString();native function createExternalizableString();native function createExternalizableTwoByteString();native function isOneByteString();let kExternalStringMinOneByteLength = %d;let kExternalStringMinTwoByteLength = %d;let kExternalStringMinOneByteCachedLength = %d;let kExternalStringMinTwoByteCachedLength = %d;".p(), rt::va!(MIN_ONE_BYTE_LENGTH, MIN_TWO_BYTE_LENGTH, MIN_ONE_BYTE_CACHED_LENGTH, MIN_TWO_BYTE_CACHED_LENGTH));
        buf
    }

    #[cfg(not(feature = "libv8.so"))]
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
                Some(Self::externalize_plain),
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
                Some(Self::create_externalizable_string_plain),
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
                Some(Self::create_externalizable_two_byte_string_plain),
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
            // DCHECK_EQ(strcmp(*v8::String::Utf8Value(isolate, str), "isOneByteString"), 0);
            FunctionTemplate::make(
                isolate,
                Some(Self::is_one_byte_plain),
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

pub unsafe fn has_external_forwarding_index(string: DirectHandle<string::String>) -> bool {
    if !string.is_shared() {
        return false;
    }
    let raw_hash = string.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
    Name::is_external_forwarding_index(raw_hash)
}

#[cfg(not(feature = "libv8.so"))]
impl ExternalizeStringExtension {
    pub unsafe fn externalize(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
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
                    resource.delete();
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
                    resource.delete();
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

pub unsafe fn copy_cons_string_to_old(
    isolate: Ptr<isolate::Isolate>,
    string: DirectHandle<ConsString>,
    encoding: StringEncoding,
) -> MaybeDirectHandle<string::String> {
    let first =
        <DirectHandle<string::String>>::from_handle(handle::<_, Handle_2<string::String>>(string.first(), isolate));
    let second =
        <DirectHandle<string::String>>::from_handle(handle::<_, Handle_2<string::String>>(string.second(), isolate));
    if matches!(encoding, StringEncoding::TWO_BYTE_ENCODING)
        && first.is_one_byte_representation()
        && second.is_one_byte_representation()
    {
        isolate.throw(TaggedObject::from_tagged_impl(isolate.factory().new_string_from_ascii_checked(c"Cannot create externalizable two-byte string from one-byte ConsString. Create at least one part of the ConsString with createExternalizableTwoByteString()".p(), AllocationType::Young).deref().base.base), Ptr::null(), false);
        return MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
    }
    isolate.factory().new_cons_string_left_direct_handle(first, second, AllocationType::Old)
}

pub unsafe fn create_externalizable_string(
    isolate: Ptr<Isolate>,
    string: DirectHandle<string::String>,
    encoding: StringEncoding,
) -> MaybeDirectHandle<string::String> {
    let i_isolate = isolate.cast::<isolate::Isolate>();
    // DCHECK_IMPLIES(encoding == v8::String::Encoding::ONE_BYTE_ENCODING, string->is_one_byte_representation());
    if string.supports_externalization(encoding) {
        return MaybeDirectHandle::from_direct_handle(string);
    }
    // Return the string if it is already externalized.
    if StringShape::new(string.deref()).is_external() {
        return MaybeDirectHandle::from_direct_handle(string);
    }
    // Read-only strings are never externalizable. Don't try to copy them as
    // some parts of the code might rely on some strings being in RO space (i.e.
    // empty string).
    if HeapLayout::in_read_only_space(string.deref().base) {
        isolate.throw_error::<42, 42>(Ptr::new(rt::literal(b"Read-only strings cannot be externalized.\0")));
        return MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
    }
    // Special handling for ConsStrings, as the ConsString -> ExternalString
    // migration is special for GC (Tagged pointers to Untagged pointers).
    // Skip if the ConsString is flat, as we won't be guaranteed a string in old
    // space in that case. Note that this is also true for non-canonicalized
    // ConsStrings that TurboFan might create (the first part is empty), so we
    // explicitly check for that case as well.
    if is_cons_string(string.deref().base)
        && !string.is_flat()
        && cast::<ConsString, string::String, _, DirectHandle<ConsString>>(string).first().length() != 0
    {
        let mut result = <DirectHandle<string::String>>::new();
        if copy_cons_string_to_old(i_isolate, cast::<ConsString, string::String, _, _>(string), encoding)
            .to_handle(result.p())
        {
            // DCHECK_IMPLIES(!i_isolate->is_executing_api_interrupt(), result->supports_externalization(encoding));
            return MaybeDirectHandle::from_direct_handle(result);
        } else {
            return MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
    }
    // All other strings can be implicitly flattened.
    if matches!(encoding, StringEncoding::ONE_BYTE_ENCODING) {
        let maybe_result = MaybeDirectHandle::from_maybe_handle(i_isolate.factory().new_raw_one_byte_string(
            string.length(),
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut result = <DirectHandle<SeqOneByteString>>::new();
        if maybe_result.to_handle(result.p()) {
            let no_gc = DisallowGarbageCollection::new();
            string::String::write_to_flat(string.deref(), result.get_chars(no_gc), 0, string.length());
            rt::dcheck!(
                !!i_isolate.is_executing_api_interrupt() || string::String::supports_externalization(&result, encoding)
            );
            return MaybeDirectHandle::from_direct_handle_seq_one_byte_string(result);
        }
    } else {
        let maybe_result = MaybeDirectHandle::from_maybe_handle(i_isolate.factory().new_raw_two_byte_string(
            string.length(),
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut result = <DirectHandle<SeqTwoByteString>>::new();
        if maybe_result.to_handle(result.p()) {
            let no_gc = DisallowGarbageCollection::new();
            string::String::write_to_flat(string.deref(), result.get_chars(no_gc), 0, string.length());
            rt::dcheck!(
                !!i_isolate.is_executing_api_interrupt() || string::String::supports_externalization(&result, encoding)
            );
            return MaybeDirectHandle::from_direct_handle_seq_two_byte_string(result);
        }
    }
    isolate.throw_error::<24, 24>(Ptr::new(rt::literal(b"Unable to create string\0")));
    MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE)
}

impl ExternalizeStringExtension {
    pub unsafe fn create_externalizable_string(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() < 1 || !info.index(0).is_string() {
            info.get_isolate().throw_error::<66, 66>(Ptr::new(rt::literal(
                b"First parameter to createExternalizableString() must be a string.\0",
            )));
            return;
        }
        let isolate = info.get_isolate();
        let string = Utils::open_direct_handle_string(info.index(0).as_string().deref());
        let encoding: StringEncoding = if string.is_one_byte_representation() {
            StringEncoding::ONE_BYTE_ENCODING
        } else {
            StringEncoding::TWO_BYTE_ENCODING
        };
        let maybe_result = create_externalizable_string(isolate, string, encoding);
        let mut result = <DirectHandle<string::String>>::new();
        if maybe_result.to_handle(result.p()) {
            rt::dcheck!(!isolate.has_pending_exception());
            Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_string(result));
            // DCHECK(isolate->has_pending_exception());
        }
    }

    pub unsafe fn create_externalizable_two_byte_string(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() < 1 || !info.index(0).is_string() {
            info.get_isolate().throw_error::<66, 66>(Ptr::new(rt::literal(
                b"First parameter to createExternalizableString() must be a string.\0",
            )));
            return;
        }
        let isolate = info.get_isolate();
        let string = Utils::open_direct_handle_string(info.index(0).as_string().deref());
        let maybe_result = create_externalizable_string(isolate, string, StringEncoding::TWO_BYTE_ENCODING);
        let mut result = <DirectHandle<string::String>>::new();
        if maybe_result.to_handle(result.p()) {
            rt::dcheck!(!isolate.has_pending_exception());
            Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_string(result));
            // DCHECK(isolate->has_pending_exception());
        }
    }

    pub unsafe fn is_one_byte(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() != 1 || !info.index(0).is_string() {
            info.get_isolate().throw_error::<53, 53>(Ptr::new(rt::literal(
                b"isOneByteString() requires a single string argument.\0",
            )));
            return;
        }
        let is_one_byte =
            Utils::open_direct_handle_string(info.index(0).as_string().deref()).is_one_byte_representation();
        Ptr::to(&mut info.get_return_value()).set_bool(is_one_byte);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/extensions/externalize_string_extension.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
