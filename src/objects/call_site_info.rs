// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/call-site-info-inl.h, src/objects/call-site-info.cc, src/objects/call-site-info.h

use crate::include::v8_message::Message;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::span::span_i8;
use crate::lib::string_view::string_view;
use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_bool_1_1, BitField_bool_2_1, BitField_bool_3_1, BitField_bool_4_1, BitField_bool_5_1,
    BitField_bool_6_1,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::base::vector::ArrayVector_i8_16;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{ShouldThrow, allocation_type, kAcquireLoad, kStartAtReceiver, kThrowOnError};
use crate::src::copies::base::logging::CmpLTImpl_u32_i32;
use crate::src::copies::lib::__optional::optional::{optional_DisallowSandboxAccess, optional_Tagged_Script};
use crate::src::debug::debug_wasm_objects::GetWasmFunctionDebugName;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_1ba2, DirectHandle_CallSiteInfo, DirectHandle_FixedArray, DirectHandle_JSAny, DirectHandle_JSFunction,
    DirectHandle_JSReceiver, DirectHandle_Object, DirectHandle_PrimitiveHeapObject, DirectHandle_Script,
    DirectHandle_SharedFunctionInfo, DirectHandle_String_, DirectHandle_WasmModuleObject, Handle_FixedArray,
    Handle_Script, Handle_SharedFunctionInfo, Handle_String_, direct_handle_JSAny, direct_handle_PrimitiveHeapObject,
    direct_handle_Script_Tagged_Script_Isolate_ptr_140, direct_handle_WasmModuleObject,
    direct_handle_WasmTrustedInstanceData, handle_BytecodeArray, handle_Code, handle_String_,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_PrimitiveHeapObject, MaybeDirectHandle_Script, MaybeDirectHandle_String_, kNullMaybeHandle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_99f85;
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::casting::{
    Cast_07a7, Cast_AbstractCode_HeapObject_Tagged, Cast_AccessorPair_Object_DirectHandle,
    Cast_AccessorPair_Object_Tagged, Cast_BytecodeWrapper_e980, Cast_CodeWrapper_Object_DirectHandle,
    Cast_CodeWrapper_Object_Tagged, Cast_JSAny_Object_DirectHandle, Cast_JSFunction_d281, Cast_JSFunction_f550,
    Cast_JSGlobalObject_JSObject_Tagged, Cast_JSObject_JSPrototype_Tagged, Cast_Name_String__Handle,
    Cast_Script_HeapObject_Tagged, Cast_Script_Object_Tagged, Cast_Smi_Union_JSFunction_Smi_Tagged, Cast_String__8577,
    Cast_String__Object_DirectHandle, Cast_String__Object_Tagged, Cast_WasmInstanceObject_JSAny_Tagged, Cast_b946,
    CheckedCast_b708,
};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{Dictionary_GlobalDictionary_84a6, Dictionary_NameDictionary_67b6, GlobalDictionary};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::IsClassInitializerFunction;
use crate::src::objects::hash_table::{HashTableBase, HashTable_GlobalDictionary_a754, HashTable_NameDictionary_bcd9};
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
use crate::src::objects::objects::{IsAccessCheckNeeded_Tagged_HeapObject, Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{IsNull, IsNullOrUndefined, IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::property_details::property_location;
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::script::{Script, Script_PositionInfo, script_offset_flag, script_type};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatStringReader, String_};
use crate::src::objects::struct_::{AccessorPair, Struct};
use crate::src::objects::tagged::{
    Tagged_GlobalDictionary, Tagged_HeapObject, Tagged_JSAny, Tagged_JSFunction, Tagged_JSObject, Tagged_JSReceiver,
    Tagged_NameDictionary, Tagged_Object, Tagged_PrimitiveHeapObject, Tagged_SharedFunctionInfo,
    Tagged_Union_JSFunction_Smi, Tagged_WasmInstanceObject, internal_Tagged_f805_8f805,
};
use crate::src::objects::tagged_field::{
    TaggedMember_JSAny, TaggedMember_Smi, TaggedMember_Union_JSFunction_Smi, internal_SmiBitFieldMember_Flags_08213,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::TrustedPointerMember_Union_Code_BytecodeArray_12_13;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::wasm::wasm_module::{GetSourcePosition, GetWasmFunctionOffset};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject, WasmTrustedInstanceData};

impl CallSiteInfo {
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
        receiver_or_instance: Tagged_JSAny,
        function: Tagged_Union_JSFunction_Smi,
        code_object: internal_Tagged_f805_8f805,
        code_offset_or_source_position: i32,
        flags: i32,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).call_site_info_map());
        TrustedPointerMember_Union_Code_BytecodeArray_12_13::ctor(&raw mut (*this).code_object_, witness, code_object);
        TaggedMember_JSAny::ctor(&raw mut (*this).receiver_or_instance_, witness, receiver_or_instance);
        TaggedMember_Union_JSFunction_Smi::ctor(&raw mut (*this).function_, witness, function);
        TaggedMember_Smi::ctor(
            &raw mut (*this).code_offset_or_source_position_,
            Smi::FromInt(code_offset_or_source_position),
        );
        internal_SmiBitFieldMember_Flags_08213::ctor(&raw mut (*this).flags_, CallSiteInfo_Flags::new(flags as u32));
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
    pub unsafe fn receiver_or_instance(this: *const Self) -> Tagged_JSAny { (*this).receiver_or_instance_.load() }

    #[inline]
    pub unsafe fn function(this: *const Self) -> Tagged_Union_JSFunction_Smi { (*this).function_.load() }

    #[inline]
    pub unsafe fn code_offset_or_source_position(this: *const Self) -> i32 {
        (*this).code_offset_or_source_position_.load().value()
    }

    #[inline]
    pub unsafe fn set_code_offset_or_source_position(this: *mut Self, value: i32, mode: WriteBarrierMode) {
        TaggedMember_Smi::store(
            &raw mut (*this).code_offset_or_source_position_,
            &raw mut (*this).base.base,
            Smi::FromInt(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> CallSiteInfo_Flags { (*this).flags_.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: CallSiteInfo_Flags) {
        internal_SmiBitFieldMember_Flags_08213::store(&raw mut (*this).flags_, value);
    }

    // static
    pub unsafe fn ConstructFromRawData(
        isolate: *mut Isolate,
        frames: DirectHandle_FixedArray,
        index: i32,
    ) -> DirectHandle_CallSiteInfo {
        let base_index: i32 = index.wrapping_mul(Self::kCount as i32);
        let receiver = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::get(
                frames.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                base_index.wrapping_add(Self::kReceiver as i32) as u32,
            ),
            isolate,
        );
        let function = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::get(
                frames.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                base_index.wrapping_add(Self::kFunction as i32) as u32,
            ),
            isolate,
        );
        let code_obj = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::get(
                frames.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                base_index.wrapping_add(Self::kCode as i32) as u32,
            ),
            isolate,
        );
        let mut resolved_code = DirectHandle_1ba2::new();
        if IsCodeWrapper(code_obj.op_deref()) {
            resolved_code = DirectHandle_1ba2::new_Code(handle_Code(
                CodeWrapper::code(
                    Cast_CodeWrapper_Object_DirectHandle(code_obj, SourceLocation::CurrentIfDebug())
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                ),
                isolate,
            ));
        } else if IsBytecodeWrapper(code_obj.op_deref()) {
            resolved_code = DirectHandle_1ba2::new_BytecodeArray(handle_BytecodeArray(
                BytecodeWrapper::bytecode(
                    Cast_BytecodeWrapper_e980(code_obj, SourceLocation::CurrentIfDebug())
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                ),
                isolate,
            ));
        } else if IsUndefined(code_obj.op_deref()) {
            resolved_code = DirectHandle_1ba2::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        let offset = Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            frames.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            base_index.wrapping_add(Self::kOffset as i32) as u32,
        ));
        let flags = Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            frames.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            base_index.wrapping_add(Self::kFlags as i32) as u32,
        ));
        DirectHandle_CallSiteInfo::new_CallSiteInfo(Factory::NewCallSiteInfo(
            Isolate::factory(isolate),
            Cast_JSAny_Object_DirectHandle(receiver, SourceLocation::CurrentIfDebug()),
            Cast_b946(function, SourceLocation::CurrentIfDebug()),
            resolved_code,
            offset,
            flags,
        ))
    }

    // static
    pub unsafe fn ExpandDeferredFrames(isolate: *mut Isolate, raw_data: Handle_FixedArray) -> Handle_FixedArray {
        let entry_count = (*SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*raw_data.op_arrow().op_arrow()).base.base,
        )) / Self::kCount) as i32;
        // Resolve deferred baseline frames in-place (PC offset → bytecode offset).
        for i in 0..entry_count {
            let base: i32 = i.wrapping_mul(Self::kCount as i32);
            let flags = Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                raw_data.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                base.wrapping_add(Self::kFlags as i32) as u32,
            ));
            if (flags as u32 & Self::kIsDeferredBaselineFrame) != 0 {
                // Resolve the bytecode offset from the raw PC offset.
                let code_obj = TaggedArrayBase_FixedArray_Object::get(
                    raw_data.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    base.wrapping_add(Self::kCode as i32) as u32,
                );
                rt::check!(IsCodeWrapper(code_obj), V8_Fatal, c"IsCodeWrapper(code_obj)");
                let code = CodeWrapper::code(
                    Cast_CodeWrapper_Object_Tagged(code_obj, SourceLocation::CurrentIfDebug()).op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                );
                let pc_offset = Smi::ToUInt(TaggedArrayBase_FixedArray_Object::get(
                    raw_data.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    base.wrapping_add(Self::kOffset as i32) as u32,
                ));
                let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                    &raw mut no_sandbox_access,
                    c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                );
                let _cmp = CmpLTImpl_u32_i32(pc_offset, Code::instruction_size(code.op_arrow()));
                rt::check!(_cmp, V8_Fatal, c"pc_offset < code->instruction_size()");
                let bytecode_array = Code::GetBaselineBytecodeArray(code.op_arrow());
                let bytecode_offset = Code::GetBytecodeOffsetForBaselinePC(
                    code.op_arrow(),
                    Code::instruction_start(code.op_arrow()).wrapping_add(pc_offset as usize),
                    bytecode_array,
                );
                TaggedArrayBase_FixedArray_Object::set(
                    raw_data.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    base.wrapping_add(Self::kCode as i32) as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(BytecodeArray::wrapper(bytecode_array.op_arrow()).base.base),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    raw_data.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    base.wrapping_add(Self::kOffset as i32) as u32,
                    Smi::FromInt(bytecode_offset),
                );
                // Strip deferred flags.
                let clean_flags: i32 = flags & !Self::kDeferredFlagsMask;
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    raw_data.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    base.wrapping_add(Self::kFlags as i32) as u32,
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
        let fun = Cast_JSFunction_f550(Self::function(this), SourceLocation::CurrentIfDebug());
        fun.base.base.op_eq_1_usize(
            Context::promise_all(JSFunction::native_context(fun.op_arrow()).op_arrow() as *const Context).base.base,
        )
    }

    pub unsafe fn IsPromiseAllSettled(this: *const Self) -> bool {
        if !Self::IsAsync(this) {
            return false;
        }
        let fun = Cast_JSFunction_f550(Self::function(this), SourceLocation::CurrentIfDebug());
        fun.base.base.op_eq_1_usize(
            Context::promise_all_settled(JSFunction::native_context(fun.op_arrow()).op_arrow() as *const Context)
                .base
                .base,
        )
    }

    pub unsafe fn IsPromiseAny(this: *const Self) -> bool {
        if !Self::IsAsync(this) {
            return false;
        }
        let fun = Cast_JSFunction_f550(Self::function(this), SourceLocation::CurrentIfDebug());
        fun.base.base.op_eq_1_usize(
            Context::promise_any(JSFunction::native_context(fun.op_arrow()).op_arrow() as *const Context).base.base,
        )
    }

    pub unsafe fn IsNative(this: *const Self) -> bool {
        if Self::IsBuiltin(this) {
            return true;
        }
        let mut script = Self::GetScript(this);
        if script.to_bool() {
            return Script::type_((*optional_Tagged_Script::value(&raw mut script)).op_arrow()) == script_type::kNative;
        }
        false
    }

    pub unsafe fn IsEval(this: *const Self) -> bool {
        let mut script = Self::GetScript(this);
        if script.to_bool() {
            return Script::has_eval_origin((*optional_Tagged_Script::value(&raw mut script)).op_arrow());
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

    // static
    pub unsafe fn GetLineNumber(info: DirectHandle_CallSiteInfo) -> i32 {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().op_arrow().op_arrow()) {
            return 1;
        }
        let mut script = DirectHandle_Script::new();
        if Self::GetScript_Isolate_ptr(isolate, info).ToHandle_Script(&raw mut script) {
            let position = Self::GetSourcePosition(info);
            let mut line_number: i32 = Script::GetLineNumber_DirectHandle_Script(script, position).wrapping_add(1);
            if Script::HasSourceURLComment(script.op_arrow().op_arrow().op_arrow()) {
                line_number = line_number.wrapping_sub(Script::line_offset(script.op_arrow().op_arrow().op_arrow()));
            }
            return line_number;
        }
        Message::kNoLineNumberInfo
    }

    // static
    pub unsafe fn GetColumnNumber(callsite_info: DirectHandle_CallSiteInfo) -> i32 {
        let isolate = Isolate::Current();
        let position = Self::GetSourcePosition(callsite_info);
        if Self::IsWasm(callsite_info.op_arrow().op_arrow().op_arrow()) {
            return position.wrapping_add(1);
        }
        let mut script = DirectHandle_Script::new();
        if Self::GetScript_Isolate_ptr(isolate, callsite_info).ToHandle_Script(&raw mut script) {
            let mut position_info = Script_PositionInfo::new();
            Script::GetPositionInfo_DirectHandle_Script(
                script,
                position,
                &raw mut position_info,
                script_offset_flag::kWithOffset,
            );
            let mut column_number: i32 = position_info.column.wrapping_add(1);
            if Script::HasSourceURLComment(script.op_arrow().op_arrow().op_arrow())
                && position_info.line == Script::line_offset(script.op_arrow().op_arrow().op_arrow())
            {
                column_number =
                    column_number.wrapping_sub(Script::column_offset(script.op_arrow().op_arrow().op_arrow()));
            }
            return column_number;
        }
        Message::kNoColumnInfo
    }

    // static
    pub unsafe fn GetEnclosingLineNumber(info: DirectHandle_CallSiteInfo) -> i32 {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().op_arrow().op_arrow()) {
            return 1;
        }
        let mut script = DirectHandle_Script::new();
        if !Self::GetScript_Isolate_ptr(isolate, info).ToHandle_Script(&raw mut script) {
            return Message::kNoLineNumberInfo;
        }
        let position = SharedFunctionInfo::function_token_position(
            Self::GetSharedFunctionInfo(info.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        Script::GetLineNumber_DirectHandle_Script(script, position).wrapping_add(1)
    }

    // static
    pub unsafe fn GetEnclosingColumnNumber(info: DirectHandle_CallSiteInfo) -> i32 {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().op_arrow().op_arrow()) {
            // TODO(clemensb): This can load the wrong module via in-sandbox corruption.
            let module = WasmTrustedInstanceData::module(
                WasmInstanceObject::trusted_data(
                    Self::GetWasmInstance(info.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            );
            let func_index = Self::GetWasmFunctionIndex(info.op_arrow().op_arrow().op_arrow());
            return GetWasmFunctionOffset(module, func_index);
        }
        let mut script = DirectHandle_Script::new();
        if !Self::GetScript_Isolate_ptr(isolate, info).ToHandle_Script(&raw mut script) {
            return Message::kNoColumnInfo;
        }
        let position = SharedFunctionInfo::function_token_position(
            Self::GetSharedFunctionInfo(info.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        Script::GetColumnNumber_DirectHandle_Script(script, position).wrapping_add(1)
    }

    pub unsafe fn GetScriptId(this: *const Self) -> i32 {
        let mut script = Self::GetScript(this);
        if script.to_bool() {
            return Script::id((*optional_Tagged_Script::value(&raw mut script)).op_arrow());
        }
        Message::kNoScriptIdInfo
    }

    pub unsafe fn GetScriptName(this: *const Self) -> Tagged_Object {
        let mut script = Self::GetScript(this);
        if script.to_bool() {
            return Script::name((*optional_Tagged_Script::value(&raw mut script)).op_arrow());
        }
        Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(Isolate::Current()).null_value().base.base.base,
        )
    }

    pub unsafe fn GetScriptNameOrSourceURL(this: *const Self) -> Tagged_Object {
        let mut script = Self::GetScript(this);
        if script.to_bool() {
            return Script::GetNameOrSourceURL((*optional_Tagged_Script::value(&raw mut script)).op_arrow());
        }
        Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(Isolate::Current()).null_value().base.base.base,
        )
    }

    pub unsafe fn GetScriptSource(this: *const Self) -> Tagged_Object {
        let mut script = Self::GetScript(this);
        if script.to_bool() {
            if Script::HasValidSource((*optional_Tagged_Script::value(&raw mut script)).op_arrow()) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    Script::source((*optional_Tagged_Script::value(&raw mut script)).op_arrow()).base.base,
                );
            }
        }
        Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(Isolate::Current()).null_value().base.base.base,
        )
    }

    pub unsafe fn GetScriptSourceMappingURL(this: *const Self) -> Tagged_Object {
        let mut script = Self::GetScript(this);
        if script.to_bool() {
            return Script::source_mapping_url((*optional_Tagged_Script::value(&raw mut script)).op_arrow());
        }
        Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(Isolate::Current()).null_value().base.base.base,
        )
    }

    // static
    pub unsafe fn GetScriptHash(info: DirectHandle_CallSiteInfo) -> DirectHandle_String_ {
        let mut script = DirectHandle_Script::new();
        let isolate = Isolate::Current();
        if !Self::GetScript_Isolate_ptr(isolate, info).ToHandle_Script(&raw mut script) {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        if Script::HasValidSource(script.op_arrow().op_arrow().op_arrow()) {
            return Script::GetScriptHash(isolate, script, false);
        }
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    }
}

pub unsafe fn AppendEvalOrigin(
    isolate: *mut Isolate,
    script: DirectHandle_Script,
    builder: *mut IncrementalStringBuilder,
) {
    let source_url = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Script::GetNameOrSourceURL(script.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    if IsString(source_url.op_deref()) {
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            Cast_String__Object_DirectHandle(source_url, SourceLocation::CurrentIfDebug()),
        );
        return;
    }
    let mut current_script = script;
    let mut nesting: i32 = 0;
    while !IncrementalStringBuilder::HasOverflowed(builder) {
        IncrementalStringBuilder::AppendCStringLiteral_9(builder, c"eval at ".as_ptr() as *const [i8; 9]);
        if !Script::has_eval_from_shared(current_script.op_arrow().op_arrow().op_arrow()) {
            IncrementalStringBuilder::AppendCStringLiteral_12(builder, c"<anonymous>".as_ptr() as *const [i8; 12]);
            break;
        }
        let eval_shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            Script::eval_from_shared(current_script.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let eval_name = DirectHandle_String_::new_String_(SharedFunctionInfo::DebugName(
            isolate,
            eval_shared,
            AllowAllocation::new(true),
        ));
        if String_::length(eval_name.op_arrow().op_arrow().op_arrow()) != 0 {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, eval_name);
        } else {
            IncrementalStringBuilder::AppendCStringLiteral_12(builder, c"<anonymous>".as_ptr() as *const [i8; 12]);
        }
        if !IsScript_Tagged_HeapObject(SharedFunctionInfo::script(eval_shared.op_arrow().op_arrow().op_arrow())) {
            break;
        }
        let eval_script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(eval_shared.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        IncrementalStringBuilder::AppendCStringLiteral_3(builder, c" (".as_ptr() as *const [i8; 3]);
        nesting = nesting.wrapping_add(1);
        if Script::has_eval_origin(eval_script.op_arrow().op_arrow().op_arrow()) {
            // Eval script originated from another eval.
            let eval_source_url = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                Script::GetNameOrSourceURL(eval_script.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            if IsString(eval_source_url.op_deref()) {
                IncrementalStringBuilder::AppendString_DirectHandle_String_(
                    builder,
                    Cast_String__Object_DirectHandle(eval_source_url, SourceLocation::CurrentIfDebug()),
                );
                break;
            }
            current_script = eval_script;
            continue;
        }
        // eval script originated from "real" source.
        let eval_script_name = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Script::name(eval_script.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        if IsString(eval_script_name.op_deref()) {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                builder,
                Cast_String__Object_DirectHandle(eval_script_name, SourceLocation::CurrentIfDebug()),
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
            IncrementalStringBuilder::AppendCStringLiteral_15(builder, c"unknown source".as_ptr() as *const [i8; 15]);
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
    // static
    pub unsafe fn GetEvalOrigin(info: DirectHandle_CallSiteInfo) -> MaybeDirectHandle_PrimitiveHeapObject {
        let isolate = Isolate::Current();
        let mut script = DirectHandle_Script::new();
        if !Self::GetScript_Isolate_ptr(isolate, info).ToHandle_Script(&raw mut script)
            || !Script::has_eval_origin(script.op_arrow().op_arrow().op_arrow())
        {
            return MaybeDirectHandle_PrimitiveHeapObject::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
        let source_url = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Script::GetNameOrSourceURL(script.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        if IsString(source_url.op_deref()) {
            return MaybeDirectHandle_PrimitiveHeapObject::new_String_(Cast_String__Object_DirectHandle(
                source_url,
                SourceLocation::CurrentIfDebug(),
            ));
        }
        let mut builder = rt::room!(IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(&raw mut builder, isolate);
        AppendEvalOrigin(isolate, script, &raw mut builder);
        MaybeDirectHandle_PrimitiveHeapObject::new_String__MaybeDirectHandle_String_(IncrementalStringBuilder::Finish(
            &raw mut builder,
            kThrowOnError,
        ))
    }

    // static
    pub unsafe fn GetFunctionName(info: DirectHandle_CallSiteInfo) -> DirectHandle_PrimitiveHeapObject {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().op_arrow().op_arrow()) {
            let module_object = DirectHandle_WasmModuleObject::new_Tagged_WasmModuleObject(
                WasmInstanceObject::module_object(
                    Self::GetWasmInstance(info.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ),
                isolate,
            );
            let func_index = Self::GetWasmFunctionIndex(info.op_arrow().op_arrow().op_arrow());
            let mut name = DirectHandle_String_::new();
            if WasmModuleObject::GetFunctionNameOrNull(isolate, module_object, func_index)
                .ToHandle_String_(&raw mut name)
            {
                return DirectHandle_PrimitiveHeapObject::new_String__DirectHandle_String_(name);
            }
            return DirectHandle_PrimitiveHeapObject::new_Null(FactoryBase_Factory::null_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
        if Self::IsBuiltin(info.op_arrow().op_arrow().op_arrow()) {
            let builtin = Builtins::FromInt(
                Cast_Smi_Union_JSFunction_Smi_Tagged(
                    Self::function(info.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .value(),
            );
            return DirectHandle_PrimitiveHeapObject::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                Builtins::NameForStackTrace(isolate, builtin),
                allocation_type::kYoung,
            ));
        }
        let function = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_f550(
                Self::function(info.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if SharedFunctionInfo::HasBuiltinId(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow()) {
            let builtin = SharedFunctionInfo::builtin_id(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            );
            let maybe_known_name = Builtins::NameForStackTrace(isolate, builtin);
            if !maybe_known_name.is_null() {
                // This is for cases where using the builtin's name allows us to print
                // e.g. "String.indexOf", instead of just "indexOf" which is what we
                // would infer below.
                return DirectHandle_PrimitiveHeapObject::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    maybe_known_name,
                    allocation_type::kYoung,
                ));
            }
        }
        let mut name = JSFunction::GetDebugName(isolate, function, AllowAllocation::new(true));
        if String_::length(name.op_arrow().op_arrow().op_arrow()) != 0 {
            return DirectHandle_PrimitiveHeapObject::new_String__DirectHandle_String_(name);
        }
        if Self::IsEval(info.op_arrow().op_arrow().op_arrow()) {
            return DirectHandle_PrimitiveHeapObject::new_InternalizedString(FactoryBase_Factory::eval_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
        DirectHandle_PrimitiveHeapObject::new_Null(FactoryBase_Factory::null_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    }

    // static
    pub unsafe fn GetFunctionDebugName(info: DirectHandle_CallSiteInfo) -> DirectHandle_String_ {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().op_arrow().op_arrow()) {
            return GetWasmFunctionDebugName(
                isolate,
                direct_handle_WasmTrustedInstanceData(
                    WasmInstanceObject::trusted_data(
                        Self::GetWasmInstance(info.op_arrow().op_arrow().op_arrow()).op_arrow(),
                        IsolateForSandbox::new_Isolate(isolate),
                    ),
                    isolate,
                ),
                Self::GetWasmFunctionIndex(info.op_arrow().op_arrow().op_arrow()),
            );
        }
        if Self::IsBuiltin(info.op_arrow().op_arrow().op_arrow()) {
            return Cast_String__8577(Self::GetFunctionName(info), SourceLocation::CurrentIfDebug());
        }
        let function = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_f550(
                Self::function(info.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut name = JSFunction::GetDebugName(isolate, function, AllowAllocation::new(true));
        if String_::length(name.op_arrow().op_arrow().op_arrow()) == 0
            && Self::IsEval(info.op_arrow().op_arrow().op_arrow())
        {
            name = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::eval_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        name
    }
}

pub unsafe fn InferMethodNameFromFastObject(
    isolate: *mut Isolate,
    receiver: Tagged_JSObject,
    fun: Tagged_JSFunction,
    mut name: Tagged_PrimitiveHeapObject,
) -> Tagged_PrimitiveHeapObject {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let map = HeapObject::map(&raw const (*receiver.op_arrow()).base.base);
    let descriptors = Map::instance_descriptors(map.op_arrow());
    let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow());
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let key = Tagged_PrimitiveHeapObject::new_Name(DescriptorArray::GetKey(descriptors.op_arrow(), i));
            if IsSymbol_Tagged_HeapObject(key.base) {
                break 'next;
            }
            let details = DescriptorArray::GetDetails(descriptors.op_arrow(), i);
            if details.IsDontEnum() {
                break 'next;
            }
            let mut value = Tagged_Object::new();
            if details.location() == property_location::kField {
                let field_index = FieldIndex::ForDetails(map, details);
                if field_index.is_double() {
                    break 'next;
                }
                value = JSObject::RawFastPropertyAt(receiver.op_arrow(), field_index).base;
            } else {
                value = DescriptorArray::GetStrongValue(descriptors.op_arrow(), i);
            }
            if value.base.op_ne_1_usize(fun.base.base) {
                if !IsAccessorPair(value) {
                    break 'next;
                }
                let pair = Cast_AccessorPair_Object_Tagged(value, SourceLocation::CurrentIfDebug());
                if AccessorPair::getter(pair.op_arrow()).base.op_ne_1_usize(fun.base.base)
                    && AccessorPair::setter(pair.op_arrow()).base.op_ne_1_usize(fun.base.base)
                {
                    break 'next;
                }
            }
            if name.base.base.op_ne_1_usize(key.base.base) {
                name = if IsUndefined_Tagged_HeapObject(name.base) {
                    key
                } else {
                    Tagged_PrimitiveHeapObject::new_ReadOnly_Null(roots.null_value())
                };
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    name
}

pub unsafe fn InferMethodNameFromDictionary_GlobalDictionary(
    isolate: *mut Isolate,
    dictionary: Tagged_GlobalDictionary,
    fun: Tagged_JSFunction,
    mut name: Tagged_PrimitiveHeapObject,
) -> Tagged_PrimitiveHeapObject {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut range_1 = HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow()).base.base.base.base);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            if !HashTable_GlobalDictionary_a754::ToKey_ReadOnlyRoots(
                &raw mut (*dictionary.op_arrow()).base.base.base,
                roots,
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            if IsSymbol(key) {
                break 'next;
            }
            let details = Dictionary_GlobalDictionary_84a6::DetailsAt(&raw mut (*dictionary.op_arrow()).base.base, i);
            if details.IsDontEnum() {
                break 'next;
            }
            let value = GlobalDictionary::ValueAt(dictionary.op_arrow(), i);
            if value.base.op_ne_1_usize(fun.base.base) {
                if !IsAccessorPair(value) {
                    break 'next;
                }
                let pair = Cast_AccessorPair_Object_Tagged(value, SourceLocation::CurrentIfDebug());
                if AccessorPair::getter(pair.op_arrow()).base.op_ne_1_usize(fun.base.base)
                    && AccessorPair::setter(pair.op_arrow()).base.op_ne_1_usize(fun.base.base)
                {
                    break 'next;
                }
            }
            if name.base.base.op_ne_1_usize(key.base) {
                name = if IsUndefined_Tagged_HeapObject(name.base) {
                    Cast_07a7(key, SourceLocation::CurrentIfDebug())
                } else {
                    Tagged_PrimitiveHeapObject::new_ReadOnly_Null(roots.null_value())
                };
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    name
}

pub unsafe fn InferMethodNameFromDictionary_NameDictionary(
    isolate: *mut Isolate,
    dictionary: Tagged_NameDictionary,
    fun: Tagged_JSFunction,
    mut name: Tagged_PrimitiveHeapObject,
) -> Tagged_PrimitiveHeapObject {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut range_1 = HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow()).base.base.base.base);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            if !HashTable_NameDictionary_bcd9::ToKey_ReadOnlyRoots(
                &raw mut (*dictionary.op_arrow()).base.base.base,
                roots,
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            if IsSymbol(key) {
                break 'next;
            }
            let details = Dictionary_NameDictionary_67b6::DetailsAt(&raw mut (*dictionary.op_arrow()).base.base, i);
            if details.IsDontEnum() {
                break 'next;
            }
            let value = Dictionary_NameDictionary_67b6::ValueAt(&raw mut (*dictionary.op_arrow()).base.base, i);
            if value.base.op_ne_1_usize(fun.base.base) {
                if !IsAccessorPair(value) {
                    break 'next;
                }
                let pair = Cast_AccessorPair_Object_Tagged(value, SourceLocation::CurrentIfDebug());
                if AccessorPair::getter(pair.op_arrow()).base.op_ne_1_usize(fun.base.base)
                    && AccessorPair::setter(pair.op_arrow()).base.op_ne_1_usize(fun.base.base)
                {
                    break 'next;
                }
            }
            if name.base.base.op_ne_1_usize(key.base) {
                name = if IsUndefined_Tagged_HeapObject(name.base) {
                    Cast_07a7(key, SourceLocation::CurrentIfDebug())
                } else {
                    Tagged_PrimitiveHeapObject::new_ReadOnly_Null(roots.null_value())
                };
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    name
}

pub unsafe fn InferMethodName(
    isolate: *mut Isolate,
    receiver: Tagged_JSReceiver,
    fun: Tagged_JSFunction,
) -> Tagged_PrimitiveHeapObject {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut name = Tagged_PrimitiveHeapObject::new_ReadOnly_Undefined(roots.undefined_value());
    {
        let mut it = rt::room!(PrototypeIterator);
        PrototypeIterator::ctor(&raw mut it, isolate, receiver, kStartAtReceiver, PrototypeIterator::END_AT_NULL);
        'outer: while !PrototypeIterator::IsAtEnd(&raw const it) {
            'next: {
                let current = PrototypeIterator::GetCurrent_JSPrototype(&raw const it);
                if IsWasmObject_Tagged_HeapObject(current.base) {
                    break 'next;
                }
                if !IsJSObject_Tagged_HeapObject(current.base) {
                    break 'outer;
                }
                let object = Cast_JSObject_JSPrototype_Tagged(current, SourceLocation::CurrentIfDebug());
                if IsAccessCheckNeeded_Tagged_HeapObject(object.base) {
                    break 'outer;
                }
                if JSReceiver::HasFastProperties(object.op_arrow() as *const JSReceiver) {
                    name = InferMethodNameFromFastObject(isolate, object, fun, name);
                } else if IsJSGlobalObject_Tagged_HeapObject(object.base) {
                    name = InferMethodNameFromDictionary_GlobalDictionary(
                        isolate,
                        JSGlobalObject::global_dictionary(
                            Cast_JSGlobalObject_JSObject_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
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
            PrototypeIterator::Advance(&raw mut it);
        }
    }
    if IsUndefined_Tagged_HeapObject(name.base) {
        return Tagged_PrimitiveHeapObject::new_ReadOnly_Null(roots.null_value());
    }
    name
}

impl CallSiteInfo {
    // static
    pub unsafe fn GetMethodName(info: DirectHandle_CallSiteInfo) -> DirectHandle_Object {
        let isolate = Isolate::Current();
        let receiver_or_instance = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Self::receiver_or_instance(info.op_arrow().op_arrow().op_arrow()).base,
            isolate,
        );
        if Self::IsWasm(info.op_arrow().op_arrow().op_arrow()) {
            return DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ));
        }
        if IsNullOrUndefined(receiver_or_instance.op_deref()) {
            return DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ));
        }
        let function = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_f550(
                Self::function(info.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        // Class members initializer function is not a method.
        if IsClassInitializerFunction(SharedFunctionInfo::kind(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        )) {
            return DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ));
        }
        let receiver: DirectHandle_JSReceiver =
            Object::ToObject_Object_DirectHandle(isolate, receiver_or_instance, std::ptr::null::<i8>())
                .ToHandleChecked();
        let mut name = Handle_String_::new_Tagged_String__Isolate_ptr(
            SharedFunctionInfo::Name(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow()),
            isolate,
        );
        name = String_::Flatten_String__Handle(isolate, name, allocation_type::kYoung);
        // ES2015 gives getters and setters name prefixes which must
        // be stripped to find the property name.
        if String_::HasOneBytePrefix(name.op_arrow().op_arrow(), string_view { __data_: c"get ".as_ptr(), __size_: 4 })
            || String_::HasOneBytePrefix(
                name.op_arrow().op_arrow(),
                string_view { __data_: c"set ".as_ptr(), __size_: 4 },
            )
        {
            name = Factory::NewProperSubString(
                Isolate::factory(isolate),
                DirectHandle_String_::new_String_(name),
                4,
                String_::length(name.op_arrow().op_arrow()),
            );
        } else if String_::length(name.op_arrow().op_arrow()) == 0 {
            // The function doesn't have a meaningful "name" property, however
            // the parser does store an inferred name "o.foo" for the common
            // case of `o.foo = function() {...}`, so see if we can derive a
            // property name to guess from that.
            name = handle_String_(
                SharedFunctionInfo::inferred_name(
                    JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ),
                isolate,
            );
            let mut index = String_::length(name.op_arrow().op_arrow()) as i32;
            while {
                index = index.wrapping_sub(1);
                index
            } >= 0
            {
                if String_::Get_Isolate_ptr(name.op_arrow().op_arrow(), index as u32, isolate) == b'.' as u16 {
                    name = Factory::NewProperSubString(
                        Isolate::factory(isolate),
                        DirectHandle_String_::new_String_(name),
                        index.wrapping_add(1) as u32,
                        String_::length(name.op_arrow().op_arrow()),
                    );
                    break;
                }
            }
        }
        if String_::length(name.op_arrow().op_arrow()) != 0 {
            let mut key = rt::room!(PropertyKey);
            PropertyKey::ctor_Handle(
                &raw mut key,
                isolate,
                Cast_Name_String__Handle(name, SourceLocation::CurrentIfDebug()),
            );
            let mut it = rt::room!(LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                &raw mut it,
                isolate,
                DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                key,
                LookupIterator::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR,
            );
            if LookupIterator::state(&raw const it) as i32 == LookupIterator::DATA as i32 {
                if LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true))
                    .base
                    .is_identical_to_JSFunction(function)
                {
                    return DirectHandle_Object::new_String_(name);
                }
            } else if LookupIterator::state(&raw const it) as i32 == LookupIterator::ACCESSOR as i32 {
                let accessors = LookupIterator::GetAccessors(&raw const it);
                if IsAccessorPair(accessors.op_deref()) {
                    let pair = Cast_AccessorPair_Object_DirectHandle(accessors, SourceLocation::CurrentIfDebug());
                    if AccessorPair::getter(pair.op_arrow().op_arrow().op_arrow())
                        .base
                        .op_eq_1_usize(function.op_deref().base.base)
                        || AccessorPair::setter(pair.op_arrow().op_arrow().op_arrow())
                            .base
                            .op_eq_1_usize(function.op_deref().base.base)
                    {
                        return DirectHandle_Object::new_String_(name);
                    }
                }
            }
        }
        DirectHandle_Object::new_PrimitiveHeapObject(direct_handle_PrimitiveHeapObject(
            InferMethodName(isolate, receiver.op_deref(), function.op_deref()),
            isolate,
        ))
    }

    // static
    pub unsafe fn GetTypeName(info: DirectHandle_CallSiteInfo) -> DirectHandle_Object {
        let isolate = Isolate::Current();
        if !Self::IsMethodCall(info.op_arrow().op_arrow().op_arrow()) {
            return DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ));
        }
        let receiver: DirectHandle_JSReceiver = Object::ToObject_JSAny_DirectHandle(
            isolate,
            direct_handle_JSAny(Self::receiver_or_instance(info.op_arrow().op_arrow().op_arrow()), isolate),
            std::ptr::null::<i8>(),
        )
        .ToHandleChecked();
        if IsJSProxy_Tagged_HeapObject(receiver.op_deref().base) {
            return DirectHandle_Object::new_InternalizedString(FactoryBase_Factory::Proxy_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        if IsJSFunction_Tagged_HeapObject(receiver.op_deref().base) {
            let function = Cast_JSFunction_d281(receiver, SourceLocation::CurrentIfDebug());
            let class_name = JSFunction::GetDebugName(isolate, function, AllowAllocation::new(true));
            if String_::length(class_name.op_arrow().op_arrow().op_arrow()) != 0 {
                return DirectHandle_Object::new_String__DirectHandle_String_(class_name);
            }
        }
        DirectHandle_Object::new_String__DirectHandle_String_(JSReceiver::GetConstructorName(isolate, receiver))
    }

    pub unsafe fn GetWasmFunctionIndex(this: *const Self) -> u32 {
        Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(
            Cast_Smi_Union_JSFunction_Smi_Tagged(Self::function(this), SourceLocation::CurrentIfDebug()).base,
        )) as u32
    }

    pub unsafe fn GetWasmInstance(this: *const Self) -> Tagged_WasmInstanceObject {
        Cast_WasmInstanceObject_JSAny_Tagged(Self::receiver_or_instance(this), SourceLocation::CurrentIfDebug())
    }

    // static
    pub unsafe fn GetWasmModuleName(info: DirectHandle_CallSiteInfo) -> DirectHandle_Object {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().op_arrow().op_arrow()) {
            let mut name = DirectHandle_String_::new();
            let module_object = direct_handle_WasmModuleObject(
                WasmInstanceObject::module_object(
                    Self::GetWasmInstance(info.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ),
                isolate,
            );
            if WasmModuleObject::GetModuleNameOrNull(isolate, module_object).ToHandle_String_(&raw mut name) {
                return DirectHandle_Object::new_String__DirectHandle_String_(name);
            }
        }
        DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    }

    // static
    pub unsafe fn GetSourcePosition(info: DirectHandle_CallSiteInfo) -> i32 {
        let flags = Self::flags(info.op_arrow().op_arrow().op_arrow());
        if flags.is_source_position_computed() {
            return Self::code_offset_or_source_position(info.op_arrow().op_arrow().op_arrow());
        }
        let source_position = Self::ComputeSourcePosition(
            info,
            Self::code_offset_or_source_position(info.op_arrow().op_arrow().op_arrow()),
        );
        Self::set_code_offset_or_source_position(
            info.op_arrow().op_arrow().op_arrow(),
            source_position,
            UPDATE_WRITE_BARRIER,
        );
        Self::set_flags(info.op_arrow().op_arrow().op_arrow(), flags.with_is_source_position_computed(true));
        source_position
    }

    // static
    pub unsafe fn ComputeLocation(info: DirectHandle_CallSiteInfo, location: *mut MessageLocation) -> bool {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().op_arrow().op_arrow()) {
            let pos = Self::GetSourcePosition(info);
            let script = Handle_Script::new_Tagged_Script_Isolate_ptr(
                WasmModuleObject::script(
                    WasmInstanceObject::module_object(
                        Self::GetWasmInstance(info.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    )
                    .op_arrow(),
                ),
                isolate,
            );
            {
                let mut t_1 = rt::room!(MessageLocation);
                MessageLocation::ctor_Handle_Script_i32_i32(&raw mut t_1, script, pos, pos.wrapping_add(1));
                *location = t_1;
            }
            return true;
        }
        if Self::IsBuiltin(info.op_arrow().op_arrow().op_arrow()) {
            return false;
        }
        let shared = Handle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            Self::GetSharedFunctionInfo(info.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        if !SharedFunctionInfo::IsSubjectToDebugging(shared.op_arrow().op_arrow()) {
            return false;
        }
        let script = Handle_Script::new_Tagged_Script_Isolate_ptr(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(shared.op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if IsUndefined_Tagged_HeapObject(Script::source(script.op_arrow().op_arrow()).base) {
            return false;
        }
        if Self::flags(info.op_arrow().op_arrow().op_arrow()).is_source_position_computed()
            || (SharedFunctionInfo::HasBytecodeArray(shared.op_arrow().op_arrow())
                && BytecodeArray::HasSourcePositionTable(
                    SharedFunctionInfo::GetBytecodeArray_Isolate(shared.op_arrow().op_arrow(), isolate).op_arrow(),
                ))
        {
            let pos = Self::GetSourcePosition(info);
            {
                let mut t_2 = rt::room!(MessageLocation);
                MessageLocation::ctor_Handle_Script_i32_i32_Handle_SharedFunctionInfo(
                    &raw mut t_2,
                    script,
                    pos,
                    pos.wrapping_add(1),
                    shared,
                );
                *location = t_2;
            }
        } else {
            let code_offset = Self::code_offset_or_source_position(info.op_arrow().op_arrow().op_arrow());
            {
                let mut t_3 = rt::room!(MessageLocation);
                MessageLocation::ctor_Handle_Script_Handle_SharedFunctionInfo_i32(
                    &raw mut t_3,
                    script,
                    shared,
                    code_offset,
                );
                *location = t_3;
            }
        }
        true
    }

    // static
    pub unsafe fn ComputeSourcePosition(info: DirectHandle_CallSiteInfo, offset: i32) -> i32 {
        let isolate = Isolate::Current();
        if Self::IsWasm(info.op_arrow().op_arrow().op_arrow()) {
            let module = WasmTrustedInstanceData::module(
                WasmInstanceObject::trusted_data(
                    Self::GetWasmInstance(info.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            );
            let func_index = Self::GetWasmFunctionIndex(info.op_arrow().op_arrow().op_arrow());
            return GetSourcePosition(module, func_index, offset as u32);
        }
        if Self::IsBuiltin(info.op_arrow().op_arrow().op_arrow()) {
            return 0;
        }
        let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            Self::GetSharedFunctionInfo(info.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        SharedFunctionInfo::EnsureSourcePositionsAvailable(isolate, shared);
        let code = Self::code_object(info.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate));
        AbstractCode::SourcePosition(
            Cast_AbstractCode_HeapObject_Tagged(code, SourceLocation::CurrentIfDebug()).op_arrow(),
            isolate,
            offset,
        )
    }

    pub unsafe fn GetScript(this: *const Self) -> optional_Tagged_Script {
        if Self::IsWasm(this) {
            return optional_Tagged_Script::new_Tagged_Script_0(WasmModuleObject::script(
                WasmTrustedInstanceData::module_object(
                    WasmInstanceObject::trusted_data(
                        Self::GetWasmInstance(this).op_arrow(),
                        IsolateForSandbox::new_Isolate(Isolate::Current()),
                    )
                    .op_arrow(),
                )
                .op_arrow(),
            ));
        }
        if Self::IsBuiltin(this) {
            return optional_Tagged_Script::new(nullopt);
        }
        let script = Tagged_Object::new_TaggedImpl_1_usize(
            SharedFunctionInfo::script(Self::GetSharedFunctionInfo(this).op_arrow()).base,
        );
        if IsScript(script) {
            return optional_Tagged_Script::new_Tagged_Script_0(Cast_Script_Object_Tagged(
                script,
                SourceLocation::CurrentIfDebug(),
            ));
        }
        optional_Tagged_Script::new(nullopt)
    }

    pub unsafe fn GetSharedFunctionInfo(this: *const Self) -> Tagged_SharedFunctionInfo {
        JSFunction::shared(Cast_JSFunction_f550(Self::function(this), SourceLocation::CurrentIfDebug()).op_arrow())
    }

    // static
    pub unsafe fn GetScript_Isolate_ptr(
        isolate: *mut Isolate,
        info: DirectHandle_CallSiteInfo,
    ) -> MaybeDirectHandle_Script {
        let mut script = Self::GetScript(info.op_arrow().op_arrow().op_arrow());
        if script.to_bool() {
            return MaybeDirectHandle_Script::new_Script_DirectHandle_Script(
                direct_handle_Script_Tagged_Script_Isolate_ptr_140(
                    *optional_Tagged_Script::op_deref(&raw mut script),
                    isolate,
                ),
            );
        }
        MaybeDirectHandle_Script::new_NullMaybeHandleType(kNullMaybeHandle)
    }
}

pub unsafe fn IsNonEmptyString(object: DirectHandle_Object) -> bool {
    IsString(object.op_deref())
        && String_::length(Cast_String__Object_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow())
            > 0
}

pub unsafe fn AppendFileLocation(
    isolate: *mut Isolate,
    frame: DirectHandle_CallSiteInfo,
    builder: *mut IncrementalStringBuilder,
) {
    let script_name_or_source_url = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        CallSiteInfo::GetScriptNameOrSourceURL(frame.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    if !IsString(script_name_or_source_url.op_deref()) && CallSiteInfo::IsEval(frame.op_arrow().op_arrow().op_arrow()) {
        let script: DirectHandle_Script = CallSiteInfo::GetScript_Isolate_ptr(isolate, frame).ToHandleChecked();
        AppendEvalOrigin(isolate, script, builder);
        // Expecting source position to follow.
        IncrementalStringBuilder::AppendCStringLiteral_3(builder, c", ".as_ptr() as *const [i8; 3]);
    }
    if IsNonEmptyString(script_name_or_source_url) {
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            Cast_String__Object_DirectHandle(script_name_or_source_url, SourceLocation::CurrentIfDebug()),
        );
    } else {
        // Source code does not originate from a file and is not native, but we
        // can still get the source position inside the source string, e.g. in
        // an eval string.
        IncrementalStringBuilder::AppendCStringLiteral_12(builder, c"<anonymous>".as_ptr() as *const [i8; 12]);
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

// Returns true iff
// 1. the subject ends with '.' + pattern or ' ' + pattern, or
// 2. subject == pattern.
pub unsafe fn StringEndsWithMethodName(
    isolate: *mut Isolate,
    subject: DirectHandle_String_,
    pattern: DirectHandle_String_,
) -> bool {
    if String_::Equals_Isolate_ptr(isolate, subject, pattern) {
        return true;
    }
    let mut subject_reader = rt::room!(FlatStringReader);
    FlatStringReader::ctor(
        &raw mut subject_reader,
        isolate,
        String_::Flatten_String__DirectHandle(isolate, subject, allocation_type::kYoung),
    );
    let _subject_reader = rt::guard(&raw mut subject_reader);
    let mut pattern_reader = rt::room!(FlatStringReader);
    FlatStringReader::ctor(
        &raw mut pattern_reader,
        isolate,
        String_::Flatten_String__DirectHandle(isolate, pattern, allocation_type::kYoung),
    );
    let _pattern_reader = rt::guard(&raw mut pattern_reader);
    let mut pattern_index = FlatStringReader::length(&raw const pattern_reader).wrapping_sub(1) as i32;
    let mut subject_index = FlatStringReader::length(&raw const subject_reader).wrapping_sub(1) as i32;
    // Iterate over len + 1.
    let mut i: u32 = 0;
    while i <= FlatStringReader::length(&raw const pattern_reader) {
        if subject_index < 0 {
            return false;
        }
        let subject_char = FlatStringReader::Get(&raw const subject_reader, subject_index as u32);
        if i == FlatStringReader::length(&raw const pattern_reader) {
            if subject_char != b'.' as u32 && subject_char != b' ' as u32 {
                return false;
            }
        } else if subject_char != FlatStringReader::Get(&raw const pattern_reader, pattern_index as u32) {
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
    frame: DirectHandle_CallSiteInfo,
    builder: *mut IncrementalStringBuilder,
) {
    let type_name = CallSiteInfo::GetTypeName(frame);
    let method_name = CallSiteInfo::GetMethodName(frame);
    let function_name = DirectHandle_Object::new_PrimitiveHeapObject(CallSiteInfo::GetFunctionName(frame));
    if IsNonEmptyString(function_name) {
        let function_string = Cast_String__Object_DirectHandle(function_name, SourceLocation::CurrentIfDebug());
        if IsNonEmptyString(type_name) {
            let type_string = Cast_String__Object_DirectHandle(type_name, SourceLocation::CurrentIfDebug());
            if String_::IsIdentifier(isolate, function_string)
                && !String_::Equals_Isolate_ptr(isolate, function_string, type_string)
            {
                IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, type_string);
                IncrementalStringBuilder::AppendCharacter(builder, b'.');
            }
        }
        IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, function_string);
        if IsNonEmptyString(method_name) {
            let method_string = Cast_String__Object_DirectHandle(method_name, SourceLocation::CurrentIfDebug());
            if !StringEndsWithMethodName(isolate, function_string, method_string) {
                IncrementalStringBuilder::AppendCStringLiteral_6(builder, c" [as ".as_ptr() as *const [i8; 6]);
                IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, method_string);
                IncrementalStringBuilder::AppendCharacter(builder, b']');
            }
        }
    } else {
        if IsNonEmptyString(type_name) {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                builder,
                Cast_String__Object_DirectHandle(type_name, SourceLocation::CurrentIfDebug()),
            );
            IncrementalStringBuilder::AppendCharacter(builder, b'.');
        }
        if IsNonEmptyString(method_name) {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                builder,
                Cast_String__Object_DirectHandle(method_name, SourceLocation::CurrentIfDebug()),
            );
        } else {
            IncrementalStringBuilder::AppendCStringLiteral_12(builder, c"<anonymous>".as_ptr() as *const [i8; 12]);
        }
    }
}

pub unsafe fn SerializeJSStackFrame(
    isolate: *mut Isolate,
    frame: DirectHandle_CallSiteInfo,
    builder: *mut IncrementalStringBuilder,
) {
    let function_name = DirectHandle_Object::new_PrimitiveHeapObject(CallSiteInfo::GetFunctionName(frame));
    if CallSiteInfo::IsAsync(frame.op_arrow().op_arrow().op_arrow()) {
        IncrementalStringBuilder::AppendCStringLiteral_7(builder, c"async ".as_ptr() as *const [i8; 7]);
        if CallSiteInfo::IsPromiseAll(frame.op_arrow().op_arrow().op_arrow())
            || CallSiteInfo::IsPromiseAny(frame.op_arrow().op_arrow().op_arrow())
            || CallSiteInfo::IsPromiseAllSettled(frame.op_arrow().op_arrow().op_arrow())
        {
            if IsNonEmptyString(function_name) {
                IncrementalStringBuilder::AppendCStringLiteral_9(builder, c"Promise.".as_ptr() as *const [i8; 9]);
                IncrementalStringBuilder::AppendString_DirectHandle_String_(
                    builder,
                    Cast_String__Object_DirectHandle(function_name, SourceLocation::CurrentIfDebug()),
                );
            } else {
                IncrementalStringBuilder::AppendCStringLiteral_12(builder, c"<anonymous>".as_ptr() as *const [i8; 12]);
            }
            IncrementalStringBuilder::AppendCStringLiteral_9(builder, c" (index ".as_ptr() as *const [i8; 9]);
            IncrementalStringBuilder::AppendInt(builder, CallSiteInfo::GetSourcePosition(frame));
            IncrementalStringBuilder::AppendCharacter(builder, b')');
            return;
        }
    }
    if CallSiteInfo::IsMethodCall(frame.op_arrow().op_arrow().op_arrow()) {
        AppendMethodCall(isolate, frame, builder);
    } else if CallSiteInfo::IsConstructor(frame.op_arrow().op_arrow().op_arrow()) {
        IncrementalStringBuilder::AppendCStringLiteral_5(builder, c"new ".as_ptr() as *const [i8; 5]);
        if IsNonEmptyString(function_name) {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                builder,
                Cast_String__Object_DirectHandle(function_name, SourceLocation::CurrentIfDebug()),
            );
        } else {
            IncrementalStringBuilder::AppendCStringLiteral_12(builder, c"<anonymous>".as_ptr() as *const [i8; 12]);
        }
    } else if IsNonEmptyString(function_name) {
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            Cast_String__Object_DirectHandle(function_name, SourceLocation::CurrentIfDebug()),
        );
    } else {
        AppendFileLocation(isolate, frame, builder);
        return;
    }
    IncrementalStringBuilder::AppendCStringLiteral_3(builder, c" (".as_ptr() as *const [i8; 3]);
    AppendFileLocation(isolate, frame, builder);
    IncrementalStringBuilder::AppendCharacter(builder, b')');
}

pub unsafe fn SerializeWasmStackFrame(
    isolate: *mut Isolate,
    frame: DirectHandle_CallSiteInfo,
    builder: *mut IncrementalStringBuilder,
) {
    let module_name = CallSiteInfo::GetWasmModuleName(frame);
    let function_name = DirectHandle_Object::new_PrimitiveHeapObject(CallSiteInfo::GetFunctionName(frame));
    let has_name: bool = !IsNull(module_name.op_deref()) || !IsNull(function_name.op_deref());
    if has_name {
        if IsNull(module_name.op_deref()) {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                builder,
                Cast_String__Object_DirectHandle(function_name, SourceLocation::CurrentIfDebug()),
            );
        } else {
            IncrementalStringBuilder::AppendString_DirectHandle_String_(
                builder,
                Cast_String__Object_DirectHandle(module_name, SourceLocation::CurrentIfDebug()),
            );
            if !IsNull(function_name.op_deref()) {
                IncrementalStringBuilder::AppendCharacter(builder, b'.');
                IncrementalStringBuilder::AppendString_DirectHandle_String_(
                    builder,
                    Cast_String__Object_DirectHandle(function_name, SourceLocation::CurrentIfDebug()),
                );
            }
        }
        IncrementalStringBuilder::AppendCStringLiteral_3(builder, c" (".as_ptr() as *const [i8; 3]);
    }
    let url = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        CallSiteInfo::GetScriptNameOrSourceURL(frame.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    if IsNonEmptyString(url) {
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            Cast_String__Object_DirectHandle(url, SourceLocation::CurrentIfDebug()),
        );
    } else {
        IncrementalStringBuilder::AppendCStringLiteral_12(builder, c"<anonymous>".as_ptr() as *const [i8; 12]);
    }
    IncrementalStringBuilder::AppendCharacter(builder, b':');
    let wasm_func_index = CallSiteInfo::GetWasmFunctionIndex(frame.op_arrow().op_arrow().op_arrow()) as i32;
    IncrementalStringBuilder::AppendCStringLiteral_15(builder, c"wasm-function[".as_ptr() as *const [i8; 15]);
    IncrementalStringBuilder::AppendInt(builder, wasm_func_index);
    IncrementalStringBuilder::AppendCStringLiteral_3(builder, c"]:".as_ptr() as *const [i8; 3]);
    rt::large!(buffer, [i8; 16]);
    SNPrintF(
        span_i8::new_Vector_i8(ArrayVector_i8_16(buffer)),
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
    frame: DirectHandle_CallSiteInfo,
    builder: *mut IncrementalStringBuilder,
) {
    IncrementalStringBuilder::AppendString_DirectHandle_String_(
        builder,
        Cast_String__8577(CallSiteInfo::GetFunctionName(frame), SourceLocation::CurrentIfDebug()),
    );
    IncrementalStringBuilder::AppendCStringLiteral_15(builder, c" (<anonymous>)".as_ptr() as *const [i8; 15]);
}

pub unsafe fn SerializeCallSiteInfo_IncrementalStringBuilder_ptr(
    isolate: *mut Isolate,
    frame: DirectHandle_CallSiteInfo,
    builder: *mut IncrementalStringBuilder,
) {
    if CallSiteInfo::IsWasm(frame.op_arrow().op_arrow().op_arrow()) {
        SerializeWasmStackFrame(isolate, frame, builder);
        return;
    }
    if CallSiteInfo::IsBuiltin(frame.op_arrow().op_arrow().op_arrow()) {
        SerializeBuiltinStackFrame(isolate, frame, builder);
        return;
    }
    SerializeJSStackFrame(isolate, frame, builder);
}

pub unsafe fn SerializeCallSiteInfo(
    isolate: *mut Isolate,
    frame: DirectHandle_CallSiteInfo,
    should_throw: ShouldThrow,
) -> MaybeDirectHandle_String_ {
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    SerializeCallSiteInfo_IncrementalStringBuilder_ptr(isolate, frame, &raw mut builder);
    IncrementalStringBuilder::Finish(&raw mut builder, should_throw)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallSiteInfo {
    pub base: Struct,
    pub code_object_: TrustedPointerMember_Union_Code_BytecodeArray_12_13,
    pub receiver_or_instance_: TaggedMember_JSAny,
    pub function_: TaggedMember_Union_JSFunction_Smi,
    pub code_offset_or_source_position_: TaggedMember_Smi,
    pub flags_: internal_SmiBitFieldMember_Flags_08213,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallSiteInfo_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_99f85,
}

impl CallSiteInfo_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_99f85::new(p1) } }

    #[inline]
    pub unsafe fn is_wasm(self) -> bool { self.base.get_BitField_bool_0_1() }

    #[inline]
    pub unsafe fn is_strict(self) -> bool { self.base.get_BitField_bool_1_1() }

    #[inline]
    pub unsafe fn is_constructor(self) -> bool { self.base.get_BitField_bool_2_1() }

    #[inline]
    pub unsafe fn is_async(self) -> bool { self.base.get_BitField_bool_3_1() }

    #[inline]
    pub unsafe fn is_builtin(self) -> bool { self.base.get_BitField_bool_4_1() }

    #[inline]
    pub unsafe fn is_source_position_computed(self) -> bool { self.base.get_BitField_bool_5_1() }

    #[inline]
    pub unsafe fn with_is_source_position_computed(self, value: bool) -> Self {
        self.base.with_BitField_bool_5_1(value)
    }
}

pub type CallSiteInfo_Flag = u32;
impl CallSiteInfo {
    pub const kNone: CallSiteInfo_Flag = 0;
    pub const kIsWasm: CallSiteInfo_Flag = BitField_bool_0_1::kMask;
    pub const kIsStrict: CallSiteInfo_Flag = BitField_bool_1_1::kMask;
    pub const kIsConstructor: CallSiteInfo_Flag = BitField_bool_2_1::kMask;
    pub const kIsAsync: CallSiteInfo_Flag = BitField_bool_3_1::kMask;
    pub const kIsBuiltin: CallSiteInfo_Flag = BitField_bool_4_1::kMask;
    pub const kIsSourcePositionComputed: CallSiteInfo_Flag = BitField_bool_5_1::kMask;
    pub const kIsDeferredBaselineFrame: CallSiteInfo_Flag = BitField_bool_6_1::kMask;
}

// For delayed CallSiteInfo creation (storing the raw data for several
// CallSiteInfos in a FixedArray).
pub type CallSiteInfo_Fields = u32;
impl CallSiteInfo {
    pub const kCode: CallSiteInfo_Fields = 0;
    pub const kReceiver: CallSiteInfo_Fields = 1;
    pub const kFunction: CallSiteInfo_Fields = 2;
    pub const kOffset: CallSiteInfo_Fields = 3;
    pub const kFlags: CallSiteInfo_Fields = 4;
    pub const kCount: CallSiteInfo_Fields = 5;

    // Deferred flags: defined in the Torque bitfield, but only meaningful in
    // raw capture arrays.  Stripped before creating actual CallSiteInfo objects.
    pub const kDeferredFlagsMask: i32 = Self::kIsDeferredBaselineFrame as i32;
}
