// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/call-site-info-inl.h, src/objects/call-site-info.cc, src/objects/call-site-info.h

use crate::include::v8_message::Message;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_5, BitField};
use crate::src::base::logging::{check, cmp_lt_impl_lhs, unreachable, v8_fatal};
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::base::vector::array_vector;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{ACQUIRE_LOAD, AllocationType, ShouldThrow, WhereToStart};
use crate::src::debug::debug_wasm_objects::get_wasm_function_debug_name;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::casting::{CastTraitsImpl, cast, checked_cast};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    Dictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::is_class_initializer_function;
use crate::src::objects::hash_table::{BaseShape, HashTable, HashTableBase};
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, is_accessor_pair, is_bytecode_wrapper, is_code_wrapper, is_js_function_heap_object,
    is_js_global_object_heap_object, is_js_global_proxy, is_js_object_heap_object, is_js_proxy_heap_object, is_script,
    is_script_heap_object, is_string, is_symbol, is_symbol_heap_object, is_wasm_object_heap_object,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    CastTraitsBytecodeArray, CastTraitsCode, Object, WriteBarrierMode, is_access_check_needed_heap_object,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_null_object, is_null_or_undefined, is_undefined, is_undefined_object};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::property_details::PropertyLocation;
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::script::{OffsetFlag, Script, ScriptPositionInfo, ScriptType};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatStringReader, String};
use crate::src::objects::struct_::{AccessorPair, Struct};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::union::{JSAny, JSPrototype, Union, Union3};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::TrustedPointerMember;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::wasm::wasm_module::{get_source_position, get_wasm_function_offset};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject, WasmTrustedInstanceData};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallSiteInfo {
    pub base: Struct,
    pub code_object: TrustedPointerMember<Union<Code, BytecodeArray>>,
    pub receiver_or_instance: TaggedMember<JSAny>,
    pub function: TaggedMember<Union<JSFunction, Smi>>,
    pub code_offset_or_source_position: TaggedMember<Smi>,
    pub flags: SmiBitFieldMember<CallSiteInfoFlags>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallSiteInfoFlags {
    pub base: BitFieldGroup<CallSiteInfoFlags, u32>,
}

impl CallSiteInfoFlags {
    #[inline]
    pub unsafe fn is_wasm(self) -> bool {
        self.base.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn is_strict(self) -> bool {
        self.base.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn is_constructor(self) -> bool {
        self.base.get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn is_async(self) -> bool {
        self.base.get::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn is_builtin(self) -> bool {
        self.base.get::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn is_source_position_computed(self) -> bool {
        self.base.get::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_source_position_computed(self, value: bool) -> Self {
        self.base.with::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_5 }, 0, 0, 0>(value)
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallSiteInfoFlag {
    None = 0,
    IsWasm,
    IsStrict,
    IsConstructor = 4,
    IsAsync = 8,
    IsBuiltin = 16,
    IsSourcePositionComputed = 32,
    IsDeferredBaselineFrame = 64,
}

/// For delayed CallSiteInfo creation (storing the raw data for several
/// CallSiteInfos in a FixedArray).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallSiteInfoFields {
    Code = 0,
    Receiver,
    Function,
    Offset,
    Flags,
    Count,
}

impl CallSiteInfoFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl CallSiteInfo {
    /// Deferred flags: defined in the Torque bitfield, but only meaningful in
    /// raw capture arrays.  Stripped before creating actual CallSiteInfo objects.
    pub const DEFERRED_FLAGS_MASK: i32 = CallSiteInfoFlag::IsDeferredBaselineFrame as i32;
}

rt::forward!(CallSiteInfoFlags as New<u32>: new(p1: u32) -> Self = Self::new);

impl CallSiteInfo {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn is_wasm(this: *const Self) -> bool { Self::flags(this).is_wasm() }

    #[inline]
    pub unsafe fn is_builtin(this: *const Self) -> bool { Self::flags(this).is_builtin() }

    #[inline]
    pub unsafe fn is_strict(this: *const Self) -> bool { Self::flags(this).is_strict() }

    #[inline]
    pub unsafe fn is_constructor(this: *const Self) -> bool { Self::flags(this).is_constructor() }

    #[inline]
    pub unsafe fn is_async(this: *const Self) -> bool { Self::flags(this).is_async() }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        receiver_or_instance: TaggedUnion<JSAny, TaggedObject>,
        function: TaggedUnion<Union<JSFunction, Smi>, TaggedObject>,
        code_object: TaggedUnion<Union3<Code, BytecodeArray, Undefined>>,
        code_offset_or_source_position: i32,
        flags: i32,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).call_site_info_map());
        TrustedPointerMember::<Union<Code, BytecodeArray>>::construct_with_maybe_value(
            &raw mut (*this).code_object,
            witness,
            code_object,
        );
        <TaggedMember<JSAny>>::construct_with_witness::<TaggedUnion<JSAny, TaggedObject>>(
            &raw mut (*this).receiver_or_instance,
            witness,
            receiver_or_instance,
        );
        <TaggedMember<Union<JSFunction, Smi>>>::construct_with_witness::<
            TaggedUnion<Union<JSFunction, Smi>, TaggedObject>,
        >(&raw mut (*this).function, witness, function);
        <TaggedMember<Smi>>::construct_from_smi(
            &raw mut (*this).code_offset_or_source_position,
            Smi::from_int(code_offset_or_source_position),
        );
        SmiBitFieldMember::<CallSiteInfoFlags>::construct(&raw mut (*this).flags, CallSiteInfoFlags::new(flags as u32));
    }

    #[inline]
    pub unsafe fn code_object(this: *const Self, isolate: IsolateForSandbox) -> TaggedHeapObject {
        // The field can contain either a Code or a BytecodeArray, so we need to use
        // the kUnknownTrustedPointerTag. Since we can then no longer rely on the
        // type-checking mechanism of trusted pointers we need to perform manual type
        // checks afterwards.
        let object = TrustedPointerMember::<Union<Code, BytecodeArray>>::acquire_load_maybe_empty(
            &raw const (*this).code_object,
            isolate,
        );
        checked_cast::<
            TaggedObject,
            TaggedUnion<Union<Code, BytecodeArray>>,
            Union<Code, BytecodeArray>,
            Object,
            CastTraitsImpl<Code>,
            CastTraitsCode,
            (),
            CastTraitsImpl<BytecodeArray>,
            CastTraitsBytecodeArray,
            (),
            false,
        >(object)
        .base
    }

    #[inline]
    pub unsafe fn receiver_or_instance(this: *const Self) -> TaggedUnion<JSAny, TaggedObject> {
        (*this).receiver_or_instance.load_3()
    }

    #[inline]
    pub unsafe fn function(this: *const Self) -> TaggedUnion<Union<JSFunction, Smi>, TaggedObject> {
        (*this).function.load_3()
    }

    #[inline]
    pub unsafe fn code_offset_or_source_position(this: *const Self) -> i32 {
        (*this).code_offset_or_source_position.load_smi().value()
    }

    #[inline]
    pub unsafe fn set_code_offset_or_source_position(this: *mut Self, value: i32, mode: WriteBarrierMode) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).code_offset_or_source_position,
            &raw mut (*this).base.base,
            Smi::from_int(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> CallSiteInfoFlags { (*this).flags.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: CallSiteInfoFlags) {
        SmiBitFieldMember::<CallSiteInfoFlags>::store(&raw mut (*this).flags, value);
    }

    pub unsafe fn construct_from_raw_data(
        isolate: *mut Isolate,
        frames: DirectHandle<FixedArray>,
        index: i32,
    ) -> DirectHandle<Self> {
        let base_index = index.wrapping_mul(CallSiteInfoFields::Count as i32);
        let receiver = DirectHandle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                frames.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                base_index.wrapping_add(CallSiteInfoFields::Receiver as i32) as u32,
            ),
            isolate,
        );
        let function = DirectHandle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                frames.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                base_index.wrapping_add(CallSiteInfoFields::Function as i32) as u32,
            ),
            isolate,
        );
        let code_obj = DirectHandle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                frames.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                (base_index + CallSiteInfoFields::Code as i32) as u32,
            ),
            isolate,
        );
        let resolved_code: DirectHandle<Union3<Code, BytecodeArray, Undefined>> =
            if is_code_wrapper(code_obj.deref_object()) {
                DirectHandle::<Union3<Code, BytecodeArray, Undefined>>::from_handle_code(handle::<Tagged<Code>, Code>(
                    CodeWrapper::code(
                        cast::<DirectHandle<Object>, DirectHandle<CodeWrapper>, CodeWrapper, Object>(code_obj)
                            .arrow()
                            .arrow()
                            .arrow(),
                        IsolateForSandbox::new::<Isolate>(isolate),
                    ),
                    isolate,
                ))
            } else if is_bytecode_wrapper(code_obj.deref_object()) {
                DirectHandle::<Union3<Code, BytecodeArray, Undefined>>::from_handle_bytecode_array(handle::<
                    Tagged<BytecodeArray>,
                    BytecodeArray,
                >(
                    BytecodeWrapper::bytecode(
                        cast::<DirectHandle<Object>, DirectHandle<BytecodeWrapper>, BytecodeWrapper, Object>(code_obj)
                            .arrow()
                            .arrow()
                            .arrow(),
                        IsolateForSandbox::new::<Isolate>(isolate),
                    ),
                    isolate,
                ))
            } else if is_undefined_object(code_obj.deref_object()) {
                DirectHandle::<Union3<Code, BytecodeArray, Undefined>>::from_handle_undefined(
                    FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                )
            } else {
                unreachable!()
            };
        let offset = Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            frames.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            base_index.wrapping_add(CallSiteInfoFields::Offset as i32) as u32,
        ));
        let flags = Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            frames.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            base_index.wrapping_add(CallSiteInfoFields::Flags as i32) as u32,
        ));
        DirectHandle::from_handle(Factory::new_call_site_info(
            Isolate::factory(isolate),
            cast::<DirectHandle<Object>, DirectHandle<JSAny>, JSAny, Object>(receiver),
            cast::<DirectHandle<Object>, DirectHandle<Union<Smi, JSFunction>>, Union<Smi, JSFunction>, Object>(
                function,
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
    pub unsafe fn expand_deferred_frames(isolate: *mut Isolate, raw_data: Handle<FixedArray>) -> Handle<FixedArray> {
        let entry_count = (*SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(
            raw_data.arrow().arrow() as *const FixedArrayBase
        )) / CallSiteInfoFields::Count as u32) as i32;
        // Resolve deferred baseline frames in-place (PC offset → bytecode offset).
        for i in 0..entry_count {
            let base = i.wrapping_mul(CallSiteInfoFields::Count as i32);
            let flags = Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                raw_data.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                base.wrapping_add(CallSiteInfoFields::Flags as i32) as u32,
            ));
            if (flags & CallSiteInfoFlag::IsDeferredBaselineFrame as i32) as u32 != 0 {
                // Resolve the bytecode offset from the raw PC offset.
                let code_obj = <TaggedArrayBase<FixedArray, Object>>::get(
                    raw_data.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    (base + CallSiteInfoFields::Code as i32) as u32,
                );
                check!(is_code_wrapper(code_obj), c"IsCodeWrapper(code_obj)");
                let code = CodeWrapper::code(
                    cast::<TaggedObject, Tagged<CodeWrapper>, CodeWrapper, Object>(code_obj).arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                );
                let pc_offset = Smi::to_uint(<TaggedArrayBase<FixedArray, Object>>::get(
                    raw_data.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    base.wrapping_add(CallSiteInfoFields::Offset as i32) as u32,
                ));
                // pc_offset is not trusted, make sure it matches the code.
                let _cmp = cmp_lt_impl_lhs::<u32>(pc_offset, Code::instruction_size(code.arrow()));
                rt::check!(_cmp, v8_fatal, c"pc_offset < code->instruction_size()");
                let bytecode_array = Code::get_baseline_bytecode_array(code.arrow());
                let bytecode_offset = Code::get_bytecode_offset_for_baseline_pc(
                    code.arrow(),
                    Code::instruction_start(code.arrow()).wrapping_add(pc_offset as usize),
                    bytecode_array,
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    raw_data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    (base + CallSiteInfoFields::Code as i32) as u32,
                    TaggedObject::from_tagged_impl(BytecodeArray::wrapper(bytecode_array.arrow()).base.base),
                    DEFAULT_MODE,
                );
                <TaggedArrayBase<FixedArray, Object>>::set(
                    raw_data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    base.wrapping_add(CallSiteInfoFields::Offset as i32) as u32,
                    Smi::from_int(bytecode_offset),
                );
                // Strip deferred flags.
                let clean_flags = flags & !Self::DEFERRED_FLAGS_MASK;
                <TaggedArrayBase<FixedArray, Object>>::set(
                    raw_data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    base.wrapping_add(CallSiteInfoFields::Flags as i32) as u32,
                    Smi::from_int(clean_flags),
                );
            }
        }
        raw_data
    }

    pub unsafe fn is_promise_all(this: *const Self) -> bool {
        if !Self::is_async(this) {
            return false;
        }
        let fun = cast::<
            TaggedUnion<Union<JSFunction, Smi>, TaggedObject>,
            Tagged<JSFunction>,
            JSFunction,
            Union<JSFunction, Smi>,
        >(Self::function(this));
        fun.base
            .base
            .eq(Context::promise_all(JSFunction::native_context(fun.arrow()).arrow() as *const Context).base.base)
    }

    pub unsafe fn is_promise_all_settled(this: *const Self) -> bool {
        if !Self::is_async(this) {
            return false;
        }
        let fun = cast::<
            TaggedUnion<Union<JSFunction, Smi>, TaggedObject>,
            Tagged<JSFunction>,
            JSFunction,
            Union<JSFunction, Smi>,
        >(Self::function(this));
        fun.base.base.eq(
            Context::promise_all_settled(JSFunction::native_context(fun.arrow()).arrow() as *const Context).base.base,
        )
    }

    pub unsafe fn is_promise_any(this: *const Self) -> bool {
        if !Self::is_async(this) {
            return false;
        }
        let fun = cast::<
            TaggedUnion<Union<JSFunction, Smi>, TaggedObject>,
            Tagged<JSFunction>,
            JSFunction,
            Union<JSFunction, Smi>,
        >(Self::function(this));
        fun.base
            .base
            .eq(Context::promise_any(JSFunction::native_context(fun.arrow()).arrow() as *const Context).base.base)
    }

    pub unsafe fn is_native(this: *const Self) -> bool {
        if Self::is_builtin(this) {
            return true;
        }
        let mut script = Self::get_script(this);
        if script.to_bool() {
            return matches!(
                Script::type_((*optional::<Tagged<Script>>::value_mut(&raw mut script)).arrow()),
                ScriptType::Native
            );
        }
        false
    }

    pub unsafe fn is_eval(this: *const Self) -> bool {
        let mut script = Self::get_script(this);
        if script.to_bool() {
            return Script::has_eval_origin((*optional::<Tagged<Script>>::value_mut(&raw mut script)).arrow());
        }
        false
    }

    pub unsafe fn is_user_java_script(this: *const Self) -> bool {
        if Self::is_wasm(this) {
            return false;
        }
        if Self::is_builtin(this) {
            return false;
        }
        SharedFunctionInfo::is_user_java_script(Self::get_shared_function_info(this).arrow())
    }

    pub unsafe fn is_method_call(this: *const Self) -> bool {
        if Self::is_wasm(this) {
            return false;
        }
        if Self::is_builtin(this) {
            return false;
        }
        !Self::is_toplevel(this) && !Self::is_constructor(this)
    }

    pub unsafe fn is_toplevel(this: *const Self) -> bool {
        is_js_global_proxy(Self::receiver_or_instance(this).base)
            || is_null_or_undefined(Self::receiver_or_instance(this).base)
    }

    pub unsafe fn get_line_number(info: DirectHandle<Self>) -> i32 {
        let isolate = Isolate::Current();
        if Self::is_wasm(info.arrow().arrow().arrow()) {
            return 1;
        }
        let mut script = DirectHandle::<Script>::new();
        if Self::get_script_with_isolate(isolate, info).to_handle(&raw mut script) {
            let position = Self::get_source_position(info);
            let mut line_number = Script::get_line_number_script(script, position).wrapping_add(1);
            if Script::has_source_url_comment(script.arrow().arrow().arrow()) {
                line_number = line_number.wrapping_sub(Script::line_offset(script.arrow().arrow().arrow()));
            }
            return line_number;
        }
        Message::NO_LINE_NUMBER_INFO
    }

    pub unsafe fn get_column_number(callsite_info: DirectHandle<Self>) -> i32 {
        let isolate = Isolate::Current();
        let position = Self::get_source_position(callsite_info);
        if Self::is_wasm(callsite_info.arrow().arrow().arrow()) {
            return position.wrapping_add(1);
        }
        let mut script = DirectHandle::<Script>::new();
        if Self::get_script_with_isolate(isolate, callsite_info).to_handle(&raw mut script) {
            let mut position_info = ScriptPositionInfo::new();
            Script::get_position_info_script(script, position, &raw mut position_info, OffsetFlag::WithOffset);
            let mut column_number = position_info.column.wrapping_add(1);
            if Script::has_source_url_comment(script.arrow().arrow().arrow())
                && position_info.line == Script::line_offset(script.arrow().arrow().arrow())
            {
                column_number = column_number.wrapping_sub(Script::column_offset(script.arrow().arrow().arrow()));
            }
            return column_number;
        }
        Message::NO_COLUMN_INFO
    }

    pub unsafe fn get_enclosing_line_number(info: DirectHandle<Self>) -> i32 {
        let isolate = Isolate::Current();
        if Self::is_wasm(info.arrow().arrow().arrow()) {
            return 1;
        }
        let mut script = DirectHandle::<Script>::new();
        if !Self::get_script_with_isolate(isolate, info).to_handle(&raw mut script) {
            return Message::NO_LINE_NUMBER_INFO;
        }
        let position = SharedFunctionInfo::function_token_position(
            Self::get_shared_function_info(info.arrow().arrow().arrow()).arrow(),
        );
        Script::get_line_number_script(script, position).wrapping_add(1)
    }

    pub unsafe fn get_enclosing_column_number(info: DirectHandle<Self>) -> i32 {
        let isolate = Isolate::Current();
        if Self::is_wasm(info.arrow().arrow().arrow()) {
            // TODO(clemensb): This can load the wrong module via in-sandbox corruption.
            let module = WasmTrustedInstanceData::module(
                WasmInstanceObject::trusted_data(
                    Self::get_wasm_instance(info.arrow().arrow().arrow()).arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                )
                .arrow(),
            );
            let func_index = Self::get_wasm_function_index(info.arrow().arrow().arrow());
            return get_wasm_function_offset(module, func_index);
        }
        let mut script = DirectHandle::<Script>::new();
        if !Self::get_script_with_isolate(isolate, info).to_handle(&raw mut script) {
            return Message::NO_COLUMN_INFO;
        }
        let position = SharedFunctionInfo::function_token_position(
            Self::get_shared_function_info(info.arrow().arrow().arrow()).arrow(),
        );
        Script::get_column_number_script(script, position).wrapping_add(1)
    }

    pub unsafe fn get_script_id(this: *const Self) -> i32 {
        let mut script = Self::get_script(this);
        if script.to_bool() {
            return Script::id((*optional::<Tagged<Script>>::value_mut(&raw mut script)).arrow());
        }
        Message::NO_SCRIPT_ID_INFO
    }

    pub unsafe fn get_script_name(this: *const Self) -> TaggedObject {
        let mut script = Self::get_script(this);
        if script.to_bool() {
            return Script::name((*optional::<Tagged<Script>>::value_mut(&raw mut script)).arrow());
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(Isolate::Current()).null_value().base.base.base)
    }

    pub unsafe fn get_script_name_or_source_url(this: *const Self) -> TaggedObject {
        let mut script = Self::get_script(this);
        if script.to_bool() {
            return Script::get_name_or_source_url((*optional::<Tagged<Script>>::value_mut(&raw mut script)).arrow());
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(Isolate::Current()).null_value().base.base.base)
    }

    pub unsafe fn get_script_source(this: *const Self) -> TaggedObject {
        let mut script = Self::get_script(this);
        if script.to_bool() {
            if Script::has_valid_source((*optional::<Tagged<Script>>::value_mut(&raw mut script)).arrow()) {
                return TaggedObject::from_tagged_impl(
                    Script::source((*optional::<Tagged<Script>>::value_mut(&raw mut script)).arrow()).base.base,
                );
            }
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(Isolate::Current()).null_value().base.base.base)
    }

    pub unsafe fn get_script_source_mapping_url(this: *const Self) -> TaggedObject {
        let mut script = Self::get_script(this);
        if script.to_bool() {
            return Script::source_mapping_url((*optional::<Tagged<Script>>::value_mut(&raw mut script)).arrow());
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(Isolate::Current()).null_value().base.base.base)
    }

    pub unsafe fn get_script_hash(info: DirectHandle<Self>) -> DirectHandle<String> {
        let mut script = DirectHandle::<Script>::new();
        let isolate = Isolate::Current();
        if !Self::get_script_with_isolate(isolate, info).to_handle(&raw mut script) {
            return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        if Script::has_valid_source(script.arrow().arrow().arrow()) {
            return Script::get_script_hash(isolate, script, /* forceForInspector: */ false);
        }
        DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    }
}

pub unsafe fn append_eval_origin(
    isolate: *mut Isolate,
    script: DirectHandle<Script>,
    builder: *mut IncrementalStringBuilder,
) {
    let source_url = DirectHandle::<Object>::with_object_object(
        Script::get_name_or_source_url(script.arrow().arrow().arrow()),
        isolate,
    );
    if is_string(source_url.deref_object()) {
        IncrementalStringBuilder::append_string_string(
            builder,
            cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(source_url),
        );
        return;
    }
    let mut current_script = script;
    let mut nesting: i32 = 0;
    while !IncrementalStringBuilder::has_overflowed(builder) {
        IncrementalStringBuilder::append_c_string_literal::<9, 9>(builder, rt::literal(b"eval at \0"));
        if !Script::has_eval_from_shared(current_script.arrow().arrow().arrow()) {
            IncrementalStringBuilder::append_c_string_literal::<12, 12>(builder, rt::literal(b"<anonymous>\0"));
            break;
        }
        let eval_shared = DirectHandle::<SharedFunctionInfo>::with_object(
            Script::eval_from_shared(current_script.arrow().arrow().arrow()),
            isolate,
        );
        let eval_name = DirectHandle::<String>::from_handle(SharedFunctionInfo::debug_name(
            isolate,
            eval_shared,
            AllowAllocation::new(true),
        ));
        if String::length(eval_name.arrow().arrow().arrow()) != 0 {
            IncrementalStringBuilder::append_string_string(builder, eval_name);
        } else {
            IncrementalStringBuilder::append_c_string_literal::<12, 12>(builder, rt::literal(b"<anonymous>\0"));
        }
        if !is_script_heap_object(SharedFunctionInfo::script(eval_shared.arrow().arrow().arrow())) {
            break;
        }
        let eval_script = DirectHandle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                eval_shared.arrow().arrow().arrow(),
            )),
            isolate,
        );
        IncrementalStringBuilder::append_c_string_literal::<3, 3>(builder, rt::literal(b" (\0"));
        nesting = nesting.wrapping_add(1);
        if Script::has_eval_origin(eval_script.arrow().arrow().arrow()) {
            // Eval script originated from another eval.
            let eval_source_url = DirectHandle::<Object>::with_object_object(
                Script::get_name_or_source_url(eval_script.arrow().arrow().arrow()),
                isolate,
            );
            if is_string(eval_source_url.deref_object()) {
                IncrementalStringBuilder::append_string_string(
                    builder,
                    cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(eval_source_url),
                );
                break;
            }
            current_script = eval_script;
            continue;
        }
        // eval script originated from "real" source.
        let eval_script_name =
            DirectHandle::<Object>::with_object_object(Script::name(eval_script.arrow().arrow().arrow()), isolate);
        if is_string(eval_script_name.deref_object()) {
            IncrementalStringBuilder::append_string_string(
                builder,
                cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(eval_script_name),
            );
            let mut info = ScriptPositionInfo::new();
            if Script::get_position_info_script(
                eval_script,
                Script::get_eval_position(isolate, current_script),
                &raw mut info,
                OffsetFlag::NoOffset,
            ) {
                IncrementalStringBuilder::append_character(builder, b':');
                IncrementalStringBuilder::append_int(builder, info.line.wrapping_add(1));
                IncrementalStringBuilder::append_character(builder, b':');
                IncrementalStringBuilder::append_int(builder, info.column.wrapping_add(1));
            }
        } else {
            IncrementalStringBuilder::append_c_string_literal::<15, 15>(builder, rt::literal(b"unknown source\0"));
        }
        break;
    }
    let mut i: i32 = 0;
    while i < nesting && !IncrementalStringBuilder::has_overflowed(builder) {
        IncrementalStringBuilder::append_character(builder, b')');
        i += 1;
    }
}

impl CallSiteInfo {
    pub unsafe fn get_eval_origin(info: DirectHandle<Self>) -> MaybeDirectHandle<PrimitiveHeapObject> {
        let isolate = Isolate::Current();
        let mut script = DirectHandle::<Script>::new();
        if !Self::get_script_with_isolate(isolate, info).to_handle(&raw mut script)
            || !Script::has_eval_origin(script.arrow().arrow().arrow())
        {
            return MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let source_url = DirectHandle::<Object>::with_object_object(
            Script::get_name_or_source_url(script.arrow().arrow().arrow()),
            isolate,
        );
        if is_string(source_url.deref_object()) {
            return MaybeDirectHandle::from_direct_handle_string(cast::<
                DirectHandle<Object>,
                DirectHandle<String>,
                String,
                Object,
            >(source_url));
        }
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        append_eval_origin(isolate, script, builder);
        MaybeDirectHandle::from_maybe_direct_handle::<String>(IncrementalStringBuilder::finish(
            builder,
            ShouldThrow::ThrowOnError,
        ))
    }

    pub unsafe fn get_function_name(info: DirectHandle<Self>) -> DirectHandle<PrimitiveHeapObject> {
        let isolate = Isolate::Current();
        if Self::is_wasm(info.arrow().arrow().arrow()) {
            let module_object = DirectHandle::<WasmModuleObject>::with_object(
                WasmInstanceObject::module_object(Self::get_wasm_instance(info.arrow().arrow().arrow()).arrow()),
                isolate,
            );
            let func_index = Self::get_wasm_function_index(info.arrow().arrow().arrow());
            let mut name = DirectHandle::<String>::new();
            if WasmModuleObject::get_function_name_or_null(isolate, module_object, func_index).to_handle(&raw mut name)
            {
                return DirectHandle::from_direct_handle(name);
            }
            return DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ));
        }
        if Self::is_builtin(info.arrow().arrow().arrow()) {
            let builtin = Builtins::FromInt(
                cast::<TaggedUnion<Union<JSFunction, Smi>, TaggedObject>, TaggedSmi, Smi, Union<JSFunction, Smi>>(
                    Self::function(info.arrow().arrow().arrow()),
                )
                .value(),
            );
            return DirectHandle::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Builtins::NameForStackTrace(isolate, builtin),
                AllocationType::Young,
            ));
        }
        let function = DirectHandle::<JSFunction>::with_object(
            cast::<
                TaggedUnion<Union<JSFunction, Smi>, TaggedObject>,
                Tagged<JSFunction>,
                JSFunction,
                Union<JSFunction, Smi>,
            >(Self::function(info.arrow().arrow().arrow())),
            isolate,
        );
        if SharedFunctionInfo::has_builtin_id(JSFunction::shared(function.arrow().arrow().arrow()).arrow()) {
            let builtin = SharedFunctionInfo::builtin_id(JSFunction::shared(function.arrow().arrow().arrow()).arrow());
            let maybe_known_name = Builtins::NameForStackTrace(isolate, builtin);
            if !maybe_known_name.is_null() {
                // This is for cases where using the builtin's name allows us to print
                // e.g. "String.indexOf", instead of just "indexOf" which is what we
                // would infer below.
                return DirectHandle::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    maybe_known_name,
                    AllocationType::Young,
                ));
            }
        }
        let mut name = JSFunction::get_debug_name(isolate, function, AllowAllocation::new(true));
        if String::length(name.arrow().arrow().arrow()) != 0 {
            return DirectHandle::from_direct_handle(name);
        }
        if Self::is_eval(info.arrow().arrow().arrow()) {
            return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::eval_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    }

    pub unsafe fn get_function_debug_name(info: DirectHandle<Self>) -> DirectHandle<String> {
        let isolate = Isolate::Current();
        if Self::is_wasm(info.arrow().arrow().arrow()) {
            return get_wasm_function_debug_name(
                isolate,
                direct_handle_tagged::<Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData>(
                    WasmInstanceObject::trusted_data(
                        Self::get_wasm_instance(info.arrow().arrow().arrow()).arrow(),
                        IsolateForSandbox::new::<Isolate>(isolate),
                    ),
                    isolate,
                ),
                Self::get_wasm_function_index(info.arrow().arrow().arrow()),
            );
        }
        if Self::is_builtin(info.arrow().arrow().arrow()) {
            return cast::<DirectHandle<PrimitiveHeapObject>, DirectHandle<String>, String, PrimitiveHeapObject>(
                Self::get_function_name(info),
            );
        }
        let function = DirectHandle::<JSFunction>::with_object(
            cast::<
                TaggedUnion<Union<JSFunction, Smi>, TaggedObject>,
                Tagged<JSFunction>,
                JSFunction,
                Union<JSFunction, Smi>,
            >(Self::function(info.arrow().arrow().arrow())),
            isolate,
        );
        let mut name = JSFunction::get_debug_name(isolate, function, AllowAllocation::new(true));
        if String::length(name.arrow().arrow().arrow()) == 0 && Self::is_eval(info.arrow().arrow().arrow()) {
            name = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::eval_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ));
        }
        name
    }
}

pub unsafe fn infer_method_name_from_fast_object(
    isolate: *mut Isolate,
    receiver: Tagged<JSObject>,
    fun: Tagged<JSFunction>,
    mut name: Tagged<PrimitiveHeapObject>,
) -> Tagged<PrimitiveHeapObject> {
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let map = HeapObject::map(receiver.arrow() as *const HeapObject);
    let descriptors = Map::instance_descriptors(map.arrow());
    let mut range = Map::iterate_own_descriptors(map.arrow());
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        'next: {
            let i = InternalIndex::deref(&raw mut begin);
            let key =
                <Tagged<PrimitiveHeapObject>>::from_tagged::<Name>(DescriptorArray::get_key(descriptors.arrow(), i));
            if is_symbol_heap_object(key.base) {
                break 'next;
            }
            let details = DescriptorArray::get_details(descriptors.arrow(), i);
            if details.is_dont_enum() {
                break 'next;
            }
            let value: TaggedObject = if matches!(details.location(), PropertyLocation::Field) {
                let field_index = FieldIndex::for_details(map, details);
                if field_index.is_double() {
                    break 'next;
                }
                JSObject::raw_fast_property_at(receiver.arrow(), field_index).base
            } else {
                DescriptorArray::get_strong_value(descriptors.arrow(), i)
            };
            if value.base.ne(fun.base.base) {
                if !is_accessor_pair(value) {
                    break 'next;
                }
                let pair = cast::<TaggedObject, Tagged<AccessorPair>, AccessorPair, Object>(value);
                if AccessorPair::getter(pair.arrow()).base.ne(fun.base.base)
                    && AccessorPair::setter(pair.arrow()).base.ne(fun.base.base)
                {
                    break 'next;
                }
            }
            if name.base.base.ne(key.base.base) {
                name = if is_undefined(name.base) {
                    key
                } else {
                    <Tagged<PrimitiveHeapObject>>::from_tagged_null(roots.null_value())
                };
            }
        }
        InternalIndex::inc(&raw mut begin);
    }
    name
}

pub unsafe fn infer_method_name_from_dictionary_global_dictionary(
    isolate: *mut Isolate,
    dictionary: Tagged<GlobalDictionary>,
    fun: Tagged<JSFunction>,
    mut name: Tagged<PrimitiveHeapObject>,
) -> Tagged<PrimitiveHeapObject> {
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let mut range = HashTableBase::iterate_entries(dictionary.arrow() as *const HashTableBase);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        'next: {
            let i = InternalIndex::deref(&raw mut begin);
            let mut key = TaggedObject::new();
            if !HashTable::<GlobalDictionary, GlobalDictionaryShape>::to_key_read_only_roots::<GlobalDictionaryShape>(
                dictionary.arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
                roots,
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            if is_symbol(key) {
                break 'next;
            }
            let details = Dictionary::<GlobalDictionary, GlobalDictionaryShape>::details_at(
                dictionary.arrow() as *mut Dictionary<GlobalDictionary, GlobalDictionaryShape>,
                i,
            );
            if details.is_dont_enum() {
                break 'next;
            }
            let value = GlobalDictionary::value_at(dictionary.arrow(), i);
            if value.base.ne(fun.base.base) {
                if !is_accessor_pair(value) {
                    break 'next;
                }
                let pair = cast::<TaggedObject, Tagged<AccessorPair>, AccessorPair, Object>(value);
                if AccessorPair::getter(pair.arrow()).base.ne(fun.base.base)
                    && AccessorPair::setter(pair.arrow()).base.ne(fun.base.base)
                {
                    break 'next;
                }
            }
            if name.base.base.ne(key.base) {
                name = if is_undefined(name.base) {
                    cast::<TaggedObject, Tagged<PrimitiveHeapObject>, PrimitiveHeapObject, Object>(key)
                } else {
                    <Tagged<PrimitiveHeapObject>>::from_tagged_null(roots.null_value())
                };
            }
        }
        InternalIndex::inc(&raw mut begin);
    }
    name
}

pub unsafe fn infer_method_name_from_dictionary_name_dictionary(
    isolate: *mut Isolate,
    dictionary: Tagged<NameDictionary>,
    fun: Tagged<JSFunction>,
    mut name: Tagged<PrimitiveHeapObject>,
) -> Tagged<PrimitiveHeapObject> {
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let mut range = HashTableBase::iterate_entries(dictionary.arrow() as *const HashTableBase);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        'next: {
            let i = InternalIndex::deref(&raw mut begin);
            let mut key = TaggedObject::new();
            if !HashTable::<NameDictionary, NameDictionaryShape>::to_key_read_only_roots::<BaseShape<DirectHandle<Name>>>(
                dictionary.arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                roots,
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            if is_symbol(key) {
                break 'next;
            }
            let details = Dictionary::<NameDictionary, NameDictionaryShape>::details_at_name_dictionary(
                dictionary.arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                i,
            );
            if details.is_dont_enum() {
                break 'next;
            }
            let value = Dictionary::<NameDictionary, NameDictionaryShape>::value_at::<
                { NameDictionary::ENTRY_VALUE_INDEX },
            >(dictionary.arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, i);
            if value.base.ne(fun.base.base) {
                if !is_accessor_pair(value) {
                    break 'next;
                }
                let pair = cast::<TaggedObject, Tagged<AccessorPair>, AccessorPair, Object>(value);
                if AccessorPair::getter(pair.arrow()).base.ne(fun.base.base)
                    && AccessorPair::setter(pair.arrow()).base.ne(fun.base.base)
                {
                    break 'next;
                }
            }
            if name.base.base.ne(key.base) {
                name = if is_undefined(name.base) {
                    cast::<TaggedObject, Tagged<PrimitiveHeapObject>, PrimitiveHeapObject, Object>(key)
                } else {
                    <Tagged<PrimitiveHeapObject>>::from_tagged_null(roots.null_value())
                };
            }
        }
        InternalIndex::inc(&raw mut begin);
    }
    name
}

pub unsafe fn infer_method_name(
    isolate: *mut Isolate,
    receiver: Tagged<JSReceiver>,
    fun: Tagged<JSFunction>,
) -> Tagged<PrimitiveHeapObject> {
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let mut name = <Tagged<PrimitiveHeapObject>>::from_tagged_undefined(roots.undefined_value());
    {
        rt::local!(
            it = PrototypeIterator::construct_tagged(
                isolate,
                receiver,
                WhereToStart::StartAtReceiver,
                WhereToEnd::END_AT_NULL
            )
        );
        'outer: while !PrototypeIterator::is_at_end(it) {
            'next: {
                let current = PrototypeIterator::get_current::<TaggedUnion<JSPrototype>, JSPrototype>(it);
                if is_wasm_object_heap_object(current.base) {
                    break 'next;
                }
                if !is_js_object_heap_object(current.base) {
                    break 'outer;
                }
                let object = cast::<TaggedUnion<JSPrototype>, Tagged<JSObject>, JSObject, JSPrototype>(current);
                if is_access_check_needed_heap_object(object.base) {
                    break 'outer;
                }
                if JSReceiver::has_fast_properties(object.arrow() as *const JSReceiver) {
                    name = infer_method_name_from_fast_object(isolate, object, fun, name);
                } else if is_js_global_object_heap_object(object.base) {
                    name = infer_method_name_from_dictionary_global_dictionary(
                        isolate,
                        JSGlobalObject::global_dictionary(
                            cast::<Tagged<JSObject>, Tagged<JSGlobalObject>, JSGlobalObject, JSObject>(object).arrow(),
                            ACQUIRE_LOAD,
                        ),
                        fun,
                        name,
                    );
                } else {
                    name = infer_method_name_from_dictionary_name_dictionary(
                        isolate,
                        JSReceiver::property_dictionary(object.arrow() as *const JSReceiver),
                        fun,
                        name,
                    );
                }
            }
            PrototypeIterator::advance(it);
        }
    }
    if is_undefined(name.base) {
        return <Tagged<PrimitiveHeapObject>>::from_tagged_null(roots.null_value());
    }
    name
}

impl CallSiteInfo {
    pub unsafe fn get_method_name(info: DirectHandle<Self>) -> DirectHandle<Object> {
        let isolate = Isolate::Current();
        let receiver_or_instance = DirectHandle::<Object>::with_object_object(
            Self::receiver_or_instance(info.arrow().arrow().arrow()).base,
            isolate,
        );
        if Self::is_wasm(info.arrow().arrow().arrow()) {
            return DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ));
        }
        if is_null_or_undefined(receiver_or_instance.deref_object()) {
            return DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ));
        }
        let function = DirectHandle::<JSFunction>::with_object(
            cast::<
                TaggedUnion<Union<JSFunction, Smi>, TaggedObject>,
                Tagged<JSFunction>,
                JSFunction,
                Union<JSFunction, Smi>,
            >(Self::function(info.arrow().arrow().arrow())),
            isolate,
        );
        // Class members initializer function is not a method.
        if is_class_initializer_function(SharedFunctionInfo::kind(
            JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
        )) {
            return DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ));
        }
        let receiver = Object::to_object_object_direct_handle(isolate, receiver_or_instance, std::ptr::null::<i8>())
            .to_handle_checked();
        let mut name = Handle::<String>::with_object(
            SharedFunctionInfo::name(JSFunction::shared(function.arrow().arrow().arrow()).arrow()),
            isolate,
        );
        name = String::flatten_isolate_string_handle(isolate, name, AllocationType::Young);
        // ES2015 gives getters and setters name prefixes which must
        // be stripped to find the property name.
        if String::has_one_byte_prefix(name.arrow().arrow(), string_view::of(c"get "))
            || String::has_one_byte_prefix(name.arrow().arrow(), string_view::of(c"set "))
        {
            name = Factory::new_proper_sub_string(
                Isolate::factory(isolate),
                DirectHandle::<String>::from_handle(name),
                4,
                String::length(name.arrow().arrow()),
            );
        } else if String::length(name.arrow().arrow()) == 0 {
            // The function doesn't have a meaningful "name" property, however
            // the parser does store an inferred name "o.foo" for the common
            // case of `o.foo = function() {...}`, so see if we can derive a
            // property name to guess from that.
            name = handle::<Tagged<String>, String>(
                SharedFunctionInfo::inferred_name(JSFunction::shared(function.arrow().arrow().arrow()).arrow()),
                isolate,
            );
            let mut index = String::length(name.arrow().arrow()) as i32;
            while {
                index = index.wrapping_sub(1);
                index
            } >= 0
            {
                if String::get_with_isolate(name.arrow().arrow(), index as u32, isolate) == b'.' as u16 {
                    name = Factory::new_proper_sub_string(
                        Isolate::factory(isolate),
                        DirectHandle::<String>::from_handle(name),
                        index.wrapping_add(1) as u32,
                        String::length(name.arrow().arrow()),
                    );
                    break;
                }
            }
        }
        if String::length(name.arrow().arrow()) != 0 {
            rt::local!(
                key = PropertyKey::construct_handle(isolate, cast::<Handle<String>, Handle<Name>, Name, String>(name))
            );
            rt::local!(
                it = LookupIterator::construct_with_key(
                    isolate,
                    DirectHandle::<JSAny>::from_direct_handle_js_receiver(receiver),
                    *key,
                    LookupIteratorConfiguration::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR
                )
            );
            if matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
                if LookupIterator::get_data_value(it, AllowAllocation::new(true))
                    .base
                    .is_identical_to::<JSFunction>(function)
                {
                    return DirectHandle::from_handle_string(name);
                }
            } else if matches!(LookupIterator::state(it), LookupIteratorState::ACCESSOR) {
                let accessors = LookupIterator::get_accessors(it);
                if is_accessor_pair(accessors.deref_object()) {
                    let pair =
                        cast::<DirectHandle<Object>, DirectHandle<AccessorPair>, AccessorPair, Object>(accessors);
                    if AccessorPair::getter(pair.arrow().arrow().arrow()).base.eq(function.deref().base.base)
                        || AccessorPair::setter(pair.arrow().arrow().arrow()).base.eq(function.deref().base.base)
                    {
                        return DirectHandle::from_handle_string(name);
                    }
                }
            }
        }
        DirectHandle::<Object>::from_direct_handle_primitive_heap_object(direct_handle_tagged::<
            Tagged<PrimitiveHeapObject>,
            PrimitiveHeapObject,
        >(
            infer_method_name(isolate, receiver.deref(), function.deref()),
            isolate,
        ))
    }

    pub unsafe fn get_type_name(info: DirectHandle<Self>) -> DirectHandle<Object> {
        let isolate = Isolate::Current();
        if !Self::is_method_call(info.arrow().arrow().arrow()) {
            return DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ));
        }
        let receiver = Object::to_object_js_any_direct_handle(
            isolate,
            direct_handle_tagged::<TaggedUnion<JSAny, TaggedObject>, JSAny>(
                Self::receiver_or_instance(info.arrow().arrow().arrow()),
                isolate,
            ),
            std::ptr::null::<i8>(),
        )
        .to_handle_checked();
        if is_js_proxy_heap_object(receiver.deref().base) {
            return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::proxy_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        if is_js_function_heap_object(receiver.deref().base) {
            let function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(receiver);
            let class_name = JSFunction::get_debug_name(isolate, function, AllowAllocation::new(true));
            if String::length(class_name.arrow().arrow().arrow()) != 0 {
                return DirectHandle::from_direct_handle(class_name);
            }
        }
        DirectHandle::from_direct_handle(JSReceiver::get_constructor_name(isolate, receiver))
    }

    /// These methods are only valid for Wasm frames.
    pub unsafe fn get_wasm_function_index(this: *const Self) -> u32 {
        Smi::to_int(TaggedObject::from_tagged_impl(
            cast::<TaggedUnion<Union<JSFunction, Smi>, TaggedObject>, TaggedSmi, Smi, Union<JSFunction, Smi>>(
                Self::function(this),
            )
            .base,
        )) as u32
    }

    pub unsafe fn get_wasm_instance(this: *const Self) -> Tagged<WasmInstanceObject> {
        cast::<TaggedUnion<JSAny, TaggedObject>, Tagged<WasmInstanceObject>, WasmInstanceObject, JSAny>(
            Self::receiver_or_instance(this),
        )
    }

    pub unsafe fn get_wasm_module_name(info: DirectHandle<Self>) -> DirectHandle<Object> {
        let isolate = Isolate::Current();
        if Self::is_wasm(info.arrow().arrow().arrow()) {
            let mut name = DirectHandle::<String>::new();
            let module_object = direct_handle_tagged::<Tagged<WasmModuleObject>, WasmModuleObject>(
                WasmInstanceObject::module_object(Self::get_wasm_instance(info.arrow().arrow().arrow()).arrow()),
                isolate,
            );
            if WasmModuleObject::get_module_name_or_null(isolate, module_object).to_handle(&raw mut name) {
                return DirectHandle::from_direct_handle(name);
            }
        }
        DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    }

    /// Returns the 0-based source position, which is the offset into the Script in
    /// case of JavaScript, and the wire byte offset in the module in case of Wasm.
    /// In case of async promise combinator frames, this returns the index of the
    /// promise.
    pub unsafe fn get_source_position(info: DirectHandle<Self>) -> i32 {
        let flags = Self::flags(info.arrow().arrow().arrow());
        if flags.is_source_position_computed() {
            return Self::code_offset_or_source_position(info.arrow().arrow().arrow());
        }
        let source_position =
            Self::compute_source_position(info, Self::code_offset_or_source_position(info.arrow().arrow().arrow()));
        Self::set_code_offset_or_source_position(
            info.arrow().arrow().arrow(),
            source_position,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_flags(info.arrow().arrow().arrow(), flags.with_is_source_position_computed(true));
        source_position
    }

    /// Attempts to fill the |location| based on the |info|, and avoids
    /// triggering source position table building for JavaScript frames.
    pub unsafe fn compute_location(info: DirectHandle<Self>, location: *mut MessageLocation) -> bool {
        let isolate = Isolate::Current();
        if Self::is_wasm(info.arrow().arrow().arrow()) {
            let pos = Self::get_source_position(info);
            let script = Handle::<Script>::with_object(
                WasmModuleObject::script(
                    WasmInstanceObject::module_object(Self::get_wasm_instance(info.arrow().arrow().arrow()).arrow())
                        .arrow(),
                ),
                isolate,
            );
            {
                rt::local!(t = MessageLocation::construct_with_script(script, pos, pos.wrapping_add(1)));
                *location = *t;
            }
            return true;
        }
        if Self::is_builtin(info.arrow().arrow().arrow()) {
            return false;
        }
        let shared = Handle::<SharedFunctionInfo>::with_object(
            Self::get_shared_function_info(info.arrow().arrow().arrow()),
            isolate,
        );
        if !SharedFunctionInfo::is_subject_to_debugging(shared.arrow().arrow()) {
            return false;
        }
        let script = Handle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                shared.arrow().arrow(),
            )),
            isolate,
        );
        if is_undefined(Script::source(script.arrow().arrow()).base) {
            return false;
        }
        if Self::flags(info.arrow().arrow().arrow()).is_source_position_computed()
            || (SharedFunctionInfo::has_bytecode_array(shared.arrow().arrow())
                && BytecodeArray::has_source_position_table(
                    SharedFunctionInfo::get_bytecode_array_isolate(shared.arrow().arrow(), isolate).arrow(),
                ))
        {
            let pos = Self::get_source_position(info);
            {
                rt::local!(
                    t = MessageLocation::construct_with_script_and_shared_and_start_pos(
                        script,
                        pos,
                        pos.wrapping_add(1),
                        shared
                    )
                );
                *location = *t;
            }
        } else {
            let code_offset = Self::code_offset_or_source_position(info.arrow().arrow().arrow());
            {
                rt::local!(t = MessageLocation::construct_with_script_and_shared(script, shared, code_offset));
                *location = *t;
            }
        }
        true
    }

    pub unsafe fn compute_source_position(info: DirectHandle<Self>, offset: i32) -> i32 {
        let isolate = Isolate::Current();
        if Self::is_wasm(info.arrow().arrow().arrow()) {
            let module = WasmTrustedInstanceData::module(
                WasmInstanceObject::trusted_data(
                    Self::get_wasm_instance(info.arrow().arrow().arrow()).arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                )
                .arrow(),
            );
            let func_index = Self::get_wasm_function_index(info.arrow().arrow().arrow());
            return get_source_position(module, func_index, offset as u32);
        }
        if Self::is_builtin(info.arrow().arrow().arrow()) {
            return 0;
        }
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            Self::get_shared_function_info(info.arrow().arrow().arrow()),
            isolate,
        );
        SharedFunctionInfo::ensure_source_positions_available(isolate, shared);
        let code = Self::code_object(info.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate));
        AbstractCode::source_position(
            cast::<TaggedHeapObject, Tagged<AbstractCode>, AbstractCode, HeapObject>(code).arrow(),
            isolate,
            offset,
        )
    }

    pub unsafe fn get_script(this: *const Self) -> optional<Tagged<Script>> {
        if Self::is_wasm(this) {
            return optional::from_v(WasmModuleObject::script(
                WasmTrustedInstanceData::module_object(
                    WasmInstanceObject::trusted_data(
                        Self::get_wasm_instance(this).arrow(),
                        IsolateForSandbox::new::<Isolate>(Isolate::Current()),
                    )
                    .arrow(),
                )
                .arrow(),
            ));
        }
        if Self::is_builtin(this) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let script = TaggedObject::from_tagged_impl(
            SharedFunctionInfo::script(Self::get_shared_function_info(this).arrow()).base,
        );
        if is_script(script) {
            return optional::from_v(cast::<TaggedObject, Tagged<Script>, Script, Object>(script));
        }
        optional::from_nullopt_t(NULLOPT)
    }

    pub unsafe fn get_shared_function_info(this: *const Self) -> Tagged<SharedFunctionInfo> {
        JSFunction::shared(
            cast::<
                TaggedUnion<Union<JSFunction, Smi>, TaggedObject>,
                Tagged<JSFunction>,
                JSFunction,
                Union<JSFunction, Smi>,
            >(Self::function(this))
            .arrow(),
        )
    }

    /// Returns the script ID if one is attached,
    /// Message::NO_SCRIPT_ID_INFO otherwise.
    pub unsafe fn get_script_with_isolate(
        isolate: *mut Isolate,
        info: DirectHandle<Self>,
    ) -> MaybeDirectHandle<Script> {
        let mut script = Self::get_script(info.arrow().arrow().arrow());
        if script.to_bool() {
            return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Tagged<Script>, Script>(
                *optional::<Tagged<Script>>::deref_mut(&raw mut script),
                isolate,
            ));
        }
        MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE)
    }
}

pub unsafe fn is_non_empty_string(object: DirectHandle<Object>) -> bool {
    is_string(object.deref_object())
        && String::length(cast::<TaggedObject, Tagged<String>, String, Object>(object.deref_object()).arrow()) > 0
}

pub unsafe fn append_file_location(
    isolate: *mut Isolate,
    frame: DirectHandle<CallSiteInfo>,
    builder: *mut IncrementalStringBuilder,
) {
    let script_name_or_source_url = DirectHandle::<Object>::with_object_object(
        CallSiteInfo::get_script_name_or_source_url(frame.arrow().arrow().arrow()),
        isolate,
    );
    if !is_string(script_name_or_source_url.deref_object()) && CallSiteInfo::is_eval(frame.arrow().arrow().arrow()) {
        let script = CallSiteInfo::get_script_with_isolate(isolate, frame).to_handle_checked();
        append_eval_origin(isolate, script, builder);
        // Expecting source position to follow.
        IncrementalStringBuilder::append_c_string_literal::<3, 3>(builder, rt::literal(b", \0"));
    }
    if is_non_empty_string(script_name_or_source_url) {
        IncrementalStringBuilder::append_string_string(
            builder,
            cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(script_name_or_source_url),
        );
    } else {
        // Source code does not originate from a file and is not native, but we
        // can still get the source position inside the source string, e.g. in
        // an eval string.
        IncrementalStringBuilder::append_c_string_literal::<12, 12>(builder, rt::literal(b"<anonymous>\0"));
    }
    let line_number = CallSiteInfo::get_line_number(frame);
    if line_number != Message::NO_LINE_NUMBER_INFO {
        IncrementalStringBuilder::append_character(builder, b':');
        IncrementalStringBuilder::append_int(builder, line_number);
        let column_number = CallSiteInfo::get_column_number(frame);
        if column_number != Message::NO_COLUMN_INFO {
            IncrementalStringBuilder::append_character(builder, b':');
            IncrementalStringBuilder::append_int(builder, column_number);
        }
    }
}

/// Returns true iff
/// 1. the subject ends with '.' + pattern or ' ' + pattern, or
/// 2. subject == pattern.
pub unsafe fn string_ends_with_method_name(
    isolate: *mut Isolate,
    subject: DirectHandle<String>,
    pattern: DirectHandle<String>,
) -> bool {
    if String::equals_isolate(isolate, subject, pattern) {
        return true;
    }
    rt::object!(
        subject_reader = FlatStringReader::construct(
            isolate,
            String::flatten_isolate_string_direct_handle(isolate, subject, AllocationType::Young)
        )
    );
    rt::object!(
        pattern_reader = FlatStringReader::construct(
            isolate,
            String::flatten_isolate_string_direct_handle(isolate, pattern, AllocationType::Young)
        )
    );
    let mut pattern_index = FlatStringReader::length(pattern_reader).wrapping_sub(1) as i32;
    let mut subject_index = FlatStringReader::length(subject_reader).wrapping_sub(1) as i32;
    // Iterate over len + 1.
    let mut i: u32 = 0;
    while i <= FlatStringReader::length(pattern_reader) {
        if subject_index < 0 {
            return false;
        }
        let subject_char = FlatStringReader::get(subject_reader, subject_index as u32);
        if i == FlatStringReader::length(pattern_reader) {
            if subject_char != b'.' as u32 && subject_char != b' ' as u32 {
                return false;
            }
        } else if subject_char != FlatStringReader::get(pattern_reader, pattern_index as u32) {
            return false;
        }
        pattern_index = pattern_index.wrapping_sub(1);
        subject_index -= 1;
        i = i.wrapping_add(1);
    }
    true
}

pub unsafe fn append_method_call(
    isolate: *mut Isolate,
    frame: DirectHandle<CallSiteInfo>,
    builder: *mut IncrementalStringBuilder,
) {
    let type_name = CallSiteInfo::get_type_name(frame);
    let method_name = CallSiteInfo::get_method_name(frame);
    let function_name =
        DirectHandle::<Object>::from_direct_handle_primitive_heap_object(CallSiteInfo::get_function_name(frame));
    if is_non_empty_string(function_name) {
        let function_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(function_name);
        if is_non_empty_string(type_name) {
            let type_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(type_name);
            if String::is_identifier(isolate, function_string)
                && !String::equals_isolate(isolate, function_string, type_string)
            {
                IncrementalStringBuilder::append_string_string(builder, type_string);
                IncrementalStringBuilder::append_character(builder, b'.');
            }
        }
        IncrementalStringBuilder::append_string_string(builder, function_string);
        if is_non_empty_string(method_name) {
            let method_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(method_name);
            if !string_ends_with_method_name(isolate, function_string, method_string) {
                IncrementalStringBuilder::append_c_string_literal::<6, 6>(builder, rt::literal(b" [as \0"));
                IncrementalStringBuilder::append_string_string(builder, method_string);
                IncrementalStringBuilder::append_character(builder, b']');
            }
        }
    } else {
        if is_non_empty_string(type_name) {
            IncrementalStringBuilder::append_string_string(
                builder,
                cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(type_name),
            );
            IncrementalStringBuilder::append_character(builder, b'.');
        }
        if is_non_empty_string(method_name) {
            IncrementalStringBuilder::append_string_string(
                builder,
                cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(method_name),
            );
        } else {
            IncrementalStringBuilder::append_c_string_literal::<12, 12>(builder, rt::literal(b"<anonymous>\0"));
        }
    }
}

pub unsafe fn serialize_js_stack_frame(
    isolate: *mut Isolate,
    frame: DirectHandle<CallSiteInfo>,
    builder: *mut IncrementalStringBuilder,
) {
    let function_name =
        DirectHandle::<Object>::from_direct_handle_primitive_heap_object(CallSiteInfo::get_function_name(frame));
    if CallSiteInfo::is_async(frame.arrow().arrow().arrow()) {
        IncrementalStringBuilder::append_c_string_literal::<7, 7>(builder, rt::literal(b"async \0"));
        if CallSiteInfo::is_promise_all(frame.arrow().arrow().arrow())
            || CallSiteInfo::is_promise_any(frame.arrow().arrow().arrow())
            || CallSiteInfo::is_promise_all_settled(frame.arrow().arrow().arrow())
        {
            if is_non_empty_string(function_name) {
                IncrementalStringBuilder::append_c_string_literal::<9, 9>(builder, rt::literal(b"Promise.\0"));
                IncrementalStringBuilder::append_string_string(
                    builder,
                    cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(function_name),
                );
            } else {
                IncrementalStringBuilder::append_c_string_literal::<12, 12>(builder, rt::literal(b"<anonymous>\0"));
            }
            IncrementalStringBuilder::append_c_string_literal::<9, 9>(builder, rt::literal(b" (index \0"));
            IncrementalStringBuilder::append_int(builder, CallSiteInfo::get_source_position(frame));
            IncrementalStringBuilder::append_character(builder, b')');
            return;
        }
    }
    if CallSiteInfo::is_method_call(frame.arrow().arrow().arrow()) {
        append_method_call(isolate, frame, builder);
    } else if CallSiteInfo::is_constructor(frame.arrow().arrow().arrow()) {
        IncrementalStringBuilder::append_c_string_literal::<5, 5>(builder, rt::literal(b"new \0"));
        if is_non_empty_string(function_name) {
            IncrementalStringBuilder::append_string_string(
                builder,
                cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(function_name),
            );
        } else {
            IncrementalStringBuilder::append_c_string_literal::<12, 12>(builder, rt::literal(b"<anonymous>\0"));
        }
    } else if is_non_empty_string(function_name) {
        IncrementalStringBuilder::append_string_string(
            builder,
            cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(function_name),
        );
    } else {
        append_file_location(isolate, frame, builder);
        return;
    }
    IncrementalStringBuilder::append_c_string_literal::<3, 3>(builder, rt::literal(b" (\0"));
    append_file_location(isolate, frame, builder);
    IncrementalStringBuilder::append_character(builder, b')');
}

pub unsafe fn serialize_wasm_stack_frame(
    isolate: *mut Isolate,
    frame: DirectHandle<CallSiteInfo>,
    builder: *mut IncrementalStringBuilder,
) {
    let module_name = CallSiteInfo::get_wasm_module_name(frame);
    let function_name =
        DirectHandle::<Object>::from_direct_handle_primitive_heap_object(CallSiteInfo::get_function_name(frame));
    let has_name = !is_null_object(module_name.deref_object()) || !is_null_object(function_name.deref_object());
    if has_name {
        if is_null_object(module_name.deref_object()) {
            IncrementalStringBuilder::append_string_string(
                builder,
                cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(function_name),
            );
        } else {
            IncrementalStringBuilder::append_string_string(
                builder,
                cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(module_name),
            );
            if !is_null_object(function_name.deref_object()) {
                IncrementalStringBuilder::append_character(builder, b'.');
                IncrementalStringBuilder::append_string_string(
                    builder,
                    cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(function_name),
                );
            }
        }
        IncrementalStringBuilder::append_c_string_literal::<3, 3>(builder, rt::literal(b" (\0"));
    }
    let url = DirectHandle::<Object>::with_object_object(
        CallSiteInfo::get_script_name_or_source_url(frame.arrow().arrow().arrow()),
        isolate,
    );
    if is_non_empty_string(url) {
        IncrementalStringBuilder::append_string_string(
            builder,
            cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(url),
        );
    } else {
        IncrementalStringBuilder::append_c_string_literal::<12, 12>(builder, rt::literal(b"<anonymous>\0"));
    }
    IncrementalStringBuilder::append_character(builder, b':');
    let wasm_func_index = CallSiteInfo::get_wasm_function_index(frame.arrow().arrow().arrow()) as i32;
    IncrementalStringBuilder::append_c_string_literal::<15, 15>(builder, rt::literal(b"wasm-function[\0"));
    IncrementalStringBuilder::append_int(builder, wasm_func_index);
    IncrementalStringBuilder::append_c_string_literal::<3, 3>(builder, rt::literal(b"]:\0"));
    rt::local!(buffer, [i8; 16]);
    sn_print_f(
        <span<i8>>::from_r(array_vector::<i8, 16>(buffer)),
        c"0x%x".as_ptr(),
        rt::va!(CallSiteInfo::get_column_number(frame).wrapping_sub(1)),
    );
    IncrementalStringBuilder::append_c_string(builder, buffer as *const i8);
    if has_name {
        IncrementalStringBuilder::append_character(builder, b')');
    }
}

pub unsafe fn serialize_builtin_stack_frame(
    isolate: *mut Isolate,
    frame: DirectHandle<CallSiteInfo>,
    builder: *mut IncrementalStringBuilder,
) {
    IncrementalStringBuilder::append_string_string(
        builder,
        cast::<DirectHandle<PrimitiveHeapObject>, DirectHandle<String>, String, PrimitiveHeapObject>(
            CallSiteInfo::get_function_name(frame),
        ),
    );
    IncrementalStringBuilder::append_c_string_literal::<15, 15>(builder, rt::literal(b" (<anonymous>)\0"));
}

pub unsafe fn serialize_call_site_info(
    isolate: *mut Isolate,
    frame: DirectHandle<CallSiteInfo>,
    builder: *mut IncrementalStringBuilder,
) {
    if CallSiteInfo::is_wasm(frame.arrow().arrow().arrow()) {
        serialize_wasm_stack_frame(isolate, frame, builder);
        return;
    }
    if CallSiteInfo::is_builtin(frame.arrow().arrow().arrow()) {
        serialize_builtin_stack_frame(isolate, frame, builder);
        return;
    }
    serialize_js_stack_frame(isolate, frame, builder);
}

pub unsafe fn serialize_call_site_info_should_throw(
    isolate: *mut Isolate,
    frame: DirectHandle<CallSiteInfo>,
    should_throw: ShouldThrow,
) -> MaybeDirectHandle<String> {
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    serialize_call_site_info(isolate, frame, builder);
    IncrementalStringBuilder::finish(builder, should_throw)
}
