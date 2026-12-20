// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/externalize-string-extension.cc, src/extensions/externalize-string-extension.h

use crate::imports::strcmp;
use crate::include::v8_data::Data;
use crate::include::v8_extension::Extension;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, String, StringEncoding, Utf8Value,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_value::Value;
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::strings::snprintf;
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{ACQUIRE_LOAD, AllocationHint, AllocationType, EXTERNAL_POINTER_SLOT_SIZE, TAGGED_SIZE};
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::string;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_cons_string;
use crate::src::objects::name::Name;
use crate::src::objects::string::{ConsString, SeqOneByteString, SeqTwoByteString, StringShape};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::strings::owning_external_string_resource::{
    OwningExternalOneByteStringResource, OwningExternalStringResource,
};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;
#[cfg(feature = "dchecks")]
use crate::{src::api::api::validate_callback_info_value};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalizeStringExtension {
    pub vptr: *const rt::Table,
    pub name: *const i8,
    pub source: *mut ExternalOneByteStringResource,
    pub dep_count: i32,
    pub deps: *mut *const i8,
    pub auto_enable: bool,
    pub buffer: [i8; 400],
}

impl ExternalizeStringExtension {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const ExternalizeStringExtensionVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Extension::destroy(this as *mut Extension); }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ExternalizeStringExtension as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ExternalizeStringExtension {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = rt::table!(EXTERNALIZE_STRING_EXTENSION_VTABLE);
        Extension::construct(
            this as *mut Extension,
            c"v8/externalize".as_ptr(),
            Self::build_source(&raw mut (*this).buffer as *mut i8, rt::len(&raw const (*this).buffer)),
            0,
            ptr::null_mut(),
            -1,
        );
        (*this).vptr = rt::table!(EXTERNALIZE_STRING_EXTENSION_VTABLE);
    }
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
            destroy: ExternalizeStringExtension::destroy,
            delete: |p0| unsafe {
                ExternalizeStringExtension::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_native_function_template: |p0, p1, p2| unsafe {
                ExternalizeStringExtension::get_native_function_template(p0, p1, rt::same_bytes(p2))
            },
        },
    },));

rt::forward!(ExternalizeStringExtension as Construct: construct(this: *mut Self) = Self::construct);

pub const MIN_ONE_BYTE_LENGTH: i32 = EXTERNAL_POINTER_SLOT_SIZE - TAGGED_SIZE + 1;

pub const MIN_TWO_BYTE_LENGTH: i32 =
    ((EXTERNAL_POINTER_SLOT_SIZE - TAGGED_SIZE) as usize / size_of::<u16>() + 1) as i32;

pub const MIN_ONE_BYTE_CACHED_LENGTH: i32 = 2 * EXTERNAL_POINTER_SLOT_SIZE - TAGGED_SIZE + 1;

pub const MIN_TWO_BYTE_CACHED_LENGTH: i32 =
    ((2 * EXTERNAL_POINTER_SLOT_SIZE - TAGGED_SIZE) as usize / size_of::<u16>() + 1) as i32;

impl ExternalizeStringExtension {
    pub unsafe fn build_source(buf: *mut i8, size: usize) -> *const i8 {
        snprintf(<span<i8>>::from_value(vector_of_with_size::<_, Vector<i8>>(buf, size)), c"native function externalizeString();native function createExternalizableString();native function createExternalizableTwoByteString();native function isOneByteString();let kExternalStringMinOneByteLength = %d;let kExternalStringMinTwoByteLength = %d;let kExternalStringMinOneByteCachedLength = %d;let kExternalStringMinTwoByteCachedLength = %d;".as_ptr(), rt::va!(MIN_ONE_BYTE_LENGTH, MIN_TWO_BYTE_LENGTH, MIN_ONE_BYTE_CACHED_LENGTH, MIN_TWO_BYTE_CACHED_LENGTH));
        buf
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_native_function_template(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local<String>,
    ) -> Local<FunctionTemplate> {
        if {
            rt::temp!(t, Utf8Value);
            Utf8Value::construct(t.p(), isolate, Local::from_local(str_));
            strcmp(Utf8Value::deref_mut(t.live()), c"externalizeString".as_ptr()) == 0
        } {
            FunctionTemplate::make(
                isolate,
                Some(Self::externalize),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ptr::null(),
                0,
                0,
                0,
            )
        } else if {
            rt::temp!(t, Utf8Value);
            Utf8Value::construct(t.p(), isolate, Local::from_local(str_));
            strcmp(Utf8Value::deref_mut(t.live()), c"createExternalizableString".as_ptr()) == 0
        } {
            FunctionTemplate::make(
                isolate,
                Some(Self::create_externalizable_string),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ptr::null(),
                0,
                0,
                0,
            )
        } else if {
            rt::temp!(t, Utf8Value);
            Utf8Value::construct(t.p(), isolate, Local::from_local(str_));
            strcmp(Utf8Value::deref_mut(t.live()), c"createExternalizableTwoByteString".as_ptr()) == 0
        } {
            FunctionTemplate::make(
                isolate,
                Some(Self::create_externalizable_two_byte_string),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ptr::null(),
                0,
                0,
                0,
            )
        } else {
            // DCHECK_EQ(strcmp(*v8::String::Utf8Value(isolate, str), "isOneByteString"), 0);
            FunctionTemplate::make(
                isolate,
                Some(Self::is_one_byte),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ptr::null(),
                0,
                0,
                0,
            )
        }
    }
}

pub unsafe fn has_external_forwarding_index(string: DirectHandle<string::String>) -> bool {
    if !string::String::is_shared(string.arrow().arrow().arrow()) {
        return false;
    }
    let raw_hash =
        Name::raw_hash_field_with_acquire_load_tag(string.arrow().arrow().arrow() as *const Name, ACQUIRE_LOAD);
    Name::is_external_forwarding_index(raw_hash)
}

#[cfg(not(feature = "libv8.so"))]
impl ExternalizeStringExtension {
    pub unsafe fn externalize(info: *const FunctionCallbackInfo<Value>) {
        rt::dcheck!(validate_callback_info_value(info));
        if FunctionCallbackInfo::<Value>::length(info) < 1
            || !Value::is_string(Local::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            Isolate::throw_error::<57, _>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"First parameter to externalizeString() must be a string.\0"),
            );
            return;
        }
        let string =
            Utils::open_direct_handle_string(Local::deref(&FunctionCallbackInfo::<Value>::index(info, 0).as_string()));
        let externalize_as_one_byte = string::String::is_one_byte_representation(string.arrow().arrow().arrow());
        if !string::String::supports_externalization(
            string.arrow().arrow().arrow(),
            if externalize_as_one_byte { StringEncoding::ONE_BYTE_ENCODING } else { StringEncoding::TWO_BYTE_ENCODING },
        ) {
            // If the string is shared, testing with the combination of
            // --shared-string-table and --isolate in d8 may result in races to
            // externalize the same string. If GC is stressed in addition, this test
            // might fail as the string was already externalized (marked for
            // externalization by another thread and externalized during GC).
            if !StringShape::new(string.deref()).is_external() {
                Isolate::throw_error::<41, _>(
                    FunctionCallbackInfo::<Value>::get_isolate(info),
                    rt::literal(b"string does not support externalization.\0"),
                );
            }
            return;
        }
        let result: bool;
        if externalize_as_one_byte {
            let resource = rt::new_at(
                rt::operator_new(size_of::<OwningExternalOneByteStringResource>())
                    as *mut OwningExternalOneByteStringResource,
                OwningExternalOneByteStringResource::from_string(string.deref()),
            );
            synchronization_point!(string_view::of(c"ExternalizeStringExtensionMakeExternalOneByte"));
            result = String::make_external_isolate_external_one_byte_string_resource(
                Local::arrow(&Utils::to_local_string(string)),
                FunctionCallbackInfo::<Value>::get_isolate(info),
                resource as *mut ExternalOneByteStringResource,
            );
            if !result {
                if !resource.is_null() {
                    OwningExternalOneByteStringResource::delete(resource);
                }
            }
        } else {
            let resource = rt::new_at(
                rt::operator_new(size_of::<OwningExternalStringResource>()) as *mut OwningExternalStringResource,
                OwningExternalStringResource::from_string(string.deref()),
            );
            synchronization_point!(string_view::of(c"ExternalizeStringExtensionMakeExternalTwoByte"));
            result = String::make_external_isolate(
                Local::arrow(&Utils::to_local_string(string)),
                FunctionCallbackInfo::<Value>::get_isolate(info),
                resource as *mut ExternalStringResource,
            );
            if !result {
                if !resource.is_null() {
                    OwningExternalStringResource::delete(resource);
                }
            }
        }
        // If the string is shared, testing with the combination of
        // --shared-string-table and --isolate in d8 may result in races to
        // externalize the same string. Those races manifest as externalization
        // sometimes failing if another thread won and already forwarded the string to
        // the external resource. Don't consider those races as failures.
        if !result && !has_external_forwarding_index(string) {
            Isolate::throw_error::<28, _>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"externalizeString() failed.\0"),
            );
        }
    }
}

pub unsafe fn copy_cons_string_to_old(
    isolate: *mut isolate::Isolate,
    string: DirectHandle<ConsString>,
    encoding: StringEncoding,
) -> MaybeDirectHandle<string::String> {
    let first = DirectHandle::from_handle(handle::<string::String, Tagged<string::String>>(
        ConsString::first(string.arrow().arrow().arrow()),
        isolate,
    ));
    let second = DirectHandle::from_handle(handle::<string::String, Tagged<string::String>>(
        ConsString::second(string.arrow().arrow().arrow()),
        isolate,
    ));
    if matches!(encoding, StringEncoding::TWO_BYTE_ENCODING)
        && string::String::is_one_byte_representation(first.arrow().arrow().arrow())
        && string::String::is_one_byte_representation(second.arrow().arrow().arrow())
    {
        isolate::Isolate::throw(isolate, TaggedObject::from_tagged_impl(FactoryBase::new_string_from_ascii_checked(isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>, c"Cannot create externalizable two-byte string from one-byte ConsString. Create at least one part of the ConsString with createExternalizableTwoByteString()".as_ptr(), AllocationType::Young).deref().base.base), ptr::null_mut(), false);
        return MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
    }
    FactoryBase::<Factory>::new_cons_string_left_direct_handle(
        isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        first,
        second,
        AllocationType::Old,
    )
}

pub unsafe fn create_externalizable_string(
    isolate: *mut Isolate,
    string: DirectHandle<string::String>,
    encoding: StringEncoding,
) -> MaybeDirectHandle<string::String> {
    let i_isolate = isolate as *mut isolate::Isolate;
    // DCHECK_IMPLIES(encoding == v8::String::Encoding::ONE_BYTE_ENCODING, string->is_one_byte_representation());
    if string::String::supports_externalization(string.arrow().arrow().arrow(), encoding) {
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
        Isolate::throw_error::<42, _>(isolate, rt::literal(b"Read-only strings cannot be externalized.\0"));
        return MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
    }
    // Special handling for ConsStrings, as the ConsString -> ExternalString
    // migration is special for GC (Tagged pointers to Untagged pointers).
    // Skip if the ConsString is flat, as we won't be guaranteed a string in old
    // space in that case. Note that this is also true for non-canonicalized
    // ConsStrings that TurboFan might create (the first part is empty), so we
    // explicitly check for that case as well.
    if is_cons_string(string.deref().base)
        && !string::String::is_flat(string.arrow().arrow().arrow())
        && string::String::length(
            ConsString::first(
                cast::<ConsString, string::String, _, DirectHandle<ConsString>>(string).arrow().arrow().arrow(),
            )
            .arrow(),
        ) != 0
    {
        let mut result = DirectHandle::<string::String>::new();
        if copy_cons_string_to_old(i_isolate, cast::<ConsString, string::String, _, _>(string), encoding)
            .to_handle(&raw mut result)
        {
            // DCHECK_IMPLIES(!i_isolate->is_executing_api_interrupt(), result->supports_externalization(encoding));
            return MaybeDirectHandle::from_direct_handle(result);
        } else {
            return MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
    }
    // All other strings can be implicitly flattened.
    if matches!(encoding, StringEncoding::ONE_BYTE_ENCODING) {
        let maybe_result = MaybeDirectHandle::from_maybe_handle(FactoryBase::new_raw_one_byte_string(
            isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            string::String::length(string.arrow().arrow().arrow()),
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut result = DirectHandle::<SeqOneByteString>::new();
        if maybe_result.to_handle(&raw mut result) {
            let no_gc = DisallowGarbageCollection::new();
            string::String::write_to_flat(
                string.deref(),
                SeqOneByteString::get_chars(result.arrow().arrow().arrow(), no_gc),
                0,
                string::String::length(string.arrow().arrow().arrow()),
            );
            // DCHECK_IMPLIES(!i_isolate->is_executing_api_interrupt(), result->supports_externalization(encoding));
            return MaybeDirectHandle::from_direct_handle_seq_one_byte_string(result);
        }
    } else {
        let maybe_result = MaybeDirectHandle::from_maybe_handle(FactoryBase::new_raw_two_byte_string(
            isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            string::String::length(string.arrow().arrow().arrow()),
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut result = DirectHandle::<SeqTwoByteString>::new();
        if maybe_result.to_handle(&raw mut result) {
            let no_gc = DisallowGarbageCollection::new();
            string::String::write_to_flat(
                string.deref(),
                SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc),
                0,
                string::String::length(string.arrow().arrow().arrow()),
            );
            // DCHECK_IMPLIES(!i_isolate->is_executing_api_interrupt(), result->supports_externalization(encoding));
            return MaybeDirectHandle::from_direct_handle_seq_two_byte_string(result);
        }
    }
    Isolate::throw_error::<24, _>(isolate, rt::literal(b"Unable to create string\0"));
    MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE)
}

impl ExternalizeStringExtension {
    pub unsafe fn create_externalizable_string(info: *const FunctionCallbackInfo<Value>) {
        rt::dcheck!(validate_callback_info_value(info));
        if FunctionCallbackInfo::<Value>::length(info) < 1
            || !Value::is_string(Local::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            Isolate::throw_error::<66, _>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"First parameter to createExternalizableString() must be a string.\0"),
            );
            return;
        }
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let string =
            Utils::open_direct_handle_string(Local::deref(&FunctionCallbackInfo::<Value>::index(info, 0).as_string()));
        let encoding: StringEncoding = if string::String::is_one_byte_representation(string.arrow().arrow().arrow()) {
            StringEncoding::ONE_BYTE_ENCODING
        } else {
            StringEncoding::TWO_BYTE_ENCODING
        };
        let maybe_result = create_externalizable_string(isolate, string, encoding);
        let mut result = DirectHandle::<string::String>::new();
        if maybe_result.to_handle(&raw mut result) {
            rt::dcheck!(!Isolate::has_pending_exception(isolate));
            ReturnValue::set_local(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                Utils::to_local_string(result),
            );
            // DCHECK(isolate->has_pending_exception());
        }
    }

    pub unsafe fn create_externalizable_two_byte_string(info: *const FunctionCallbackInfo<Value>) {
        rt::dcheck!(validate_callback_info_value(info));
        if FunctionCallbackInfo::<Value>::length(info) < 1
            || !Value::is_string(Local::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            Isolate::throw_error::<66, _>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"First parameter to createExternalizableString() must be a string.\0"),
            );
            return;
        }
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let string =
            Utils::open_direct_handle_string(Local::deref(&FunctionCallbackInfo::<Value>::index(info, 0).as_string()));
        let maybe_result = create_externalizable_string(isolate, string, StringEncoding::TWO_BYTE_ENCODING);
        let mut result = DirectHandle::<string::String>::new();
        if maybe_result.to_handle(&raw mut result) {
            rt::dcheck!(!Isolate::has_pending_exception(isolate));
            ReturnValue::set_local(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                Utils::to_local_string(result),
            );
            // DCHECK(isolate->has_pending_exception());
        }
    }

    pub unsafe fn is_one_byte(info: *const FunctionCallbackInfo<Value>) {
        rt::dcheck!(validate_callback_info_value(info));
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_string(Local::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            Isolate::throw_error::<53, _>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"isOneByteString() requires a single string argument.\0"),
            );
            return;
        }
        let is_one_byte = string::String::is_one_byte_representation(
            Utils::open_direct_handle_string(Local::deref(&FunctionCallbackInfo::<Value>::index(info, 0).as_string()))
                .arrow()
                .arrow()
                .arrow(),
        );
        ReturnValue::set_bool(&mut FunctionCallbackInfo::<Value>::get_return_value(info), is_one_byte);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/extensions/externalize_string_extension.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
