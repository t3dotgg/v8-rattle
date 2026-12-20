// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/externalize-string-extension.cc, src/extensions/externalize-string-extension.h

use crate::imports::strcmp;
use crate::include::v8_data::Data;
use crate::include::v8_extension::Extension;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::side_effect_type;
use crate::include::v8_primitive::{
    String_, String__Encoding, String__ExternalOneByteStringResource, String__ExternalStringResource, String__Utf8Value,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, Signature, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::strings::SNPrintF;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::vector::base_VectorOf_T_usize_249_a1b3f;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{AllocationHint, allocation_type, kAcquireLoad, kExternalPointerSlotSize, kTaggedSize};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::heap_object::IsConsString;
use crate::src::objects::name::Name;
use crate::src::objects::string::{ConsString, SeqOneByteString, SeqTwoByteString, StringShape};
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
        SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(base_VectorOf_T_usize_249_a1b3f::<i8>(buf, size)), c"native function externalizeString();native function createExternalizableString();native function createExternalizableTwoByteString();native function isOneByteString();let kExternalStringMinOneByteLength = %d;let kExternalStringMinTwoByteLength = %d;let kExternalStringMinOneByteCachedLength = %d;let kExternalStringMinTwoByteCachedLength = %d;".as_ptr(), rt::va!(kMinOneByteLength, kMinTwoByteLength, kMinOneByteCachedLength, kMinTwoByteCachedLength));
        buf
    }

    pub unsafe fn GetNativeFunctionTemplate(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local<String_>,
    ) -> Local<FunctionTemplate> {
        if {
            rt::temp!(t_1, String__Utf8Value);
            String__Utf8Value::ctor(t_1.p(), isolate, Local::<Value>::new_T_373::<String_>(str_));
            strcmp(String__Utf8Value::op_deref(t_1.live()), c"externalizeString".as_ptr()) == 0
        } {
            FunctionTemplate::New(
                isolate,
                Some(Self::Externalize),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                Local::<Signature>::new(),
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
            String__Utf8Value::ctor(t_2.p(), isolate, Local::<Value>::new_T_373::<String_>(str_));
            strcmp(String__Utf8Value::op_deref(t_2.live()), c"createExternalizableString".as_ptr()) == 0
        } {
            FunctionTemplate::New(
                isolate,
                Some(Self::CreateExternalizableString),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                Local::<Signature>::new(),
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
            String__Utf8Value::ctor(t_3.p(), isolate, Local::<Value>::new_T_373::<String_>(str_));
            strcmp(String__Utf8Value::op_deref(t_3.live()), c"createExternalizableTwoByteString".as_ptr()) == 0
        } {
            FunctionTemplate::New(
                isolate,
                Some(Self::CreateExternalizableTwoByteString),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                Local::<Signature>::new(),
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
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                Local::<Signature>::new(),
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

pub unsafe fn HasExternalForwardingIndex(string: DirectHandle<crate::src::objects::string::String_>) -> bool {
    if !crate::src::objects::string::String_::IsShared(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        return false;
    }
    let raw_hash = Name::raw_hash_field_AcquireLoadTag(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name,
        kAcquireLoad,
    );
    Name::IsExternalForwardingIndex(raw_hash)
}

impl ExternalizeStringExtension {
    pub unsafe fn Externalize(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) < 1
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            Isolate::ThrowError_i8_array_ref::<57, 57>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"First parameter to externalizeString() must be a string.".as_ptr() as *const [i8; 57],
            );
            return;
        }
        let string = Utils::OpenDirectHandle_String__ptr(
            Local::<String_>::op_deref(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)
                .v8_As_const_432_fa655::<String_>(),
            ),
            false,
        );
        let externalize_as_one_byte = crate::src::objects::string::String_::IsOneByteRepresentation(
            string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        if !crate::src::objects::string::String_::SupportsExternalization(
            string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            if externalize_as_one_byte { String_::ONE_BYTE_ENCODING } else { String_::TWO_BYTE_ENCODING },
        ) {
            // If the string is shared, testing with the combination of
            // --shared-string-table and --isolate in d8 may result in races to
            // externalize the same string. If GC is stressed in addition, this test
            // might fail as the string was already externalized (marked for
            // externalization by another thread and externalized during GC).
            if !StringShape::new_Tagged_String_(string.internal_op_deref_const_6bcd5()).IsExternal() {
                Isolate::ThrowError_i8_array_ref::<41, 41>(
                    FunctionCallbackInfo::<Value>::GetIsolate::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info),
                    c"string does not support externalization.".as_ptr() as *const [i8; 41],
                );
            }
            return;
        }
        let result: bool;
        if externalize_as_one_byte {
            let resource = rt::new_at(
                rt::operator_new(size_of::<OwningExternalOneByteStringResource>())
                    as *mut OwningExternalOneByteStringResource,
                OwningExternalOneByteStringResource::internal_new_Tagged_String__f68d0(
                    string.internal_op_deref_const_6bcd5(),
                ),
            );
            SynchronizationPointSupport::BlockIfRequested(
                SynchronizationPointSupport::Get(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ExternalizeStringExtensionMakeExternalOneByte".as_ptr(),
                    __size_: 45,
                    _of: std::marker::PhantomData,
                },
            );
            result = String_::MakeExternal_Isolate_ptr_ExternalOneByteStringResource_ptr(
                Local::<String_>::op_arrow(&Utils::ToLocal_DirectHandle_String_(string)),
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                resource as *mut String__ExternalOneByteStringResource,
            );
            if !result {
                if !resource.is_null() {
                    ((**(resource as *const *const OwningExternalOneByteStringResource_vtable)).delete)(resource);
                }
            }
        } else {
            let resource = rt::new_at(
                rt::operator_new(size_of::<OwningExternalStringResource>()) as *mut OwningExternalStringResource,
                OwningExternalStringResource::internal_new_Tagged_String__2aa78(string.internal_op_deref_const_6bcd5()),
            );
            SynchronizationPointSupport::BlockIfRequested(
                SynchronizationPointSupport::Get(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ExternalizeStringExtensionMakeExternalTwoByte".as_ptr(),
                    __size_: 45,
                    _of: std::marker::PhantomData,
                },
            );
            result = String_::MakeExternal_Isolate_ptr_ExternalStringResource_ptr(
                Local::<String_>::op_arrow(&Utils::ToLocal_DirectHandle_String_(string)),
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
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
            Isolate::ThrowError_i8_array_ref::<28, 28>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"externalizeString() failed.".as_ptr() as *const [i8; 28],
            );
        }
    }
}

pub unsafe fn CopyConsStringToOld(
    isolate: *mut crate::src::execution::isolate::Isolate,
    string: DirectHandle<ConsString>,
    encoding: String__Encoding,
) -> MaybeDirectHandle<crate::src::objects::string::String_> {
    let first = DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(
        internal_handle_T_Isolate_ptr_72_3c72b::<crate::src::objects::string::String_>(
            ConsString::first(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        ),
    );
    let second = DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(
        internal_handle_T_Isolate_ptr_72_3c72b::<crate::src::objects::string::String_>(
            ConsString::second(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        ),
    );
    if encoding == String_::TWO_BYTE_ENCODING
        && crate::src::objects::string::String_::IsOneByteRepresentation(
            first.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )
        && crate::src::objects::string::String_::IsOneByteRepresentation(
            second.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )
    {
        crate::src::execution::isolate::Isolate::Throw(isolate, Tagged_Object::new_TaggedImpl_1_usize(FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>, c"Cannot create externalizable two-byte string from one-byte ConsString. Create at least one part of the ConsString with createExternalizableTwoByteString()".as_ptr(), allocation_type::kYoung).internal_op_deref_const_a21ff().base.base), std::ptr::null_mut::<MessageLocation>(), false);
        return MaybeDirectHandle::<crate::src::objects::string::String_>::new_NullMaybeHandleType(kNullMaybeHandle);
    }
    FactoryBase::<Factory>::internal_NewConsString_DirectHandle_DirectHandle_String__DirectHandle_String__Alloc_b479e(
        crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        first,
        second,
        allocation_type::kOld,
    )
}

pub unsafe fn CreateExternalizableString(
    isolate: *mut Isolate,
    string: DirectHandle<crate::src::objects::string::String_>,
    encoding: String__Encoding,
) -> MaybeDirectHandle<crate::src::objects::string::String_> {
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    if crate::src::objects::string::String_::SupportsExternalization(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        encoding,
    ) {
        return MaybeDirectHandle::<crate::src::objects::string::String_>::new_T_259::<
            crate::src::objects::string::String_,
        >(string);
    }
    // Return the string if it is already externalized.
    if StringShape::new_Tagged_String_(string.internal_op_deref_const_6bcd5()).IsExternal() {
        return MaybeDirectHandle::<crate::src::objects::string::String_>::new_T_259::<
            crate::src::objects::string::String_,
        >(string);
    }
    // Read-only strings are never externalizable. Don't try to copy them as
    // some parts of the code might rely on some strings being in RO space (i.e.
    // empty string).
    if HeapLayout::InReadOnlySpace(string.internal_op_deref_const_6bcd5().base) {
        Isolate::ThrowError_i8_array_ref::<42, 42>(
            isolate,
            c"Read-only strings cannot be externalized.".as_ptr() as *const [i8; 42],
        );
        return MaybeDirectHandle::<crate::src::objects::string::String_>::new_NullMaybeHandleType(kNullMaybeHandle);
    }
    // Special handling for ConsStrings, as the ConsString -> ExternalString
    // migration is special for GC (Tagged pointers to Untagged pointers).
    // Skip if the ConsString is flat, as we won't be guaranteed a string in old
    // space in that case. Note that this is also true for non-canonicalized
    // ConsStrings that TurboFan might create (the first part is empty), so we
    // explicitly check for that case as well.
    if IsConsString(string.internal_op_deref_const_6bcd5().base)
        && !crate::src::objects::string::String_::IsFlat(string.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        && crate::src::objects::string::String_::length(
            ConsString::first(
                internal_Cast_T_SourceLocation_520_cef79::<crate::src::objects::string::String_, ConsString>(
                    string,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            )
            .op_arrow(),
        ) != 0
    {
        let mut result = DirectHandle::<crate::src::objects::string::String_>::new();
        if CopyConsStringToOld(
            i_isolate,
            internal_Cast_T_SourceLocation_520_cef79::<crate::src::objects::string::String_, ConsString>(
                string,
                SourceLocation::CurrentIfDebug(),
            ),
            encoding,
        )
        .internal_ToHandle_T_const_282_87837(&raw mut result)
        {
            return MaybeDirectHandle::<crate::src::objects::string::String_>::new_T_259::<
                crate::src::objects::string::String_,
            >(result);
        } else {
            return MaybeDirectHandle::<crate::src::objects::string::String_>::new_NullMaybeHandleType(
                kNullMaybeHandle,
            );
        }
    }
    // All other strings can be implicitly flattened.
    if encoding == String_::ONE_BYTE_ENCODING {
        let maybe_result = MaybeDirectHandle::<SeqOneByteString>::internal_new_T_271_1b3f5(
            FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                crate::src::objects::string::String_::length(
                    string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        let mut result = DirectHandle::<SeqOneByteString>::new();
        if maybe_result.internal_ToHandle_T_const_282_87837(&raw mut result) {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            crate::src::objects::string::String_::WriteToFlat_u8(
                string.internal_op_deref_const_6bcd5(),
                SeqOneByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
                0,
                crate::src::objects::string::String_::length(
                    string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
            );
            return MaybeDirectHandle::<crate::src::objects::string::String_>::new_T_259::<SeqOneByteString>(result);
        }
    } else {
        let maybe_result = MaybeDirectHandle::<SeqTwoByteString>::internal_new_T_271_1b3f5(
            FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                crate::src::objects::string::String_::length(
                    string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        let mut result = DirectHandle::<SeqTwoByteString>::new();
        if maybe_result.internal_ToHandle_T_const_282_87837(&raw mut result) {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            crate::src::objects::string::String_::WriteToFlat_u16(
                string.internal_op_deref_const_6bcd5(),
                SeqTwoByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
                0,
                crate::src::objects::string::String_::length(
                    string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
            );
            return MaybeDirectHandle::<crate::src::objects::string::String_>::new_T_259::<SeqTwoByteString>(result);
        }
    }
    Isolate::ThrowError_i8_array_ref::<24, 24>(isolate, c"Unable to create string".as_ptr() as *const [i8; 24]);
    MaybeDirectHandle::<crate::src::objects::string::String_>::new_NullMaybeHandleType(kNullMaybeHandle)
}

impl ExternalizeStringExtension {
    pub unsafe fn CreateExternalizableString(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) < 1
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            Isolate::ThrowError_i8_array_ref::<66, 66>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"First parameter to createExternalizableString() must be a string.".as_ptr() as *const [i8; 66],
            );
            return;
        }
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let string = Utils::OpenDirectHandle_String__ptr(
            Local::<String_>::op_deref(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)
                .v8_As_const_432_fa655::<String_>(),
            ),
            false,
        );
        let encoding: String__Encoding = if crate::src::objects::string::String_::IsOneByteRepresentation(
            string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) {
            String_::ONE_BYTE_ENCODING
        } else {
            String_::TWO_BYTE_ENCODING
        };
        let maybe_result = CreateExternalizableString(isolate, string, encoding);
        let mut result = DirectHandle::<crate::src::objects::string::String_>::new();
        if maybe_result.internal_ToHandle_T_const_282_87837(&raw mut result) {
            ReturnValue::<Value>::Set_T::<String_>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_String_(result),
            );
        }
    }

    pub unsafe fn CreateExternalizableTwoByteString(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) < 1
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            Isolate::ThrowError_i8_array_ref::<66, 66>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"First parameter to createExternalizableString() must be a string.".as_ptr() as *const [i8; 66],
            );
            return;
        }
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let string = Utils::OpenDirectHandle_String__ptr(
            Local::<String_>::op_deref(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)
                .v8_As_const_432_fa655::<String_>(),
            ),
            false,
        );
        let maybe_result = CreateExternalizableString(isolate, string, String_::TWO_BYTE_ENCODING);
        let mut result = DirectHandle::<crate::src::objects::string::String_>::new();
        if maybe_result.internal_ToHandle_T_const_282_87837(&raw mut result) {
            ReturnValue::<Value>::Set_T::<String_>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_String_(result),
            );
        }
    }

    pub unsafe fn IsOneByte(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 1
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            Isolate::ThrowError_i8_array_ref::<53, 53>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"isOneByteString() requires a single string argument.".as_ptr() as *const [i8; 53],
            );
            return;
        }
        let is_one_byte = crate::src::objects::string::String_::IsOneByteRepresentation(
            Utils::OpenDirectHandle_String__ptr(
                Local::<String_>::op_deref(
                    &FunctionCallbackInfo::<Value>::op_index::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info, 0)
                    .v8_As_const_432_fa655::<String_>(),
                ),
                false,
            )
            .op_arrow()
            .internal_op_arrow_const_e867b()
            .op_arrow(),
        );
        ReturnValue::<Value>::Set_bool(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            is_one_byte,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalizeStringExtension_vtable {
    pub destroy: unsafe fn(*mut ExternalizeStringExtension),
    pub delete: unsafe fn(*mut ExternalizeStringExtension),
    pub GetNativeFunctionTemplate:
        unsafe fn(*mut ExternalizeStringExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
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
