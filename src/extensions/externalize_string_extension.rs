// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/externalize-string-extension.cc, src/extensions/externalize-string-extension.h

use crate::imports::strcmp;
use crate::include::v8_extension::Extension;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo_Value, ReturnValue_Value};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Data, Local_FunctionTemplate, Local_Signature, Local_String_, Local_Value};
use crate::include::v8_object::side_effect_type;
use crate::include::v8_primitive::{
    String__Encoding, String__ExternalOneByteStringResource, String__ExternalStringResource, String__Utf8Value,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::span::span_i8;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::strings::SNPrintF;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::vector::VectorOf_i8;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, allocation_type, kAcquireLoad, kExternalPointerSlotSize, kTaggedSize};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_ConsString, DirectHandle_SeqOneByteString, DirectHandle_SeqTwoByteString, DirectHandle_String_,
    handle_String_,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_SeqOneByteString, MaybeDirectHandle_SeqTwoByteString, MaybeDirectHandle_String_, kNullMaybeHandle,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::casting::Cast_ConsString_String__DirectHandle;
use crate::src::objects::heap_object::IsConsString;
use crate::src::objects::name::Name;
use crate::src::objects::string::{ConsString, SeqOneByteString, SeqTwoByteString, StringShape, String_};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::strings::owning_external_string_resource::{
    OwningExternalOneByteStringResource, OwningExternalOneByteStringResource_vtable, OwningExternalStringResource,
    OwningExternalStringResource_vtable,
};

pub const kMinOneByteLength: i32 = kExternalPointerSlotSize - kTaggedSize + 1;

pub const kMinTwoByteLength: i32 = ((kExternalPointerSlotSize - kTaggedSize) as usize / size_of::<u16>() + 1) as i32;

pub const kMinOneByteCachedLength: i32 = 2 * kExternalPointerSlotSize - kTaggedSize + 1;

pub const kMinTwoByteCachedLength: i32 =
    ((2 * kExternalPointerSlotSize - kTaggedSize) as usize / size_of::<u16>() + 1) as i32;

impl ExternalizeStringExtension {
    // static
    pub unsafe fn BuildSource(buf: *mut i8, size: usize) -> *const i8 {
        SNPrintF(span_i8::new_Vector_i8(VectorOf_i8(buf, size)), c"native function externalizeString();native function createExternalizableString();native function createExternalizableTwoByteString();native function isOneByteString();let kExternalStringMinOneByteLength = %d;let kExternalStringMinTwoByteLength = %d;let kExternalStringMinOneByteCachedLength = %d;let kExternalStringMinTwoByteCachedLength = %d;".as_ptr(), rt::va!(kMinOneByteLength, kMinTwoByteLength, kMinOneByteCachedLength, kMinTwoByteCachedLength));
        buf
    }

    pub unsafe fn GetNativeFunctionTemplate(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local_String_,
    ) -> Local_FunctionTemplate {
        if {
            rt::temp!(t_1, String__Utf8Value);
            String__Utf8Value::ctor(t_1.p(), isolate, Local_Value::new_String_(str_));
            strcmp(String__Utf8Value::op_deref(t_1.live()), c"externalizeString".as_ptr()) == 0
        } {
            FunctionTemplate::New(
                isolate,
                Some(Self::Externalize),
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                0,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )
        } else if {
            rt::temp!(t_2, String__Utf8Value);
            String__Utf8Value::ctor(t_2.p(), isolate, Local_Value::new_String_(str_));
            strcmp(String__Utf8Value::op_deref(t_2.live()), c"createExternalizableString".as_ptr()) == 0
        } {
            FunctionTemplate::New(
                isolate,
                Some(Self::CreateExternalizableString),
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                0,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )
        } else if {
            rt::temp!(t_3, String__Utf8Value);
            String__Utf8Value::ctor(t_3.p(), isolate, Local_Value::new_String_(str_));
            strcmp(String__Utf8Value::op_deref(t_3.live()), c"createExternalizableTwoByteString".as_ptr()) == 0
        } {
            FunctionTemplate::New(
                isolate,
                Some(Self::CreateExternalizableTwoByteString),
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                0,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )
        } else {
            FunctionTemplate::New(
                isolate,
                Some(Self::IsOneByte),
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                0,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )
        }
    }
}

pub unsafe fn HasExternalForwardingIndex(string: DirectHandle_String_) -> bool {
    if !String_::IsShared(string.op_arrow().op_arrow().op_arrow()) {
        return false;
    }
    let raw_hash =
        Name::raw_hash_field_AcquireLoadTag(string.op_arrow().op_arrow().op_arrow() as *const Name, kAcquireLoad);
    Name::IsExternalForwardingIndex(raw_hash)
}

impl ExternalizeStringExtension {
    pub unsafe fn Externalize(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) < 1
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            Isolate::ThrowError_57(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"First parameter to externalizeString() must be a string.".as_ptr() as *const [i8; 57],
            );
            return;
        }
        let mut result: bool = false;
        let string = Utils::OpenDirectHandle_String__ptr(
            Local_String_::op_deref(&FunctionCallbackInfo_Value::op_index(info, 0).As_String_()),
            false,
        );
        let externalize_as_one_byte = String_::IsOneByteRepresentation(string.op_arrow().op_arrow().op_arrow());
        if !String_::SupportsExternalization(
            string.op_arrow().op_arrow().op_arrow(),
            if externalize_as_one_byte {
                crate::include::v8_primitive::String_::ONE_BYTE_ENCODING
            } else {
                crate::include::v8_primitive::String_::TWO_BYTE_ENCODING
            },
        ) {
            // If the string is shared, testing with the combination of
            // --shared-string-table and --isolate in d8 may result in races to
            // externalize the same string. If GC is stressed in addition, this test
            // might fail as the string was already externalized (marked for
            // externalization by another thread and externalized during GC).
            if !StringShape::new_Tagged_String_(string.op_deref()).IsExternal() {
                Isolate::ThrowError_41(
                    FunctionCallbackInfo_Value::GetIsolate(info),
                    c"string does not support externalization.".as_ptr() as *const [i8; 41],
                );
            }
            return;
        }
        if externalize_as_one_byte {
            let resource: *mut OwningExternalOneByteStringResource = rt::new_at(
                rt::operator_new(size_of::<OwningExternalOneByteStringResource>())
                    as *mut OwningExternalOneByteStringResource,
                OwningExternalOneByteStringResource::new_Tagged_String_(string.op_deref()),
            );
            SynchronizationPointSupport::BlockIfRequested(
                SynchronizationPointSupport::Get(),
                string_view { __data_: c"ExternalizeStringExtensionMakeExternalOneByte".as_ptr(), __size_: 45 },
            );
            result = crate::include::v8_primitive::String_::MakeExternal_Isolate_ptr_ExternalOneByteStringResource_ptr(
                Local_String_::op_arrow(&Utils::ToLocal_DirectHandle_String_(string)),
                FunctionCallbackInfo_Value::GetIsolate(info),
                resource as *mut String__ExternalOneByteStringResource,
            );
            if !result {
                if !resource.is_null() {
                    ((**(resource as *const *const OwningExternalOneByteStringResource_vtable)).delete)(resource);
                }
            }
        } else {
            let resource: *mut OwningExternalStringResource = rt::new_at(
                rt::operator_new(size_of::<OwningExternalStringResource>()) as *mut OwningExternalStringResource,
                OwningExternalStringResource::new(string.op_deref()),
            );
            SynchronizationPointSupport::BlockIfRequested(
                SynchronizationPointSupport::Get(),
                string_view { __data_: c"ExternalizeStringExtensionMakeExternalTwoByte".as_ptr(), __size_: 45 },
            );
            result = crate::include::v8_primitive::String_::MakeExternal_Isolate_ptr_ExternalStringResource_ptr(
                Local_String_::op_arrow(&Utils::ToLocal_DirectHandle_String_(string)),
                FunctionCallbackInfo_Value::GetIsolate(info),
                resource as *mut String__ExternalStringResource,
            );
            if !result {
                if !resource.is_null() {
                    ((**(resource as *const *const OwningExternalStringResource_vtable)).delete)(resource);
                }
            }
        }
        // If the string is shared, testing with the combination of
        // --shared-string-table and --isolate in d8 may result in races to
        // externalize the same string. Those races manifest as externalization
        // sometimes failing if another thread won and already forwarded the string to
        // the external resource. Don't consider those races as failures.
        if !result && !HasExternalForwardingIndex(string) {
            Isolate::ThrowError_28(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"externalizeString() failed.".as_ptr() as *const [i8; 28],
            );
        }
    }
}

pub unsafe fn CopyConsStringToOld(
    isolate: *mut crate::src::execution::isolate::Isolate,
    string: DirectHandle_ConsString,
    encoding: String__Encoding,
) -> MaybeDirectHandle_String_ {
    let first = DirectHandle_String_::new_String_(handle_String_(
        ConsString::first(string.op_arrow().op_arrow().op_arrow()),
        isolate,
    ));
    let second = DirectHandle_String_::new_String_(handle_String_(
        ConsString::second(string.op_arrow().op_arrow().op_arrow()),
        isolate,
    ));
    if encoding as i32 == crate::include::v8_primitive::String_::TWO_BYTE_ENCODING as i32
        && String_::IsOneByteRepresentation(first.op_arrow().op_arrow().op_arrow())
        && String_::IsOneByteRepresentation(second.op_arrow().op_arrow().op_arrow())
    {
        crate::src::execution::isolate::Isolate::Throw(isolate, Tagged_Object::new_TaggedImpl_1_usize(FactoryBase_Factory::NewStringFromAsciiChecked(crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase_Factory, c"Cannot create externalizable two-byte string from one-byte ConsString. Create at least one part of the ConsString with createExternalizableTwoByteString()".as_ptr(), allocation_type::kYoung).op_deref().base.base), std::ptr::null_mut::<MessageLocation>(), false);
        return MaybeDirectHandle_String_::new_NullMaybeHandleType(kNullMaybeHandle);
    }
    FactoryBase_Factory::NewConsString_DirectHandle(
        crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase_Factory,
        first,
        second,
        allocation_type::kOld,
    )
}

pub unsafe fn CreateExternalizableString(
    isolate: *mut Isolate,
    string: DirectHandle_String_,
    encoding: String__Encoding,
) -> MaybeDirectHandle_String_ {
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    if String_::SupportsExternalization(string.op_arrow().op_arrow().op_arrow(), encoding) {
        return MaybeDirectHandle_String_::new_String__DirectHandle_String_(string);
    }
    // Return the string if it is already externalized.
    if StringShape::new_Tagged_String_(string.op_deref()).IsExternal() {
        return MaybeDirectHandle_String_::new_String__DirectHandle_String_(string);
    }
    // Read-only strings are never externalizable. Don't try to copy them as
    // some parts of the code might rely on some strings being in RO space (i.e.
    // empty string).
    if HeapLayout::InReadOnlySpace(string.op_deref().base) {
        Isolate::ThrowError_42(isolate, c"Read-only strings cannot be externalized.".as_ptr() as *const [i8; 42]);
        return MaybeDirectHandle_String_::new_NullMaybeHandleType(kNullMaybeHandle);
    }
    // Special handling for ConsStrings, as the ConsString -> ExternalString
    // migration is special for GC (Tagged pointers to Untagged pointers).
    // Skip if the ConsString is flat, as we won't be guaranteed a string in old
    // space in that case. Note that this is also true for non-canonicalized
    // ConsStrings that TurboFan might create (the first part is empty), so we
    // explicitly check for that case as well.
    if IsConsString(string.op_deref().base)
        && !String_::IsFlat(string.op_arrow().op_arrow().op_arrow())
        && String_::length(
            ConsString::first(
                Cast_ConsString_String__DirectHandle(string, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
            )
            .op_arrow(),
        ) != 0
    {
        let mut result = DirectHandle_String_::new();
        if CopyConsStringToOld(
            i_isolate,
            Cast_ConsString_String__DirectHandle(string, SourceLocation::CurrentIfDebug()),
            encoding,
        )
        .ToHandle_String_(&raw mut result)
        {
            return MaybeDirectHandle_String_::new_String__DirectHandle_String_(result);
        } else {
            return MaybeDirectHandle_String_::new_NullMaybeHandleType(kNullMaybeHandle);
        }
    }
    // All other strings can be implicitly flattened.
    if encoding as i32 == crate::include::v8_primitive::String_::ONE_BYTE_ENCODING as i32 {
        let maybe_result =
            MaybeDirectHandle_SeqOneByteString::new_SeqOneByteString(FactoryBase_Factory::NewRawOneByteString(
                crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase_Factory,
                String_::length(string.op_arrow().op_arrow().op_arrow()),
                allocation_type::kOld,
                AllocationHint::new(),
            ));
        let mut result = DirectHandle_SeqOneByteString::new();
        if maybe_result.ToHandle_SeqOneByteString(&raw mut result) {
            let no_gc = DisallowGarbageCollection::new();
            String_::WriteToFlat_u8(
                string.op_deref(),
                SeqOneByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc),
                0,
                String_::length(string.op_arrow().op_arrow().op_arrow()),
            );
            return MaybeDirectHandle_String_::new_SeqOneByteString_DirectHandle_SeqOneByteString(result);
        }
    } else {
        let maybe_result =
            MaybeDirectHandle_SeqTwoByteString::new_SeqTwoByteString(FactoryBase_Factory::NewRawTwoByteString(
                crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase_Factory,
                String_::length(string.op_arrow().op_arrow().op_arrow()),
                allocation_type::kOld,
                AllocationHint::new(),
            ));
        let mut result = DirectHandle_SeqTwoByteString::new();
        if maybe_result.ToHandle_SeqTwoByteString(&raw mut result) {
            let no_gc = DisallowGarbageCollection::new();
            String_::WriteToFlat_u16(
                string.op_deref(),
                SeqTwoByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc),
                0,
                String_::length(string.op_arrow().op_arrow().op_arrow()),
            );
            return MaybeDirectHandle_String_::new_SeqTwoByteString(result);
        }
    }
    Isolate::ThrowError_24(isolate, c"Unable to create string".as_ptr() as *const [i8; 24]);
    MaybeDirectHandle_String_::new_NullMaybeHandleType(kNullMaybeHandle)
}

impl ExternalizeStringExtension {
    pub unsafe fn CreateExternalizableString(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) < 1
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            Isolate::ThrowError_66(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"First parameter to createExternalizableString() must be a string.".as_ptr() as *const [i8; 66],
            );
            return;
        }
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let string = Utils::OpenDirectHandle_String__ptr(
            Local_String_::op_deref(&FunctionCallbackInfo_Value::op_index(info, 0).As_String_()),
            false,
        );
        let encoding: String__Encoding = if String_::IsOneByteRepresentation(string.op_arrow().op_arrow().op_arrow()) {
            crate::include::v8_primitive::String_::ONE_BYTE_ENCODING
        } else {
            crate::include::v8_primitive::String_::TWO_BYTE_ENCODING
        };
        let maybe_result = CreateExternalizableString(isolate, string, encoding);
        let mut result = DirectHandle_String_::new();
        if maybe_result.ToHandle_String_(&raw mut result) {
            ReturnValue_Value::Set_String_(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_String_(result),
            );
        }
    }

    pub unsafe fn CreateExternalizableTwoByteString(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) < 1
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            Isolate::ThrowError_66(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"First parameter to createExternalizableString() must be a string.".as_ptr() as *const [i8; 66],
            );
            return;
        }
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let string = Utils::OpenDirectHandle_String__ptr(
            Local_String_::op_deref(&FunctionCallbackInfo_Value::op_index(info, 0).As_String_()),
            false,
        );
        let maybe_result =
            CreateExternalizableString(isolate, string, crate::include::v8_primitive::String_::TWO_BYTE_ENCODING);
        let mut result = DirectHandle_String_::new();
        if maybe_result.ToHandle_String_(&raw mut result) {
            ReturnValue_Value::Set_String_(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_String_(result),
            );
        }
    }

    pub unsafe fn IsOneByte(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            Isolate::ThrowError_53(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"isOneByteString() requires a single string argument.".as_ptr() as *const [i8; 53],
            );
            return;
        }
        let is_one_byte = String_::IsOneByteRepresentation(
            Utils::OpenDirectHandle_String__ptr(
                Local_String_::op_deref(&FunctionCallbackInfo_Value::op_index(info, 0).As_String_()),
                false,
            )
            .op_arrow()
            .op_arrow()
            .op_arrow(),
        );
        ReturnValue_Value::Set_bool(&mut FunctionCallbackInfo_Value::GetReturnValue(info), is_one_byte);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalizeStringExtension_vtable {
    pub destroy: unsafe fn(*mut ExternalizeStringExtension),
    pub delete: unsafe fn(*mut ExternalizeStringExtension),
    pub GetNativeFunctionTemplate:
        unsafe fn(*mut ExternalizeStringExtension, *mut Isolate, usize) -> Local_FunctionTemplate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalizeStringExtension {
    pub vptr: *const rt::Table,
    pub name_: *const i8,
    pub source_: *mut String__ExternalOneByteStringResource,
    pub dep_count_: i32,
    pub deps_: *mut *const i8,
    pub auto_enable_: bool,
    pub buffer_: [i8; 400],
}

pub static ExternalizeStringExtension_VTABLE: rt::Const<(rt::VTable<ExternalizeStringExtension_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalizeStringExtension_vtable {
            destroy: ExternalizeStringExtension::dtor,
            delete: |p0| unsafe {
                ExternalizeStringExtension::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetNativeFunctionTemplate: |p0, p1, p2| unsafe {
                ExternalizeStringExtension::GetNativeFunctionTemplate(p0, p1, rt::same_bytes(p2))
            },
        },
    },));

impl ExternalizeStringExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Extension::dtor(this as *mut Extension); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const ExternalizeStringExtension_VTABLE.0.0.slots as *const rt::Table;
        Extension::ctor(
            this as *mut Extension,
            c"v8/externalize".as_ptr(),
            Self::BuildSource(&raw mut (*this).buffer_ as *mut i8, size_of::<[i8; 400]>()),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).vptr = &raw const ExternalizeStringExtension_VTABLE.0.0.slots as *const rt::Table;
    }
}
