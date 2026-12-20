// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/call-site-info-inl.h, src/objects/call-site-info.cc, src/objects/call-site-info.h

use crate::include::v8_message::Message;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string_view::basic_string_view;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_bool_1_1, BitField_bool_2_1, BitField_bool_3_1, BitField_bool_4_1, BitField_bool_5_1,
    BitField_bool_6_1,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_ArrayVector_T_243_ac2ff;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{ShouldThrow, allocation_type, kAcquireLoad, kStartAtReceiver, kThrowOnError};
use crate::src::copies::base::logging::CmpLTImpl_u32_i32;
use crate::src::debug::debug_wasm_objects::GetWasmFunctionDebugName;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle, Handle, internal_direct_handle_T_Isolate_ptr_140_5390d,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::casting::{
    CheckedCast_b708, internal_Cast_T_SourceLocation_520_16ead, internal_Cast_T_SourceLocation_520_31341,
    internal_Cast_T_SourceLocation_520_7b03b, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    Dictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::IsClassInitializerFunction;
use crate::src::objects::hash_table::{HashTable, HashTableBase};
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, IsAccessorPair, IsBytecodeWrapper, IsCodeWrapper, IsJSFunction_Tagged_HeapObject,
    IsJSGlobalObject_Tagged_HeapObject, IsJSGlobalProxy, IsJSObject_Tagged_HeapObject, IsJSProxy_Tagged_HeapObject,
    IsScript, IsScript_Tagged_HeapObject, IsString, IsSymbol, IsSymbol_Tagged_HeapObject,
    IsWasmObject_Tagged_HeapObject,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{IsAccessCheckNeeded_Tagged_HeapObject, Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{IsNull, IsNullOrUndefined, IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::property_details::property_location;
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::script::{Script, Script_PositionInfo, script_offset_flag, script_type};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatStringReader, InternalizedString, String_};
use crate::src::objects::struct_::{AccessorPair, Struct};
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Union_JSFunction_Smi, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember, TaggedMember_Union_JSFunction_Smi};
use crate::src::objects::union::{JSAny, Union_Code_BytecodeArray_Undefined, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::TrustedPointerMember_Union_Code_BytecodeArray_12_13;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::wasm::wasm_module::{GetSourcePosition, GetWasmFunctionOffset};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject, WasmTrustedInstanceData};

impl CallSiteInfo {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn IsWasm(this: *const Self) -> bool { Self::flags(this).is_wasm() }

    #[inline]
    pub unsafe fn IsBuiltin(this: *const Self) -> bool { Self::flags(this).is_builtin() }

    #[inline]
    pub unsafe fn IsStrict(this: *const Self) -> bool { Self::flags(this).is_strict() }

    #[inline]
    pub unsafe fn IsConstructor(this: *const Self) -> bool { Self::flags(this).is_constructor() }

    #[inline]
    pub unsafe fn IsAsync(this: *const Self) -> bool { Self::flags(this).is_async() }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        receiver_or_instance: internal_Tagged_351e1<JSAny, Tagged_Object>,
        function: Tagged_Union_JSFunction_Smi,
        code_object: internal_Tagged_351e1<Union_Code_BytecodeArray_Undefined>,
        code_offset_or_source_position: i32,
        flags: i32,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).call_site_info_map());
        TrustedPointerMember_Union_Code_BytecodeArray_12_13::ctor(&raw mut (*this).code_object_, witness, code_object);
        <TaggedMember<JSAny>>::internal_ctor_AllocationWitness_ref_T_f6ca3(
            &raw mut (*this).receiver_or_instance_,
            witness,
            receiver_or_instance,
        );
        TaggedMember_Union_JSFunction_Smi::internal_ctor_AllocationWitness_ref_T_f6ca3(
            &raw mut (*this).function_,
            witness,
            function,
        );
        <TaggedMember<Smi>>::internal_ctor_Tagged_Smi_daa5d(
            &raw mut (*this).code_offset_or_source_position_,
            Smi::FromInt(code_offset_or_source_position),
        );
        SmiBitFieldMember::<CallSiteInfo_Flags>::internal_ctor_Flags_4f288(
            &raw mut (*this).flags_,
            CallSiteInfo_Flags::new(flags as u32),
        );
    }

    #[inline]
    pub unsafe fn code_object(this: *const Self, isolate: IsolateForSandbox) -> Tagged_HeapObject {
        // The field can contain either a Code or a BytecodeArray, so we need to use
        // the kUnknownTrustedPointerTag. Since we can then no longer rely on the
        // type-checking mechanism of trusted pointers we need to perform manual type
        // checks afterwards.
        let object = TrustedPointerMember_Union_Code_BytecodeArray_12_13::Acquire_Load_maybe_empty(
            &raw const (*this).code_object_,
            isolate,
        );
        CheckedCast_b708(object, SourceLocation::CurrentIfDebug()).base
    }

    #[inline]
    pub unsafe fn receiver_or_instance(this: *const Self) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
        (*this).receiver_or_instance_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn function(this: *const Self) -> Tagged_Union_JSFunction_Smi {
        (*this).function_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn code_offset_or_source_position(this: *const Self) -> i32 {
        (*this).code_offset_or_source_position_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_code_offset_or_source_position(this: *mut Self, value: i32, mode: WriteBarrierMode) {
        <TaggedMember<Smi>>::store_Tagged_Smi(
            &raw mut (*this).code_offset_or_source_position_,
            &raw mut (*this).base.base,
            Smi::FromInt(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> CallSiteInfo_Flags { (*this).flags_.internal_load_const_5bb95() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: CallSiteInfo_Flags) {
        SmiBitFieldMember::<CallSiteInfo_Flags>::internal_store_Flags_a3065(&raw mut (*this).flags_, value);
    }

    pub unsafe fn ConstructFromRawData(
        isolate: *mut Isolate,
        frames: DirectHandle<FixedArray>,
        index: i32,
    ) -> DirectHandle<Self> {
        let base_index = index.wrapping_mul(Self::kCount as i32);
        let receiver = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                frames.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                (base_index as u32).wrapping_add(Self::kReceiver),
            ),
            isolate,
        );
        let function = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                frames.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                (base_index as u32).wrapping_add(Self::kFunction),
            ),
            isolate,
        );
        let code_obj = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                frames.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                (base_index as u32).wrapping_add(Self::kCode),
            ),
            isolate,
        );
        let resolved_code: DirectHandle<Union_Code_BytecodeArray_Undefined> =
            if IsCodeWrapper(code_obj.internal_op_deref_const_1a7e3()) {
                DirectHandle::<Union_Code_BytecodeArray_Undefined>::internal_new_T_674_84c5b::<Code>(
                    internal_handle_T_Isolate_ptr_72_3c72b::<Code>(
                        CodeWrapper::code(
                            internal_Cast_T_SourceLocation_520_cef79::<Object, CodeWrapper>(
                                code_obj,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow()
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
                            IsolateForSandbox::new_Isolate(isolate),
                        ),
                        isolate,
                    ),
                )
            } else if IsBytecodeWrapper(code_obj.internal_op_deref_const_1a7e3()) {
                DirectHandle::<Union_Code_BytecodeArray_Undefined>::internal_new_T_674_84c5b::<BytecodeArray>(
                    internal_handle_T_Isolate_ptr_72_3c72b::<BytecodeArray>(
                        BytecodeWrapper::bytecode(
                            internal_Cast_T_SourceLocation_520_cef79::<Object, BytecodeWrapper>(
                                code_obj,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow()
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
                            IsolateForSandbox::new_Isolate(isolate),
                        ),
                        isolate,
                    ),
                )
            } else if IsUndefined(code_obj.internal_op_deref_const_1a7e3()) {
                DirectHandle::<Union_Code_BytecodeArray_Undefined>::internal_new_T_674_84c5b::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
            } else {
                rt::fatal!(V8_Fatal, c"unreachable code")
            };
        let offset = Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            frames.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            (base_index as u32).wrapping_add(Self::kOffset),
        ));
        let flags = Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            frames.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            (base_index as u32).wrapping_add(Self::kFlags),
        ));
        DirectHandle::<Self>::internal_new_T_674_f08ef(Factory::NewCallSiteInfo(
            Isolate::factory(isolate),
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(receiver, SourceLocation::CurrentIfDebug()),
            internal_Cast_T_SourceLocation_520_cef79::<Object, internal_Union_e13b5<Smi, JSFunction>>(
                function,
                SourceLocation::CurrentIfDebug(),
            ),
            resolved_code,
            offset,
            flags,
        ))
    }

    /// Expand a raw stack-capture array that may contain deferred entries
    /// (optimized/baseline frames that were not Summarize'd at capture time)
    /// into a fully-resolved raw array where every entry corresponds to one
    /// logical JS frame.  Non-deferred entries are copied as-is.
    pub unsafe fn ExpandDeferredFrames(isolate: *mut Isolate, raw_data: Handle<FixedArray>) -> Handle<FixedArray> {
        let entry_count = (*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            raw_data.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        )) / Self::kCount) as i32;
        // Resolve deferred baseline frames in-place (PC offset → bytecode offset).
        for i in 0..entry_count {
            let base = i.wrapping_mul(Self::kCount as i32);
            let flags = Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                raw_data.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                (base as u32).wrapping_add(Self::kFlags),
            ));
            if (flags as u32 & Self::kIsDeferredBaselineFrame) != 0 {
                // Resolve the bytecode offset from the raw PC offset.
                let code_obj = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    raw_data.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    (base as u32).wrapping_add(Self::kCode),
                );
                rt::check!(IsCodeWrapper(code_obj), V8_Fatal, c"IsCodeWrapper(code_obj)");
                let code = CodeWrapper::code(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<CodeWrapper>(
                        code_obj,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                );
                let pc_offset = Smi::ToUInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    raw_data.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    (base as u32).wrapping_add(Self::kOffset),
                ));
                // pc_offset is not trusted, make sure it matches the code.
                let _cmp = CmpLTImpl_u32_i32(pc_offset, Code::instruction_size(code.op_arrow()));
                rt::check!(_cmp, V8_Fatal, c"pc_offset < code->instruction_size()");
                let bytecode_array = Code::GetBaselineBytecodeArray(code.op_arrow());
                let bytecode_offset = Code::GetBytecodeOffsetForBaselinePC(
                    code.op_arrow(),
                    Code::instruction_start(code.op_arrow()).wrapping_add(pc_offset as usize),
                    bytecode_array,
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    raw_data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    (base as u32).wrapping_add(Self::kCode),
                    Tagged_Object::new_TaggedImpl_1_usize(BytecodeArray::wrapper(bytecode_array.op_arrow()).base.base),
                    kDefaultMode,
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    raw_data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    (base as u32).wrapping_add(Self::kOffset),
                    Smi::FromInt(bytecode_offset),
                );
                // Strip deferred flags.
                let clean_flags = flags & !Self::kDeferredFlagsMask;
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    raw_data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    (base as u32).wrapping_add(Self::kFlags),
                    Smi::FromInt(clean_flags),
                );
            }
        }
        raw_data
    }

    pub unsafe fn IsPromiseAll(this: *const Self) -> bool {
        if !Self::IsAsync(this) {
            return false;
        }
        let fun = internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<JSFunction, Smi>, JSFunction>(
            Self::function(this),
            SourceLocation::CurrentIfDebug(),
        );
        fun.base.base.op_eq::<1>(
            Context::promise_all(JSFunction::native_context(fun.op_arrow()).op_arrow() as *const Context).base.base,
        )
    }

    pub unsafe fn IsPromiseAllSettled(this: *const Self) -> bool {
        if !Self::IsAsync(this) {
            return false;
        }
        let fun = internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<JSFunction, Smi>, JSFunction>(
            Self::function(this),
            SourceLocation::CurrentIfDebug(),
        );
        fun.base.base.op_eq::<1>(
            Context::promise_all_settled(JSFunction::native_context(fun.op_arrow()).op_arrow() as *const Context)
                .base
                .base,
        )
    }

    pub unsafe fn IsPromiseAny(this: *const Self) -> bool {
        if !Self::IsAsync(this) {
            return false;
        }
        let fun = internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<JSFunction, Smi>, JSFunction>(
            Self::function(this),
            SourceLocation::CurrentIfDebug(),
        );
        fun.base.base.op_eq::<1>(
            Context::promise_any(JSFunction::native_context(fun.op_arrow()).op_arrow() as *const Context).base.base,
        )
    }

    pub unsafe fn IsNative(this: *const Self) -> bool {
        if Self::IsBuiltin(this) {
            return true;
        }
        let mut script = Self::GetScript(this);
        if script.__Cr_to_bool_const_b2e93() {
            return Script::type_(
                (*__Cr_optional_15d95::<internal_Tagged_c3d49<Script>>::__Cr_value_f7c19(&raw mut script)).op_arrow(),
            ) == script_type::kNative;
        }
        false
    }

    pub unsafe fn IsEval(this: *const Self) -> bool {
        let mut script = Self::GetScript(this);
        if script.__Cr_to_bool_const_b2e93() {
            return Script::has_eval_origin(
                (*__Cr_optional_15d95::<internal_Tagged_c3d49<Script>>::__Cr_value_f7c19(&raw mut script)).op_arrow(),
            );
        }
        false
    }

    pub unsafe fn IsUserJavaScript(this: *const Self) -> bool {
        if Self::IsWasm(this) {
            return false;
        }
        if Self::IsBuiltin(this) {
            return false;
        }
        SharedFunctionInfo::IsUserJavaScript(Self::GetSharedFunctionInfo(this).op_arrow())
    }

    pub unsafe fn IsMethodCall(this: *const Self) -> bool {
        if Self::IsWasm(this) {
            return false;
        }
        if Self::IsBuiltin(this) {
            return false;
        }
        !Self::IsToplevel(this) && !Self::IsConstructor(this)
    }

    pub unsafe fn IsToplevel(this: *const Self) -> bool {
        IsJSGlobalProxy(Self::receiver_or_instance(this).base)
            || IsNullOrUndefined(Self::receiver_or_instance(this).base)
    }

    pub unsafe fn GetLineNumber(info: DirectHandle<Self>) -> i32 {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return 1;
        }
        let mut script = DirectHandle::<Script>::new();
        if Self::GetScript_Isolate_ptr(isolate, info).internal_ToHandle_T_const_282_87837(&raw mut script) {
            let position = Self::GetSourcePosition(info);
            let mut line_number = Script::GetLineNumber_DirectHandle_Script(script, position).wrapping_add(1);
            if Script::HasSourceURLComment(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                line_number = line_number
                    .wrapping_sub(Script::line_offset(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()));
            }
            return line_number;
        }
        Message::kNoLineNumberInfo
    }

    pub unsafe fn GetColumnNumber(callsite_info: DirectHandle<Self>) -> i32 {
        let isolate = Isolate::Current();
        let position = Self::GetSourcePosition(callsite_info);
        if Self::IsWasm(callsite_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return position.wrapping_add(1);
        }
        let mut script = DirectHandle::<Script>::new();
        if Self::GetScript_Isolate_ptr(isolate, callsite_info).internal_ToHandle_T_const_282_87837(&raw mut script) {
            let mut position_info = Script_PositionInfo::new();
            Script::GetPositionInfo_DirectHandle_Script(
                script,
                position,
                &raw mut position_info,
                script_offset_flag::kWithOffset,
            );
            let mut column_number = position_info.column.wrapping_add(1);
            if Script::HasSourceURLComment(script.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                && position_info.line
                    == Script::line_offset(script.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            {
                column_number = column_number
                    .wrapping_sub(Script::column_offset(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()));
            }
            return column_number;
        }
        Message::kNoColumnInfo
    }

    pub unsafe fn GetEnclosingLineNumber(info: DirectHandle<Self>) -> i32 {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return 1;
        }
        let mut script = DirectHandle::<Script>::new();
        if !Self::GetScript_Isolate_ptr(isolate, info).internal_ToHandle_T_const_282_87837(&raw mut script) {
            return Message::kNoLineNumberInfo;
        }
        let position = SharedFunctionInfo::function_token_position(
            Self::GetSharedFunctionInfo(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        Script::GetLineNumber_DirectHandle_Script(script, position).wrapping_add(1)
    }

    pub unsafe fn GetEnclosingColumnNumber(info: DirectHandle<Self>) -> i32 {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // TODO(clemensb): This can load the wrong module via in-sandbox corruption.
            let module = WasmTrustedInstanceData::module(
                WasmInstanceObject::trusted_data(
                    Self::GetWasmInstance(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            );
            let func_index = Self::GetWasmFunctionIndex(info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            return GetWasmFunctionOffset(module, func_index);
        }
        let mut script = DirectHandle::<Script>::new();
        if !Self::GetScript_Isolate_ptr(isolate, info).internal_ToHandle_T_const_282_87837(&raw mut script) {
            return Message::kNoColumnInfo;
        }
        let position = SharedFunctionInfo::function_token_position(
            Self::GetSharedFunctionInfo(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        Script::GetColumnNumber_DirectHandle_Script(script, position).wrapping_add(1)
    }

    pub unsafe fn GetScriptId(this: *const Self) -> i32 {
        let mut script = Self::GetScript(this);
        if script.__Cr_to_bool_const_b2e93() {
            return Script::id(
                (*__Cr_optional_15d95::<internal_Tagged_c3d49<Script>>::__Cr_value_f7c19(&raw mut script)).op_arrow(),
            );
        }
        Message::kNoScriptIdInfo
    }

    pub unsafe fn GetScriptName(this: *const Self) -> Tagged_Object {
        let mut script = Self::GetScript(this);
        if script.__Cr_to_bool_const_b2e93() {
            return Script::name(
                (*__Cr_optional_15d95::<internal_Tagged_c3d49<Script>>::__Cr_value_f7c19(&raw mut script)).op_arrow(),
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(Isolate::Current()).null_value().base.base.base,
        )
    }

    pub unsafe fn GetScriptNameOrSourceURL(this: *const Self) -> Tagged_Object {
        let mut script = Self::GetScript(this);
        if script.__Cr_to_bool_const_b2e93() {
            return Script::GetNameOrSourceURL(
                (*__Cr_optional_15d95::<internal_Tagged_c3d49<Script>>::__Cr_value_f7c19(&raw mut script)).op_arrow(),
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(Isolate::Current()).null_value().base.base.base,
        )
    }

    pub unsafe fn GetScriptSource(this: *const Self) -> Tagged_Object {
        let mut script = Self::GetScript(this);
        if script.__Cr_to_bool_const_b2e93() {
            if Script::HasValidSource(
                (*__Cr_optional_15d95::<internal_Tagged_c3d49<Script>>::__Cr_value_f7c19(&raw mut script)).op_arrow(),
            ) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    Script::source(
                        (*__Cr_optional_15d95::<internal_Tagged_c3d49<Script>>::__Cr_value_f7c19(&raw mut script))
                            .op_arrow(),
                    )
                    .base
                    .base,
                );
            }
        }
        Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(Isolate::Current()).null_value().base.base.base,
        )
    }

    pub unsafe fn GetScriptSourceMappingURL(this: *const Self) -> Tagged_Object {
        let mut script = Self::GetScript(this);
        if script.__Cr_to_bool_const_b2e93() {
            return Script::source_mapping_url(
                (*__Cr_optional_15d95::<internal_Tagged_c3d49<Script>>::__Cr_value_f7c19(&raw mut script)).op_arrow(),
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(Isolate::Current()).null_value().base.base.base,
        )
    }

    pub unsafe fn GetScriptHash(info: DirectHandle<Self>) -> DirectHandle<String_> {
        let mut script = DirectHandle::<Script>::new();
        let isolate = Isolate::Current();
        if !Self::GetScript_Isolate_ptr(isolate, info).internal_ToHandle_T_const_282_87837(&raw mut script) {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        if Script::HasValidSource(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return Script::GetScriptHash(isolate, script, /* forceForInspector: */ false);
        }
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
    }
}

pub unsafe fn AppendEvalOrigin(
    isolate: *mut Isolate,
    script: DirectHandle<Script>,
    builder: *mut IncrementalStringBuilder,
) {
    let source_url = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Script::GetNameOrSourceURL(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    if IsString(source_url.internal_op_deref_const_1a7e3()) {
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(source_url, SourceLocation::CurrentIfDebug()),
        );
        return;
    }
    let mut current_script = script;
    let mut nesting: i32 = 0;
    while !IncrementalStringBuilder::HasOverflowed(builder) {
        IncrementalStringBuilder::AppendCStringLiteral::<9, 9>(builder, c"eval at ".as_ptr() as *const [i8; 9]);
        if !Script::has_eval_from_shared(current_script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            IncrementalStringBuilder::AppendCStringLiteral::<12, 12>(
                builder,
                c"<anonymous>".as_ptr() as *const [i8; 12],
            );
            break;
        }
        let eval_shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            Script::eval_from_shared(current_script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let eval_name = DirectHandle::<String_>::internal_new_T_674_f08ef(SharedFunctionInfo::DebugName(
            isolate,
            eval_shared,
            StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
        ));
        if String_::length(eval_name.op_arrow().internal_op_arrow_const_e867b().op_arrow()) != 0 {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, eval_name);
        } else {
            IncrementalStringBuilder::AppendCStringLiteral::<12, 12>(
                builder,
                c"<anonymous>".as_ptr() as *const [i8; 12],
            );
        }
        if !IsScript_Tagged_HeapObject(SharedFunctionInfo::script(
            eval_shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )) {
            break;
        }
        let eval_script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(eval_shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        IncrementalStringBuilder::AppendCStringLiteral::<3, 3>(builder, c" (".as_ptr() as *const [i8; 3]);
        nesting = nesting.wrapping_add(1);
        if Script::has_eval_origin(eval_script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // Eval script originated from another eval.
            let eval_source_url = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                Script::GetNameOrSourceURL(eval_script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            if IsString(eval_source_url.internal_op_deref_const_1a7e3()) {
                IncrementalStringBuilder::AppendString_DirectHandle_String_(
                    builder,
                    internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                        eval_source_url,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                break;
            }
            current_script = eval_script;
            continue;
        }
        // eval script originated from "real" source.
        let eval_script_name = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Script::name(eval_script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        if IsString(eval_script_name.internal_op_deref_const_1a7e3()) {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                builder,
                internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                    eval_script_name,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            let mut info = Script_PositionInfo::new();
            if Script::GetPositionInfo_DirectHandle_Script(
                eval_script,
                Script::GetEvalPosition(isolate, current_script),
                &raw mut info,
                script_offset_flag::kNoOffset,
            ) {
                IncrementalStringBuilder::AppendCharacter(builder, b':');
                IncrementalStringBuilder::AppendInt(builder, info.line.wrapping_add(1));
                IncrementalStringBuilder::AppendCharacter(builder, b':');
                IncrementalStringBuilder::AppendInt(builder, info.column.wrapping_add(1));
            }
        } else {
            IncrementalStringBuilder::AppendCStringLiteral::<15, 15>(
                builder,
                c"unknown source".as_ptr() as *const [i8; 15],
            );
        }
        break;
    }
    let mut i: i32 = 0;
    while i < nesting && !IncrementalStringBuilder::HasOverflowed(builder) {
        IncrementalStringBuilder::AppendCharacter(builder, b')');
        i = i.wrapping_add(1);
    }
}

impl CallSiteInfo {
    pub unsafe fn GetEvalOrigin(info: DirectHandle<Self>) -> MaybeDirectHandle<PrimitiveHeapObject> {
        let isolate = Isolate::Current();
        let mut script = DirectHandle::<Script>::new();
        if !Self::GetScript_Isolate_ptr(isolate, info).internal_ToHandle_T_const_282_87837(&raw mut script)
            || !Script::has_eval_origin(script.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            return MaybeDirectHandle::<PrimitiveHeapObject>::new_T_263::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let source_url = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Script::GetNameOrSourceURL(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        if IsString(source_url.internal_op_deref_const_1a7e3()) {
            return MaybeDirectHandle::<PrimitiveHeapObject>::new_T_259::<String_>(
                internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                    source_url,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        rt::local!(builder, IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(builder, isolate);
        AppendEvalOrigin(isolate, script, builder);
        MaybeDirectHandle::<PrimitiveHeapObject>::new_T_267::<String_>(IncrementalStringBuilder::Finish(
            builder,
            kThrowOnError,
        ))
    }

    pub unsafe fn GetFunctionName(info: DirectHandle<Self>) -> DirectHandle<PrimitiveHeapObject> {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let module_object = DirectHandle::<WasmModuleObject>::internal_new_T_Isolate_ptr_439a9(
                WasmInstanceObject::module_object(
                    Self::GetWasmInstance(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ),
                isolate,
            );
            let func_index = Self::GetWasmFunctionIndex(info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let mut name = DirectHandle::<String_>::new();
            if WasmModuleObject::GetFunctionNameOrNull(isolate, module_object, func_index)
                .internal_ToHandle_T_const_282_87837(&raw mut name)
            {
                return DirectHandle::<PrimitiveHeapObject>::new_T_669::<String_>(name);
            }
            return DirectHandle::<PrimitiveHeapObject>::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        if Self::IsBuiltin(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let builtin = Builtins::FromInt(
                internal_Cast_T_SourceLocation_520_16ead::<internal_Union_e13b5<JSFunction, Smi>>(
                    Self::function(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .value(),
            );
            return DirectHandle::<PrimitiveHeapObject>::internal_new_T_674_84c5b::<String_>(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    Builtins::NameForStackTrace(isolate, builtin),
                    allocation_type::kYoung,
                ),
            );
        }
        let function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<JSFunction, Smi>, JSFunction>(
                Self::function(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if SharedFunctionInfo::HasBuiltinId(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        ) {
            let builtin = SharedFunctionInfo::builtin_id(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            );
            let maybe_known_name = Builtins::NameForStackTrace(isolate, builtin);
            if !maybe_known_name.is_null() {
                // This is for cases where using the builtin's name allows us to print
                // e.g. "String.indexOf", instead of just "indexOf" which is what we
                // would infer below.
                return DirectHandle::<PrimitiveHeapObject>::internal_new_T_674_84c5b::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        maybe_known_name,
                        allocation_type::kYoung,
                    ),
                );
            }
        }
        let mut name = JSFunction::GetDebugName(
            isolate,
            function,
            StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
        );
        if String_::length(name.op_arrow().internal_op_arrow_const_e867b().op_arrow()) != 0 {
            return DirectHandle::<PrimitiveHeapObject>::new_T_669::<String_>(name);
        }
        if Self::IsEval(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return DirectHandle::<PrimitiveHeapObject>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_eval_string_f7f3e(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        DirectHandle::<PrimitiveHeapObject>::internal_new_T_674_84c5b::<Null>(
            FactoryBase::<Factory>::internal_null_value_df4cf(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
    }

    pub unsafe fn GetFunctionDebugName(info: DirectHandle<Self>) -> DirectHandle<String_> {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return GetWasmFunctionDebugName(
                isolate,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmTrustedInstanceData>(
                    WasmInstanceObject::trusted_data(
                        Self::GetWasmInstance(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                        IsolateForSandbox::new_Isolate(isolate),
                    ),
                    isolate,
                ),
                Self::GetWasmFunctionIndex(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
        }
        if Self::IsBuiltin(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return internal_Cast_T_SourceLocation_520_cef79::<PrimitiveHeapObject, String_>(
                Self::GetFunctionName(info),
                SourceLocation::CurrentIfDebug(),
            );
        }
        let function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<JSFunction, Smi>, JSFunction>(
                Self::function(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut name = JSFunction::GetDebugName(
            isolate,
            function,
            StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
        );
        if String_::length(name.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0
            && Self::IsEval(info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_eval_string_f7f3e(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        name
    }
}

pub unsafe fn InferMethodNameFromFastObject(
    isolate: *mut Isolate,
    receiver: internal_Tagged_c3d49<JSObject>,
    fun: internal_Tagged_c3d49<JSFunction>,
    mut name: internal_Tagged_c3d49<PrimitiveHeapObject>,
) -> internal_Tagged_c3d49<PrimitiveHeapObject> {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let map = HeapObject::map(receiver.op_arrow() as *const HeapObject);
    let descriptors = Map::instance_descriptors(map.op_arrow());
    let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow());
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let key = <internal_Tagged_c3d49<PrimitiveHeapObject>>::internal_new_T_768_2b277::<Name>(
                DescriptorArray::GetKey(descriptors.op_arrow(), i),
            );
            if IsSymbol_Tagged_HeapObject(key.base) {
                break 'next;
            }
            let details = DescriptorArray::GetDetails(descriptors.op_arrow(), i);
            if details.IsDontEnum() {
                break 'next;
            }
            let value: Tagged_Object = if details.location() == property_location::kField {
                let field_index = FieldIndex::ForDetails(map, details);
                if field_index.is_double() {
                    break 'next;
                }
                JSObject::RawFastPropertyAt(receiver.op_arrow(), field_index).base
            } else {
                DescriptorArray::GetStrongValue(descriptors.op_arrow(), i)
            };
            if value.base.op_ne::<1>(fun.base.base) {
                if !IsAccessorPair(value) {
                    break 'next;
                }
                let pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                );
                if AccessorPair::getter(pair.op_arrow()).base.op_ne::<1>(fun.base.base)
                    && AccessorPair::setter(pair.op_arrow()).base.op_ne::<1>(fun.base.base)
                {
                    break 'next;
                }
            }
            if name.base.base.op_ne::<1>(key.base.base) {
                name = if IsUndefined_Tagged_HeapObject(name.base) {
                    key
                } else {
                    <internal_Tagged_c3d49<PrimitiveHeapObject>>::internal_new_T_768_ad19d::<Null>(roots.null_value())
                };
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    name
}

pub unsafe fn InferMethodNameFromDictionary_GlobalDictionary(
    isolate: *mut Isolate,
    dictionary: internal_Tagged_c3d49<GlobalDictionary>,
    fun: internal_Tagged_c3d49<JSFunction>,
    mut name: internal_Tagged_c3d49<PrimitiveHeapObject>,
) -> internal_Tagged_c3d49<PrimitiveHeapObject> {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut range_1 = HashTableBase::IterateEntries(dictionary.op_arrow() as *const HashTableBase);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            if !HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_ToKey_ReadOnlyRoots_InternalIndex_Tagged_Object_ptr_636b0(dictionary.op_arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>, roots, i, &raw mut key) {
                break 'next;
            }
            if IsSymbol(key) {
                break 'next;
            }
            let details = Dictionary::<GlobalDictionary, GlobalDictionaryShape>::internal_DetailsAt_InternalIndex_8087a(
                dictionary.op_arrow() as *mut Dictionary<GlobalDictionary, GlobalDictionaryShape>,
                i,
            );
            if details.IsDontEnum() {
                break 'next;
            }
            let value = GlobalDictionary::ValueAt(dictionary.op_arrow(), i);
            if value.base.op_ne::<1>(fun.base.base) {
                if !IsAccessorPair(value) {
                    break 'next;
                }
                let pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                );
                if AccessorPair::getter(pair.op_arrow()).base.op_ne::<1>(fun.base.base)
                    && AccessorPair::setter(pair.op_arrow()).base.op_ne::<1>(fun.base.base)
                {
                    break 'next;
                }
            }
            if name.base.base.op_ne::<1>(key.base) {
                name = if IsUndefined_Tagged_HeapObject(name.base) {
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<PrimitiveHeapObject>(
                        key,
                        SourceLocation::CurrentIfDebug(),
                    )
                } else {
                    <internal_Tagged_c3d49<PrimitiveHeapObject>>::internal_new_T_768_ad19d::<Null>(roots.null_value())
                };
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    name
}

pub unsafe fn InferMethodNameFromDictionary_NameDictionary(
    isolate: *mut Isolate,
    dictionary: internal_Tagged_c3d49<NameDictionary>,
    fun: internal_Tagged_c3d49<JSFunction>,
    mut name: internal_Tagged_c3d49<PrimitiveHeapObject>,
) -> internal_Tagged_c3d49<PrimitiveHeapObject> {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut range_1 = HashTableBase::IterateEntries(dictionary.op_arrow() as *const HashTableBase);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            if !HashTable::<NameDictionary, NameDictionaryShape>::internal_ToKey_ReadOnlyRoots_InternalIndex_Tagged_Object_ptr_2025b::<DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>, roots, i, &raw mut key) {
                break 'next;
            }
            if IsSymbol(key) {
                break 'next;
            }
            let details =
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                    DirectHandle<Name>,
                    { NameDictionary::kEntryDetailsIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(dictionary.op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, i);
            if details.IsDontEnum() {
                break 'next;
            }
            let value = Dictionary::<NameDictionary, NameDictionaryShape>::ValueAt::<
                { NameDictionary::kEntryValueIndex },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(dictionary.op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, i);
            if value.base.op_ne::<1>(fun.base.base) {
                if !IsAccessorPair(value) {
                    break 'next;
                }
                let pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                );
                if AccessorPair::getter(pair.op_arrow()).base.op_ne::<1>(fun.base.base)
                    && AccessorPair::setter(pair.op_arrow()).base.op_ne::<1>(fun.base.base)
                {
                    break 'next;
                }
            }
            if name.base.base.op_ne::<1>(key.base) {
                name = if IsUndefined_Tagged_HeapObject(name.base) {
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<PrimitiveHeapObject>(
                        key,
                        SourceLocation::CurrentIfDebug(),
                    )
                } else {
                    <internal_Tagged_c3d49<PrimitiveHeapObject>>::internal_new_T_768_ad19d::<Null>(roots.null_value())
                };
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    name
}

pub unsafe fn InferMethodName(
    isolate: *mut Isolate,
    receiver: internal_Tagged_c3d49<JSReceiver>,
    fun: internal_Tagged_c3d49<JSFunction>,
) -> internal_Tagged_c3d49<PrimitiveHeapObject> {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut name =
        <internal_Tagged_c3d49<PrimitiveHeapObject>>::internal_new_T_768_ad19d::<Undefined>(roots.undefined_value());
    {
        rt::local!(it, PrototypeIterator);
        PrototypeIterator::ctor(it, isolate, receiver, kStartAtReceiver, PrototypeIterator::END_AT_NULL);
        'outer: while !PrototypeIterator::IsAtEnd(it) {
            'next: {
                let current = PrototypeIterator::GetCurrent_JSPrototype(it);
                if IsWasmObject_Tagged_HeapObject(current.base) {
                    break 'next;
                }
                if !IsJSObject_Tagged_HeapObject(current.base) {
                    break 'outer;
                }
                let object = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSObject>(
                    current,
                    SourceLocation::CurrentIfDebug(),
                );
                if IsAccessCheckNeeded_Tagged_HeapObject(object.base) {
                    break 'outer;
                }
                if JSReceiver::HasFastProperties(object.op_arrow() as *const JSReceiver) {
                    name = InferMethodNameFromFastObject(isolate, object, fun, name);
                } else if IsJSGlobalObject_Tagged_HeapObject(object.base) {
                    name = InferMethodNameFromDictionary_GlobalDictionary(
                        isolate,
                        JSGlobalObject::global_dictionary(
                            internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSGlobalObject>(
                                object,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                            kAcquireLoad,
                        ),
                        fun,
                        name,
                    );
                } else {
                    name = InferMethodNameFromDictionary_NameDictionary(
                        isolate,
                        JSReceiver::property_dictionary(object.op_arrow() as *const JSReceiver),
                        fun,
                        name,
                    );
                }
            }
            PrototypeIterator::Advance(it);
        }
    }
    if IsUndefined_Tagged_HeapObject(name.base) {
        return <internal_Tagged_c3d49<PrimitiveHeapObject>>::internal_new_T_768_ad19d::<Null>(roots.null_value());
    }
    name
}

impl CallSiteInfo {
    pub unsafe fn GetMethodName(info: DirectHandle<Self>) -> DirectHandle<Object> {
        let isolate = Isolate::Current();
        let receiver_or_instance = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Self::receiver_or_instance(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
            isolate,
        );
        if Self::IsWasm(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        if IsNullOrUndefined(receiver_or_instance.internal_op_deref_const_1a7e3()) {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<JSFunction, Smi>, JSFunction>(
                Self::function(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        // Class members initializer function is not a method.
        if IsClassInitializerFunction(SharedFunctionInfo::kind(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        )) {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let receiver = Object::ToObject_Object_DirectHandle(isolate, receiver_or_instance, std::ptr::null::<i8>())
            .ToHandleChecked();
        let mut name = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
            SharedFunctionInfo::Name(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            isolate,
        );
        name = String_::Flatten_String__Handle(isolate, name, allocation_type::kYoung);
        // ES2015 gives getters and setters name prefixes which must
        // be stripped to find the property name.
        if String_::HasOneBytePrefix(
            name.internal_op_arrow_const_e867b().op_arrow(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"get ".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        ) || String_::HasOneBytePrefix(
            name.internal_op_arrow_const_e867b().op_arrow(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"set ".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        ) {
            name = Factory::NewProperSubString(
                Isolate::factory(isolate),
                DirectHandle::<String_>::internal_new_T_674_f08ef(name),
                4,
                String_::length(name.internal_op_arrow_const_e867b().op_arrow()),
            );
        } else if String_::length(name.internal_op_arrow_const_e867b().op_arrow()) == 0 {
            // The function doesn't have a meaningful "name" property, however
            // the parser does store an inferred name "o.foo" for the common
            // case of `o.foo = function() {...}`, so see if we can derive a
            // property name to guess from that.
            name = internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
                SharedFunctionInfo::inferred_name(
                    JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ),
                isolate,
            );
            let mut index = String_::length(name.internal_op_arrow_const_e867b().op_arrow()) as i32;
            while {
                index = index.wrapping_sub(1);
                index
            } >= 0
            {
                if String_::Get_Isolate_ptr(name.internal_op_arrow_const_e867b().op_arrow(), index as u32, isolate)
                    == b'.' as u16
                {
                    name = Factory::NewProperSubString(
                        Isolate::factory(isolate),
                        DirectHandle::<String_>::internal_new_T_674_f08ef(name),
                        index.wrapping_add(1) as u32,
                        String_::length(name.internal_op_arrow_const_e867b().op_arrow()),
                    );
                    break;
                }
            }
        }
        if String_::length(name.internal_op_arrow_const_e867b().op_arrow()) != 0 {
            rt::local!(key, PropertyKey);
            PropertyKey::ctor_Handle(
                key,
                isolate,
                internal_Cast_T_SourceLocation_520_d4b93::<String_, Name>(name, SourceLocation::CurrentIfDebug()),
            );
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                it,
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
                *key,
                LookupIterator::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR,
            );
            if LookupIterator::state(it) == LookupIterator::DATA {
                if LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true))
                    .base
                    .is_identical_to_T::<JSFunction>(function)
                {
                    return DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(name);
                }
            } else if LookupIterator::state(it) == LookupIterator::ACCESSOR {
                let accessors = LookupIterator::GetAccessors(it);
                if IsAccessorPair(accessors.internal_op_deref_const_1a7e3()) {
                    let pair = internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorPair>(
                        accessors,
                        SourceLocation::CurrentIfDebug(),
                    );
                    if AccessorPair::getter(pair.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .base
                        .op_eq::<1>(function.internal_op_deref_const_6bcd5().base.base)
                        || AccessorPair::setter(pair.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            .base
                            .op_eq::<1>(function.internal_op_deref_const_6bcd5().base.base)
                    {
                        return DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(name);
                    }
                }
            }
        }
        DirectHandle::<Object>::new_T_669::<PrimitiveHeapObject>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
            PrimitiveHeapObject,
        >(
            InferMethodName(
                isolate,
                receiver.internal_op_deref_const_6bcd5(),
                function.internal_op_deref_const_6bcd5(),
            ),
            isolate,
        ))
    }

    pub unsafe fn GetTypeName(info: DirectHandle<Self>) -> DirectHandle<Object> {
        let isolate = Isolate::Current();
        if !Self::IsMethodCall(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let receiver = Object::ToObject_JSAny_DirectHandle(
            isolate,
            internal_direct_handle_T_Isolate_ptr_140_5390d::<JSAny>(
                Self::receiver_or_instance(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            ),
            std::ptr::null::<i8>(),
        )
        .ToHandleChecked();
        if IsJSProxy_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_Proxy_string_452b7(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        if IsJSFunction_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
            let function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
                receiver,
                SourceLocation::CurrentIfDebug(),
            );
            let class_name = JSFunction::GetDebugName(
                isolate,
                function,
                StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
            );
            if String_::length(class_name.op_arrow().internal_op_arrow_const_e867b().op_arrow()) != 0 {
                return DirectHandle::<Object>::new_T_669::<String_>(class_name);
            }
        }
        DirectHandle::<Object>::new_T_669::<String_>(JSReceiver::GetConstructorName(isolate, receiver))
    }

    /// These methods are only valid for Wasm frames.
    pub unsafe fn GetWasmFunctionIndex(this: *const Self) -> u32 {
        Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(
            internal_Cast_T_SourceLocation_520_16ead::<internal_Union_e13b5<JSFunction, Smi>>(
                Self::function(this),
                SourceLocation::CurrentIfDebug(),
            )
            .base,
        )) as u32
    }

    pub unsafe fn GetWasmInstance(this: *const Self) -> internal_Tagged_c3d49<WasmInstanceObject> {
        internal_Cast_T_SourceLocation_520_7b03b::<JSAny, WasmInstanceObject>(
            Self::receiver_or_instance(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn GetWasmModuleName(info: DirectHandle<Self>) -> DirectHandle<Object> {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let mut name = DirectHandle::<String_>::new();
            let module_object = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmModuleObject>(
                WasmInstanceObject::module_object(
                    Self::GetWasmInstance(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ),
                isolate,
            );
            if WasmModuleObject::GetModuleNameOrNull(isolate, module_object)
                .internal_ToHandle_T_const_282_87837(&raw mut name)
            {
                return DirectHandle::<Object>::new_T_669::<String_>(name);
            }
        }
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    }

    /// Returns the 0-based source position, which is the offset into the Script in
    /// case of JavaScript, and the wire byte offset in the module in case of Wasm.
    /// In case of async promise combinator frames, this returns the index of the
    /// promise.
    pub unsafe fn GetSourcePosition(info: DirectHandle<Self>) -> i32 {
        let flags = Self::flags(info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if flags.is_source_position_computed() {
            return Self::code_offset_or_source_position(info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        }
        let source_position = Self::ComputeSourcePosition(
            info,
            Self::code_offset_or_source_position(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        Self::set_code_offset_or_source_position(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            source_position,
            UPDATE_WRITE_BARRIER,
        );
        Self::set_flags(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            flags.with_is_source_position_computed(true),
        );
        source_position
    }

    /// Attempts to fill the |location| based on the |info|, and avoids
    /// triggering source position table building for JavaScript frames.
    pub unsafe fn ComputeLocation(info: DirectHandle<Self>, location: *mut MessageLocation) -> bool {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let pos = Self::GetSourcePosition(info);
            let script = Handle::<Script>::internal_new_T_Isolate_ptr_8d6f3(
                WasmModuleObject::script(
                    WasmInstanceObject::module_object(
                        Self::GetWasmInstance(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                    )
                    .op_arrow(),
                ),
                isolate,
            );
            {
                rt::local!(t_1, MessageLocation);
                MessageLocation::ctor_Handle_Script_i32_i32(t_1, script, pos, pos.wrapping_add(1));
                *location = *t_1;
            }
            return true;
        }
        if Self::IsBuiltin(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
        let shared = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            Self::GetSharedFunctionInfo(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        if !SharedFunctionInfo::IsSubjectToDebugging(shared.internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
        let script = Handle::<Script>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(shared.internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if IsUndefined_Tagged_HeapObject(Script::source(script.internal_op_arrow_const_e867b().op_arrow()).base) {
            return false;
        }
        if Self::flags(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).is_source_position_computed()
            || (SharedFunctionInfo::HasBytecodeArray(shared.internal_op_arrow_const_e867b().op_arrow())
                && BytecodeArray::HasSourcePositionTable(
                    SharedFunctionInfo::GetBytecodeArray_Isolate(
                        shared.internal_op_arrow_const_e867b().op_arrow(),
                        isolate,
                    )
                    .op_arrow(),
                ))
        {
            let pos = Self::GetSourcePosition(info);
            {
                rt::local!(t_2, MessageLocation);
                MessageLocation::ctor_Handle_Script_i32_i32_Handle_SharedFunctionInfo(
                    t_2,
                    script,
                    pos,
                    pos.wrapping_add(1),
                    shared,
                );
                *location = *t_2;
            }
        } else {
            let code_offset =
                Self::code_offset_or_source_position(info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            {
                rt::local!(t_3, MessageLocation);
                MessageLocation::ctor_Handle_Script_Handle_SharedFunctionInfo_i32(t_3, script, shared, code_offset);
                *location = *t_3;
            }
        }
        true
    }

    pub unsafe fn ComputeSourcePosition(info: DirectHandle<Self>, offset: i32) -> i32 {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let module = WasmTrustedInstanceData::module(
                WasmInstanceObject::trusted_data(
                    Self::GetWasmInstance(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            );
            let func_index = Self::GetWasmFunctionIndex(info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            return GetSourcePosition(module, func_index, offset as u32);
        }
        if Self::IsBuiltin(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return 0;
        }
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            Self::GetSharedFunctionInfo(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        SharedFunctionInfo::EnsureSourcePositionsAvailable(isolate, shared);
        let code = Self::code_object(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        );
        AbstractCode::SourcePosition(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<AbstractCode>(
                code,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            isolate,
            offset,
        )
    }

    pub unsafe fn GetScript(this: *const Self) -> __Cr_optional_15d95<internal_Tagged_c3d49<Script>> {
        if Self::IsWasm(this) {
            return __Cr_optional_15d95::<internal_Tagged_c3d49<Script>>::__Cr_new_T_389_124fd(
                WasmModuleObject::script(
                    WasmTrustedInstanceData::module_object(
                        WasmInstanceObject::trusted_data(
                            Self::GetWasmInstance(this).op_arrow(),
                            IsolateForSandbox::new_Isolate(Isolate::Current()),
                        )
                        .op_arrow(),
                    )
                    .op_arrow(),
                ),
            );
        }
        if Self::IsBuiltin(this) {
            return __Cr_optional_15d95::<internal_Tagged_c3d49<Script>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let script = Tagged_Object::new_TaggedImpl_1_usize(
            SharedFunctionInfo::script(Self::GetSharedFunctionInfo(this).op_arrow()).base,
        );
        if IsScript(script) {
            return __Cr_optional_15d95::<internal_Tagged_c3d49<Script>>::__Cr_new_T_389_124fd(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Script>(
                    script,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        __Cr_optional_15d95::<internal_Tagged_c3d49<Script>>::__Cr_new_nullopt_t_7c9c5(nullopt)
    }

    pub unsafe fn GetSharedFunctionInfo(this: *const Self) -> internal_Tagged_c3d49<SharedFunctionInfo> {
        JSFunction::shared(
            internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<JSFunction, Smi>, JSFunction>(
                Self::function(this),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
    }

    /// Returns the script ID if one is attached,
    /// Message::kNoScriptIdInfo otherwise.
    pub unsafe fn GetScript_Isolate_ptr(isolate: *mut Isolate, info: DirectHandle<Self>) -> MaybeDirectHandle<Script> {
        let mut script = Self::GetScript(info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if script.__Cr_to_bool_const_b2e93() {
            return MaybeDirectHandle::<Script>::new_T_259::<Script>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
                Script,
            >(
                *__Cr_optional_15d95::<internal_Tagged_c3d49<Script>>::__Cr_op_deref_67575(&raw mut script),
                isolate,
            ));
        }
        MaybeDirectHandle::<Script>::new_NullMaybeHandleType(kNullMaybeHandle)
    }
}

pub unsafe fn IsNonEmptyString(object: DirectHandle<Object>) -> bool {
    IsString(object.internal_op_deref_const_1a7e3())
        && String_::length(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                object.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        ) > 0
}

pub unsafe fn AppendFileLocation(
    isolate: *mut Isolate,
    frame: DirectHandle<CallSiteInfo>,
    builder: *mut IncrementalStringBuilder,
) {
    let script_name_or_source_url = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        CallSiteInfo::GetScriptNameOrSourceURL(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    if !IsString(script_name_or_source_url.internal_op_deref_const_1a7e3())
        && CallSiteInfo::IsEval(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        let script = CallSiteInfo::GetScript_Isolate_ptr(isolate, frame).ToHandleChecked();
        AppendEvalOrigin(isolate, script, builder);
        // Expecting source position to follow.
        IncrementalStringBuilder::AppendCStringLiteral::<3, 3>(builder, c", ".as_ptr() as *const [i8; 3]);
    }
    if IsNonEmptyString(script_name_or_source_url) {
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                script_name_or_source_url,
                SourceLocation::CurrentIfDebug(),
            ),
        );
    } else {
        // Source code does not originate from a file and is not native, but we
        // can still get the source position inside the source string, e.g. in
        // an eval string.
        IncrementalStringBuilder::AppendCStringLiteral::<12, 12>(builder, c"<anonymous>".as_ptr() as *const [i8; 12]);
    }
    let line_number = CallSiteInfo::GetLineNumber(frame);
    if line_number != Message::kNoLineNumberInfo {
        IncrementalStringBuilder::AppendCharacter(builder, b':');
        IncrementalStringBuilder::AppendInt(builder, line_number);
        let column_number = CallSiteInfo::GetColumnNumber(frame);
        if column_number != Message::kNoColumnInfo {
            IncrementalStringBuilder::AppendCharacter(builder, b':');
            IncrementalStringBuilder::AppendInt(builder, column_number);
        }
    }
}

/// Returns true iff
/// 1. the subject ends with '.' + pattern or ' ' + pattern, or
/// 2. subject == pattern.
pub unsafe fn StringEndsWithMethodName(
    isolate: *mut Isolate,
    subject: DirectHandle<String_>,
    pattern: DirectHandle<String_>,
) -> bool {
    if String_::Equals_Isolate_ptr(isolate, subject, pattern) {
        return true;
    }
    rt::local!(subject_reader, FlatStringReader);
    FlatStringReader::ctor(
        subject_reader,
        isolate,
        String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung),
    );
    let _subject_reader = rt::guard(subject_reader);
    rt::local!(pattern_reader, FlatStringReader);
    FlatStringReader::ctor(
        pattern_reader,
        isolate,
        String_::Flatten_String__DirectHandle(isolate, pattern, allocation_type::kYoung),
    );
    let _pattern_reader = rt::guard(pattern_reader);
    let mut pattern_index = FlatStringReader::length(pattern_reader).wrapping_sub(1) as i32;
    let mut subject_index = FlatStringReader::length(subject_reader).wrapping_sub(1) as i32;
    // Iterate over len + 1.
    let mut i: u32 = 0;
    while i <= FlatStringReader::length(pattern_reader) {
        if subject_index < 0 {
            return false;
        }
        let subject_char = FlatStringReader::Get(subject_reader, subject_index as u32);
        if i == FlatStringReader::length(pattern_reader) {
            if subject_char != b'.' as u32 && subject_char != b' ' as u32 {
                return false;
            }
        } else if subject_char != FlatStringReader::Get(pattern_reader, pattern_index as u32) {
            return false;
        }
        pattern_index = pattern_index.wrapping_sub(1);
        subject_index = subject_index.wrapping_sub(1);
        i = i.wrapping_add(1);
    }
    true
}

pub unsafe fn AppendMethodCall(
    isolate: *mut Isolate,
    frame: DirectHandle<CallSiteInfo>,
    builder: *mut IncrementalStringBuilder,
) {
    let type_name = CallSiteInfo::GetTypeName(frame);
    let method_name = CallSiteInfo::GetMethodName(frame);
    let function_name = DirectHandle::<Object>::new_T_669::<PrimitiveHeapObject>(CallSiteInfo::GetFunctionName(frame));
    if IsNonEmptyString(function_name) {
        let function_string = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
            function_name,
            SourceLocation::CurrentIfDebug(),
        );
        if IsNonEmptyString(type_name) {
            let type_string = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                type_name,
                SourceLocation::CurrentIfDebug(),
            );
            if String_::IsIdentifier(isolate, function_string)
                && !String_::Equals_Isolate_ptr(isolate, function_string, type_string)
            {
                IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, type_string);
                IncrementalStringBuilder::AppendCharacter(builder, b'.');
            }
        }
        IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, function_string);
        if IsNonEmptyString(method_name) {
            let method_string = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                method_name,
                SourceLocation::CurrentIfDebug(),
            );
            if !StringEndsWithMethodName(isolate, function_string, method_string) {
                IncrementalStringBuilder::AppendCStringLiteral::<6, 6>(builder, c" [as ".as_ptr() as *const [i8; 6]);
                IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, method_string);
                IncrementalStringBuilder::AppendCharacter(builder, b']');
            }
        }
    } else {
        if IsNonEmptyString(type_name) {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                builder,
                internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                    type_name,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            IncrementalStringBuilder::AppendCharacter(builder, b'.');
        }
        if IsNonEmptyString(method_name) {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                builder,
                internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                    method_name,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        } else {
            IncrementalStringBuilder::AppendCStringLiteral::<12, 12>(
                builder,
                c"<anonymous>".as_ptr() as *const [i8; 12],
            );
        }
    }
}

pub unsafe fn SerializeJSStackFrame(
    isolate: *mut Isolate,
    frame: DirectHandle<CallSiteInfo>,
    builder: *mut IncrementalStringBuilder,
) {
    let function_name = DirectHandle::<Object>::new_T_669::<PrimitiveHeapObject>(CallSiteInfo::GetFunctionName(frame));
    if CallSiteInfo::IsAsync(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        IncrementalStringBuilder::AppendCStringLiteral::<7, 7>(builder, c"async ".as_ptr() as *const [i8; 7]);
        if CallSiteInfo::IsPromiseAll(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            || CallSiteInfo::IsPromiseAny(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            || CallSiteInfo::IsPromiseAllSettled(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            if IsNonEmptyString(function_name) {
                IncrementalStringBuilder::AppendCStringLiteral::<9, 9>(builder, c"Promise.".as_ptr() as *const [i8; 9]);
                IncrementalStringBuilder::AppendString_DirectHandle_String_(
                    builder,
                    internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                        function_name,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            } else {
                IncrementalStringBuilder::AppendCStringLiteral::<12, 12>(
                    builder,
                    c"<anonymous>".as_ptr() as *const [i8; 12],
                );
            }
            IncrementalStringBuilder::AppendCStringLiteral::<9, 9>(builder, c" (index ".as_ptr() as *const [i8; 9]);
            IncrementalStringBuilder::AppendInt(builder, CallSiteInfo::GetSourcePosition(frame));
            IncrementalStringBuilder::AppendCharacter(builder, b')');
            return;
        }
    }
    if CallSiteInfo::IsMethodCall(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        AppendMethodCall(isolate, frame, builder);
    } else if CallSiteInfo::IsConstructor(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        IncrementalStringBuilder::AppendCStringLiteral::<5, 5>(builder, c"new ".as_ptr() as *const [i8; 5]);
        if IsNonEmptyString(function_name) {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                builder,
                internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                    function_name,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        } else {
            IncrementalStringBuilder::AppendCStringLiteral::<12, 12>(
                builder,
                c"<anonymous>".as_ptr() as *const [i8; 12],
            );
        }
    } else if IsNonEmptyString(function_name) {
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                function_name,
                SourceLocation::CurrentIfDebug(),
            ),
        );
    } else {
        AppendFileLocation(isolate, frame, builder);
        return;
    }
    IncrementalStringBuilder::AppendCStringLiteral::<3, 3>(builder, c" (".as_ptr() as *const [i8; 3]);
    AppendFileLocation(isolate, frame, builder);
    IncrementalStringBuilder::AppendCharacter(builder, b')');
}

pub unsafe fn SerializeWasmStackFrame(
    isolate: *mut Isolate,
    frame: DirectHandle<CallSiteInfo>,
    builder: *mut IncrementalStringBuilder,
) {
    let module_name = CallSiteInfo::GetWasmModuleName(frame);
    let function_name = DirectHandle::<Object>::new_T_669::<PrimitiveHeapObject>(CallSiteInfo::GetFunctionName(frame));
    let has_name =
        !IsNull(module_name.internal_op_deref_const_1a7e3()) || !IsNull(function_name.internal_op_deref_const_1a7e3());
    if has_name {
        if IsNull(module_name.internal_op_deref_const_1a7e3()) {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                builder,
                internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                    function_name,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        } else {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                builder,
                internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                    module_name,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            if !IsNull(function_name.internal_op_deref_const_1a7e3()) {
                IncrementalStringBuilder::AppendCharacter(builder, b'.');
                IncrementalStringBuilder::AppendString_DirectHandle_String_(
                    builder,
                    internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                        function_name,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            }
        }
        IncrementalStringBuilder::AppendCStringLiteral::<3, 3>(builder, c" (".as_ptr() as *const [i8; 3]);
    }
    let url = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        CallSiteInfo::GetScriptNameOrSourceURL(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    if IsNonEmptyString(url) {
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(url, SourceLocation::CurrentIfDebug()),
        );
    } else {
        IncrementalStringBuilder::AppendCStringLiteral::<12, 12>(builder, c"<anonymous>".as_ptr() as *const [i8; 12]);
    }
    IncrementalStringBuilder::AppendCharacter(builder, b':');
    let wasm_func_index =
        CallSiteInfo::GetWasmFunctionIndex(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
    IncrementalStringBuilder::AppendCStringLiteral::<15, 15>(builder, c"wasm-function[".as_ptr() as *const [i8; 15]);
    IncrementalStringBuilder::AppendInt(builder, wasm_func_index);
    IncrementalStringBuilder::AppendCStringLiteral::<3, 3>(builder, c"]:".as_ptr() as *const [i8; 3]);
    rt::local!(buffer, [i8; 16]);
    SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_465_20c53(base_ArrayVector_T_243_ac2ff::<i8, 16>(buffer)),
        c"0x%x".as_ptr(),
        rt::va!(CallSiteInfo::GetColumnNumber(frame).wrapping_sub(1)),
    );
    IncrementalStringBuilder::AppendCString_i8(builder, buffer as *const i8);
    if has_name {
        IncrementalStringBuilder::AppendCharacter(builder, b')');
    }
}

pub unsafe fn SerializeBuiltinStackFrame(
    isolate: *mut Isolate,
    frame: DirectHandle<CallSiteInfo>,
    builder: *mut IncrementalStringBuilder,
) {
    IncrementalStringBuilder::AppendString_DirectHandle_String_(
        builder,
        internal_Cast_T_SourceLocation_520_cef79::<PrimitiveHeapObject, String_>(
            CallSiteInfo::GetFunctionName(frame),
            SourceLocation::CurrentIfDebug(),
        ),
    );
    IncrementalStringBuilder::AppendCStringLiteral::<15, 15>(builder, c" (<anonymous>)".as_ptr() as *const [i8; 15]);
}

pub unsafe fn SerializeCallSiteInfo_IncrementalStringBuilder_ptr(
    isolate: *mut Isolate,
    frame: DirectHandle<CallSiteInfo>,
    builder: *mut IncrementalStringBuilder,
) {
    if CallSiteInfo::IsWasm(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        SerializeWasmStackFrame(isolate, frame, builder);
        return;
    }
    if CallSiteInfo::IsBuiltin(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        SerializeBuiltinStackFrame(isolate, frame, builder);
        return;
    }
    SerializeJSStackFrame(isolate, frame, builder);
}

pub unsafe fn SerializeCallSiteInfo(
    isolate: *mut Isolate,
    frame: DirectHandle<CallSiteInfo>,
    should_throw: ShouldThrow,
) -> MaybeDirectHandle<String_> {
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    SerializeCallSiteInfo_IncrementalStringBuilder_ptr(isolate, frame, builder);
    IncrementalStringBuilder::Finish(builder, should_throw)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallSiteInfo {
    pub base: Struct,
    pub code_object_: TrustedPointerMember_Union_Code_BytecodeArray_12_13,
    pub receiver_or_instance_: TaggedMember<JSAny>,
    pub function_: TaggedMember_Union_JSFunction_Smi,
    pub code_offset_or_source_position_: TaggedMember<Smi>,
    pub flags_: SmiBitFieldMember<CallSiteInfo_Flags>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallSiteInfo_Flags {
    pub base: BitFieldGroup<CallSiteInfo_Flags, u32>,
}

impl CallSiteInfo_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn is_wasm(self) -> bool {
        self.base.internal_get_const_64_fa84f::<0, { BitField_bool_0_1::base_kMask_7f9bd }>()
    }

    #[inline]
    pub unsafe fn is_strict(self) -> bool {
        self.base.internal_get_const_64_fa84f::<1, { BitField_bool_1_1::base_kMask_abb4b }>()
    }

    #[inline]
    pub unsafe fn is_constructor(self) -> bool {
        self.base.internal_get_const_64_fa84f::<2, { BitField_bool_2_1::base_kMask_79836 }>()
    }

    #[inline]
    pub unsafe fn is_async(self) -> bool {
        self.base.internal_get_const_64_fa84f::<3, { BitField_bool_3_1::base_kMask_5ca20 }>()
    }

    #[inline]
    pub unsafe fn is_builtin(self) -> bool {
        self.base.internal_get_const_64_fa84f::<4, { BitField_bool_4_1::base_kMask_3af7d }>()
    }

    #[inline]
    pub unsafe fn is_source_position_computed(self) -> bool {
        self.base.internal_get_const_64_fa84f::<5, { BitField_bool_5_1::base_kMask_1b288 }>()
    }

    #[inline]
    pub unsafe fn with_is_source_position_computed(self, value: bool) -> Self {
        self.base.with_BitField_bool_5_1(value)
    }
}

pub type CallSiteInfo_Flag = u32;
impl CallSiteInfo {
    pub const kNone: CallSiteInfo_Flag = 0;
    pub const kIsWasm: CallSiteInfo_Flag = BitField_bool_0_1::base_kMask_7f9bd;
    pub const kIsStrict: CallSiteInfo_Flag = BitField_bool_1_1::base_kMask_abb4b;
    pub const kIsConstructor: CallSiteInfo_Flag = BitField_bool_2_1::base_kMask_79836;
    pub const kIsAsync: CallSiteInfo_Flag = BitField_bool_3_1::base_kMask_5ca20;
    pub const kIsBuiltin: CallSiteInfo_Flag = BitField_bool_4_1::base_kMask_3af7d;
    pub const kIsSourcePositionComputed: CallSiteInfo_Flag = BitField_bool_5_1::base_kMask_1b288;
    pub const kIsDeferredBaselineFrame: CallSiteInfo_Flag = BitField_bool_6_1::base_kMask_f0941;
}

/// For delayed CallSiteInfo creation (storing the raw data for several
/// CallSiteInfos in a FixedArray).
pub type CallSiteInfo_Fields = u32;
impl CallSiteInfo {
    pub const kCode: CallSiteInfo_Fields = 0;
    pub const kReceiver: CallSiteInfo_Fields = 1;
    pub const kFunction: CallSiteInfo_Fields = 2;
    pub const kOffset: CallSiteInfo_Fields = 3;
    pub const kFlags: CallSiteInfo_Fields = 4;
    pub const kCount: CallSiteInfo_Fields = 5;

    /// Deferred flags: defined in the Torque bitfield, but only meaningful in
    /// raw capture arrays.  Stripped before creating actual CallSiteInfo objects.
    pub const kDeferredFlagsMask: i32 = Self::kIsDeferredBaselineFrame as i32;
}
