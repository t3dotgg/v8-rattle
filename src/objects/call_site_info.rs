// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/call-site-info-inl.h, src/objects/call-site-info.cc, src/objects/call-site-info.h

use crate::include::v8_message::Message;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_5, BitField};
use crate::src::base::logging::{check, cmp_lt_impl, unreachable, v8_fatal};
use crate::src::base::strings::snprintf;
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::base::vector::array_vector;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{ACQUIRE_LOAD, AllocationType, ShouldThrow, WhereToStart};
use crate::src::debug::debug_wasm_objects::get_wasm_function_debug_name;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, DirectHandleCode, Handle, Handle_2, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::casting::{CastTraitsImpl, CastTraitsImplUnion, cast, checked_cast};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::dictionary::{GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::function_kind::is_class_initializer_function;
use crate::src::objects::hash_table::{BaseShape, HashTable};
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, is_accessor_pair, is_bytecode_wrapper, is_code_wrapper, is_js_function_heap_object,
    is_js_global_object_heap_object, is_js_global_proxy, is_js_object_heap_object, is_js_proxy_heap_object, is_script,
    is_script_heap_object, is_string, is_symbol, is_symbol_heap_object, is_wasm_object_heap_object,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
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
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_bytecode_array_heap_object, src::objects::heap_object::is_code_heap_object};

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

rt::derives!(CallSiteInfo, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallSiteInfoFlags {
    pub base: BitFieldGroup<CallSiteInfoFlags, u32>,
}

rt::derives!(CallSiteInfoFlags, base: BitFieldGroup<CallSiteInfoFlags, u32>);

impl CallSiteInfoFlags {
    #[inline]
    pub unsafe fn is_wasm(self) -> bool { self.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn is_strict(self) -> bool { self.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn is_constructor(self) -> bool { self.get::<bool, 2, 1, { <BitField<bool, 2, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn is_async(self) -> bool { self.get::<bool, 3, 1, { <BitField<bool, 3, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn is_builtin(self) -> bool { self.get::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn is_source_position_computed(self) -> bool {
        self.get::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_source_position_computed(self, value: bool) -> Self {
        self.with::<bool, 5, 1, { <BitField<bool, 5, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_5 }, 0, 0>(value)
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
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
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
    pub unsafe fn is_wasm(&self) -> bool { self.flags().is_wasm() }

    #[inline]
    pub unsafe fn is_builtin(&self) -> bool { self.flags().is_builtin() }

    #[inline]
    pub unsafe fn is_strict(&self) -> bool { self.flags().is_strict() }

    #[inline]
    pub unsafe fn is_constructor(&self) -> bool { self.flags().is_constructor() }

    #[inline]
    pub unsafe fn is_async(&self) -> bool { self.flags().is_async() }

    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        receiver_or_instance: TaggedUnion<JSAny, TaggedObject>,
        function: TaggedUnion<Union<JSFunction, Smi>, TaggedObject>,
        code_object: TaggedUnion<Union3<Code, BytecodeArray, Undefined>>,
        code_offset_or_source_position: i32,
        flags: i32,
    ) {
        Struct::construct(self, witness.roots().call_site_info_map());
        self.code_object.construct_with_maybe_value(witness, code_object);
        self.receiver_or_instance.construct_with_witness(witness, receiver_or_instance);
        self.function.construct_with_witness(witness, function);
        self.code_offset_or_source_position.construct_from_smi(Smi::from_int(code_offset_or_source_position));
        self.flags.construct(CallSiteInfoFlags::new(flags as u32));
    }

    #[inline]
    pub unsafe fn code_object(&self, isolate: IsolateForSandbox) -> TaggedHeapObject {
        // The field can contain either a Code or a BytecodeArray, so we need to use
        // the kUnknownTrustedPointerTag. Since we can then no longer rely on the
        // type-checking mechanism of trusted pointers we need to perform manual type
        // checks afterwards.
        let object = self.code_object.acquire_load_maybe_empty(isolate);
        checked_cast::<
            Union<Code, BytecodeArray>,
            Object,
            _,
            TaggedUnion<Union<Code, BytecodeArray>>,
            CastTraitsImplUnion<Union<Code, BytecodeArray>>,
            (),
            (),
            _,
            CastTraitsImpl<Code>,
            CastTraitsCode,
            (),
            CastTraitsImpl<BytecodeArray>,
            CastTraitsBytecodeArray,
            (),
        >(object)
        .base
    }

    #[inline]
    pub unsafe fn receiver_or_instance(&self) -> TaggedUnion<JSAny, TaggedObject> { self.receiver_or_instance.load_3() }

    #[inline]
    pub unsafe fn function(&self) -> TaggedUnion<Union<JSFunction, Smi>, TaggedObject> { self.function.load_3() }

    #[inline]
    pub unsafe fn code_offset_or_source_position(&self) -> i32 {
        self.code_offset_or_source_position.load_smi().value()
    }

    #[inline]
    pub unsafe fn set_code_offset_or_source_position(&self, value: i32, mode: WriteBarrierMode) {
        self.code_offset_or_source_position.store_smi(self.base.base.p(), Smi::from_int(value), mode);
    }

    #[inline]
    pub unsafe fn flags(&self) -> CallSiteInfoFlags { self.flags.load() }

    #[inline]
    pub unsafe fn set_flags(&self, value: CallSiteInfoFlags) { self.flags.store(value); }

    pub unsafe fn construct_from_raw_data(
        isolate: Ptr<Isolate>,
        frames: DirectHandle<FixedArray>,
        index: i32,
    ) -> DirectHandle<Self> {
        let base_index = index.wrapping_mul(CallSiteInfoFields::Count as i32);
        let receiver = DirectHandle::<Object, Handle<Object>>::with_object_object(
            frames.get(base_index.wrapping_add(CallSiteInfoFields::Receiver as i32) as u32),
            isolate,
        );
        let function = DirectHandle::<Object, Handle<Object>>::with_object_object(
            frames.get(base_index.wrapping_add(CallSiteInfoFields::Function as i32) as u32),
            isolate,
        );
        let code_obj = DirectHandle::<Object, Handle<Object>>::with_object_object(
            frames.get((base_index + CallSiteInfoFields::Code as i32) as u32),
            isolate,
        );
        let resolved_code: DirectHandleCode = if is_code_wrapper(code_obj.deref_object()) {
            DirectHandleCode::from_handle_code(handle(
                cast::<CodeWrapper, Object, _, DirectHandle<CodeWrapper>>(code_obj)
                    .code(IsolateForSandbox::from_isolate(isolate)),
                isolate,
            ))
        } else if is_bytecode_wrapper(code_obj.deref_object()) {
            DirectHandleCode::from_handle_bytecode_array(handle(
                cast::<BytecodeWrapper, Object, _, DirectHandle<BytecodeWrapper>>(code_obj)
                    .bytecode(IsolateForSandbox::from_isolate(isolate)),
                isolate,
            ))
        } else if is_undefined_object(code_obj.deref_object()) {
            DirectHandleCode::from_handle_undefined(isolate.factory().undefined_value())
        } else {
            unreachable!()
        };
        let offset = Smi::to_int(frames.get(base_index.wrapping_add(CallSiteInfoFields::Offset as i32) as u32));
        let flags = Smi::to_int(frames.get(base_index.wrapping_add(CallSiteInfoFields::Flags as i32) as u32));
        DirectHandle::from_handle(isolate.factory().new_call_site_info(
            cast::<JSAny, Object, _, _>(receiver),
            cast::<Union<Smi, JSFunction>, Object, _, _>(function),
            resolved_code,
            offset,
            flags,
        ))
    }

    /// Expand a raw stack-capture array that may contain deferred entries
    /// (optimized/baseline frames that were not Summarize'd at capture time)
    /// into a fully-resolved raw array where every entry corresponds to one
    /// logical JS frame.  Non-deferred entries are copied as-is.
    pub unsafe fn expand_deferred_frames(
        isolate: Ptr<Isolate>,
        raw_data: Handle_2<FixedArray>,
    ) -> Handle_2<FixedArray> {
        let entry_count = (*Ptr::to(&mut raw_data.length()).value_move() / CallSiteInfoFields::Count as u32) as i32;
        // Resolve deferred baseline frames in-place (PC offset → bytecode offset).
        for i in 0..entry_count {
            let base = i.wrapping_mul(CallSiteInfoFields::Count as i32);
            let flags = Smi::to_int(raw_data.get(base.wrapping_add(CallSiteInfoFields::Flags as i32) as u32));
            if (flags & CallSiteInfoFlag::IsDeferredBaselineFrame as i32) as u32 != 0 {
                // Resolve the bytecode offset from the raw PC offset.
                let code_obj = raw_data.get((base + CallSiteInfoFields::Code as i32) as u32);
                check!(is_code_wrapper(code_obj), c"IsCodeWrapper(code_obj)");
                let code = cast::<CodeWrapper, Object, _, Tagged<CodeWrapper>>(code_obj)
                    .code(IsolateForSandbox::from_isolate(isolate));
                let pc_offset = Smi::to_uint(raw_data.get(base.wrapping_add(CallSiteInfoFields::Offset as i32) as u32));
                // pc_offset is not trusted, make sure it matches the code.
                let _cmp = cmp_lt_impl(pc_offset, code.instruction_size());
                rt::check!(_cmp, v8_fatal, c"pc_offset < code->instruction_size()");
                let bytecode_array = code.get_baseline_bytecode_array();
                let bytecode_offset = code.get_bytecode_offset_for_baseline_pc(
                    code.instruction_start().wrapping_add(pc_offset as usize),
                    bytecode_array,
                );
                raw_data.set_value(
                    (base + CallSiteInfoFields::Code as i32) as u32,
                    TaggedObject::from_tagged_impl(bytecode_array.wrapper().base.base),
                    DEFAULT_MODE,
                );
                raw_data
                    .set(base.wrapping_add(CallSiteInfoFields::Offset as i32) as u32, Smi::from_int(bytecode_offset));
                // Strip deferred flags.
                let clean_flags = flags & !Self::DEFERRED_FLAGS_MASK;
                raw_data.set(base.wrapping_add(CallSiteInfoFields::Flags as i32) as u32, Smi::from_int(clean_flags));
            }
        }
        raw_data
    }

    pub unsafe fn is_promise_all(&self) -> bool {
        if !self.is_async() {
            return false;
        }
        let fun = cast::<JSFunction, Union<JSFunction, Smi>, _, Tagged<JSFunction>>(self.function());
        fun.base.base.eq(fun.native_context().promise_all().base.base)
    }

    pub unsafe fn is_promise_all_settled(&self) -> bool {
        if !self.is_async() {
            return false;
        }
        let fun = cast::<JSFunction, Union<JSFunction, Smi>, _, Tagged<JSFunction>>(self.function());
        fun.base.base.eq(fun.native_context().promise_all_settled().base.base)
    }

    pub unsafe fn is_promise_any(&self) -> bool {
        if !self.is_async() {
            return false;
        }
        let fun = cast::<JSFunction, Union<JSFunction, Smi>, _, Tagged<JSFunction>>(self.function());
        fun.base.base.eq(fun.native_context().promise_any().base.base)
    }

    pub unsafe fn is_native(&self) -> bool {
        if self.is_builtin() {
            return true;
        }
        let script = self.get_script();
        if script.to_bool() {
            return matches!(script.value_mut().type_(), ScriptType::Native);
        }
        false
    }

    pub unsafe fn is_eval(&self) -> bool {
        let script = self.get_script();
        if script.to_bool() {
            return script.value_mut().has_eval_origin();
        }
        false
    }

    pub unsafe fn is_user_java_script(&self) -> bool {
        if self.is_wasm() {
            return false;
        }
        if self.is_builtin() {
            return false;
        }
        self.get_shared_function_info().is_user_java_script()
    }

    pub unsafe fn is_method_call(&self) -> bool {
        if self.is_wasm() {
            return false;
        }
        if self.is_builtin() {
            return false;
        }
        !self.is_toplevel() && !self.is_constructor()
    }

    pub unsafe fn is_toplevel(&self) -> bool {
        is_js_global_proxy(self.receiver_or_instance().base) || is_null_or_undefined(self.receiver_or_instance().base)
    }

    pub unsafe fn get_line_number(info: DirectHandle<Self>) -> i32 {
        let isolate = Isolate::Current();
        if info.is_wasm() {
            return 1;
        }
        let mut script = <DirectHandle<Script>>::new();
        if Self::get_script_with_isolate(isolate, info).to_handle(script.p()) {
            let position = Self::get_source_position(info);
            let mut line_number = Script::get_line_number_script(script, position).wrapping_add(1);
            if script.has_source_url_comment() {
                line_number = line_number.wrapping_sub(script.line_offset());
            }
            return line_number;
        }
        Message::NO_LINE_NUMBER_INFO
    }

    pub unsafe fn get_column_number(callsite_info: DirectHandle<Self>) -> i32 {
        let isolate = Isolate::Current();
        let position = Self::get_source_position(callsite_info);
        if callsite_info.is_wasm() {
            return position.wrapping_add(1);
        }
        let mut script = <DirectHandle<Script>>::new();
        if Self::get_script_with_isolate(isolate, callsite_info).to_handle(script.p()) {
            let mut position_info = ScriptPositionInfo::new();
            Script::get_position_info_script(script, position, position_info.p(), OffsetFlag::WithOffset);
            let mut column_number = position_info.column.wrapping_add(1);
            if script.has_source_url_comment() && position_info.line == script.line_offset() {
                column_number = column_number.wrapping_sub(script.column_offset());
            }
            return column_number;
        }
        Message::NO_COLUMN_INFO
    }

    pub unsafe fn get_enclosing_line_number(info: DirectHandle<Self>) -> i32 {
        let isolate = Isolate::Current();
        if info.is_wasm() {
            return 1;
        }
        let mut script = <DirectHandle<Script>>::new();
        if !Self::get_script_with_isolate(isolate, info).to_handle(script.p()) {
            return Message::NO_LINE_NUMBER_INFO;
        }
        let position = info.get_shared_function_info().function_token_position();
        Script::get_line_number_script(script, position).wrapping_add(1)
    }

    pub unsafe fn get_enclosing_column_number(info: DirectHandle<Self>) -> i32 {
        let isolate = Isolate::Current();
        if info.is_wasm() {
            // TODO(clemensb): This can load the wrong module via in-sandbox corruption.
            let module = info.get_wasm_instance().trusted_data(IsolateForSandbox::from_isolate(isolate)).module();
            let func_index = info.get_wasm_function_index();
            return get_wasm_function_offset(module, func_index);
        }
        let mut script = <DirectHandle<Script>>::new();
        if !Self::get_script_with_isolate(isolate, info).to_handle(script.p()) {
            return Message::NO_COLUMN_INFO;
        }
        let position = info.get_shared_function_info().function_token_position();
        Script::get_column_number_script(script, position).wrapping_add(1)
    }

    pub unsafe fn get_script_id(&self) -> i32 {
        let script = self.get_script();
        if script.to_bool() {
            return script.value_mut().id();
        }
        Message::NO_SCRIPT_ID_INFO
    }

    pub unsafe fn get_script_name(&self) -> TaggedObject {
        let script = self.get_script();
        if script.to_bool() {
            return script.value_mut().name();
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(Isolate::Current()).null_value().base.base.base)
    }

    pub unsafe fn get_script_name_or_source_url(&self) -> TaggedObject {
        let script = self.get_script();
        if script.to_bool() {
            return script.value_mut().get_name_or_source_url();
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(Isolate::Current()).null_value().base.base.base)
    }

    pub unsafe fn get_script_source(&self) -> TaggedObject {
        let script = self.get_script();
        if script.to_bool() {
            if script.value_mut().has_valid_source() {
                return TaggedObject::from_tagged_impl(script.value_mut().source().base.base);
            }
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(Isolate::Current()).null_value().base.base.base)
    }

    pub unsafe fn get_script_source_mapping_url(&self) -> TaggedObject {
        let script = self.get_script();
        if script.to_bool() {
            return script.value_mut().source_mapping_url();
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(Isolate::Current()).null_value().base.base.base)
    }

    pub unsafe fn get_script_hash(info: DirectHandle<Self>) -> DirectHandle<String> {
        let mut script = <DirectHandle<Script>>::new();
        let isolate = Isolate::Current();
        if !Self::get_script_with_isolate(isolate, info).to_handle(script.p()) {
            return DirectHandle::from_handle_internalized_string(isolate.factory().empty_string());
        }
        if script.has_valid_source() {
            return Script::get_script_hash(isolate, script, /* forceForInspector: */ false);
        }
        DirectHandle::from_handle_internalized_string(isolate.factory().empty_string())
    }
}

pub unsafe fn append_eval_origin(
    isolate: Ptr<Isolate>,
    script: DirectHandle<Script>,
    builder: Ptr<IncrementalStringBuilder>,
) {
    let source_url =
        DirectHandle::<Object, Handle<Object>>::with_object_object(script.get_name_or_source_url(), isolate);
    if is_string(source_url.deref_object()) {
        builder.append_string_string(cast::<String, Object, _, _>(source_url));
        return;
    }
    let mut current_script = script;
    let mut nesting: i32 = 0;
    while !builder.has_overflowed() {
        builder.append_c_string_literal::<9, 9>(Ptr::new(rt::literal(b"eval at \0")));
        if !current_script.has_eval_from_shared() {
            builder.append_c_string_literal::<12, 12>(Ptr::new(rt::literal(b"<anonymous>\0")));
            break;
        }
        let eval_shared = <DirectHandle<SharedFunctionInfo>>::with_object(current_script.eval_from_shared(), isolate);
        let eval_name = <DirectHandle<String>>::from_handle(SharedFunctionInfo::debug_name(
            isolate,
            eval_shared,
            AllowAllocation::new(true),
        ));
        if eval_name.length() != 0 {
            builder.append_string_string(eval_name);
        } else {
            builder.append_c_string_literal::<12, 12>(Ptr::new(rt::literal(b"<anonymous>\0")));
        }
        if !is_script_heap_object(eval_shared.script()) {
            break;
        }
        let eval_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(eval_shared.script()),
            isolate,
        );
        builder.append_c_string_literal::<3, 3>(Ptr::new(rt::literal(b" (\0")));
        nesting = nesting.wrapping_add(1);
        if eval_script.has_eval_origin() {
            // Eval script originated from another eval.
            let eval_source_url = DirectHandle::<Object, Handle<Object>>::with_object_object(
                eval_script.get_name_or_source_url(),
                isolate,
            );
            if is_string(eval_source_url.deref_object()) {
                builder.append_string_string(cast::<String, Object, _, _>(eval_source_url));
                break;
            }
            current_script = eval_script;
            continue;
        }
        // eval script originated from "real" source.
        let eval_script_name = DirectHandle::<Object, Handle<Object>>::with_object_object(eval_script.name(), isolate);
        if is_string(eval_script_name.deref_object()) {
            builder.append_string_string(cast::<String, Object, _, _>(eval_script_name));
            let mut info = ScriptPositionInfo::new();
            if Script::get_position_info_script(
                eval_script,
                Script::get_eval_position(isolate, current_script),
                info.p(),
                OffsetFlag::NoOffset,
            ) {
                builder.append_character(b':');
                builder.append_int(info.line.wrapping_add(1));
                builder.append_character(b':');
                builder.append_int(info.column.wrapping_add(1));
            }
        } else {
            builder.append_c_string_literal::<15, 15>(Ptr::new(rt::literal(b"unknown source\0")));
        }
        break;
    }
    let mut i: i32 = 0;
    while i < nesting && !builder.has_overflowed() {
        builder.append_character(b')');
        i += 1;
    }
}

impl CallSiteInfo {
    pub unsafe fn get_eval_origin(info: DirectHandle<Self>) -> MaybeDirectHandle<PrimitiveHeapObject> {
        let isolate = Isolate::Current();
        let mut script = <DirectHandle<Script>>::new();
        if !Self::get_script_with_isolate(isolate, info).to_handle(script.p()) || !script.has_eval_origin() {
            return MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value());
        }
        let source_url =
            DirectHandle::<Object, Handle<Object>>::with_object_object(script.get_name_or_source_url(), isolate);
        if is_string(source_url.deref_object()) {
            return MaybeDirectHandle::from_direct_handle_string(cast::<String, Object, _, _>(source_url));
        }
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        append_eval_origin(isolate, script, builder);
        MaybeDirectHandle::from_maybe_direct_handle(builder.finish(ShouldThrow::ThrowOnError))
    }

    pub unsafe fn get_function_name(info: DirectHandle<Self>) -> DirectHandle<PrimitiveHeapObject> {
        let isolate = Isolate::Current();
        if info.is_wasm() {
            let module_object =
                <DirectHandle<WasmModuleObject>>::with_object(info.get_wasm_instance().module_object(), isolate);
            let func_index = info.get_wasm_function_index();
            let mut name = <DirectHandle<String>>::new();
            if WasmModuleObject::get_function_name_or_null(isolate, module_object, func_index).to_handle(name.p()) {
                return DirectHandle::from_direct_handle(name);
            }
            return DirectHandle::from_handle_null(isolate.factory().null_value());
        }
        if info.is_builtin() {
            let builtin = Builtins::FromInt(cast::<Smi, Union<JSFunction, Smi>, _, TaggedSmi>(info.function()).value());
            return DirectHandle::from_handle_string(
                isolate.factory().new_string_from_ascii_checked(
                    Builtins::NameForStackTrace(isolate, builtin),
                    AllocationType::Young,
                ),
            );
        }
        let function = <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, Union<JSFunction, Smi>, _, Tagged<JSFunction>>(info.function()),
            isolate,
        );
        if function.shared().has_builtin_id() {
            let builtin = function.shared().builtin_id();
            let maybe_known_name = Builtins::NameForStackTrace(isolate, builtin);
            if !maybe_known_name.is_null() {
                // This is for cases where using the builtin's name allows us to print
                // e.g. "String.indexOf", instead of just "indexOf" which is what we
                // would infer below.
                return DirectHandle::from_handle_string(
                    isolate.factory().new_string_from_ascii_checked(maybe_known_name, AllocationType::Young),
                );
            }
        }
        let mut name = JSFunction::get_debug_name(isolate, function, AllowAllocation::new(true));
        if name.length() != 0 {
            return DirectHandle::from_direct_handle(name);
        }
        if info.is_eval() {
            return DirectHandle::from_handle_internalized_string(isolate.factory().eval_string());
        }
        DirectHandle::from_handle_null(isolate.factory().null_value())
    }

    pub unsafe fn get_function_debug_name(info: DirectHandle<Self>) -> DirectHandle<String> {
        let isolate = Isolate::Current();
        if info.is_wasm() {
            return get_wasm_function_debug_name(
                isolate,
                direct_handle_tagged(
                    info.get_wasm_instance().trusted_data(IsolateForSandbox::from_isolate(isolate)),
                    isolate,
                ),
                info.get_wasm_function_index(),
            );
        }
        if info.is_builtin() {
            return cast::<String, PrimitiveHeapObject, _, _>(Self::get_function_name(info));
        }
        let function = <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, Union<JSFunction, Smi>, _, Tagged<JSFunction>>(info.function()),
            isolate,
        );
        let mut name = JSFunction::get_debug_name(isolate, function, AllowAllocation::new(true));
        if name.length() == 0 && info.is_eval() {
            name = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().eval_string());
        }
        name
    }
}

pub unsafe fn infer_method_name_from_fast_object(
    isolate: Ptr<Isolate>,
    receiver: Tagged<JSObject>,
    fun: Tagged<JSFunction>,
    mut name: Tagged<PrimitiveHeapObject>,
) -> Tagged<PrimitiveHeapObject> {
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let map = receiver.map();
    let descriptors = map.instance_descriptors();
    let range = map.iterate_own_descriptors();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let i = begin.deref();
            let key = <Tagged<PrimitiveHeapObject>>::from_tagged(descriptors.get_key(i));
            if is_symbol_heap_object(key.base) {
                break 'next;
            }
            let details = descriptors.get_details(i);
            if details.is_dont_enum() {
                break 'next;
            }
            let value: TaggedObject = if matches!(details.location(), PropertyLocation::Field) {
                let field_index = FieldIndex::for_details(map, details);
                if field_index.is_double() {
                    break 'next;
                }
                receiver.raw_fast_property_at(field_index).base
            } else {
                descriptors.get_strong_value(i)
            };
            if value.ne(fun.base.base) {
                if !is_accessor_pair(value) {
                    break 'next;
                }
                let pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(value);
                if pair.getter().ne(fun.base.base) && pair.setter().ne(fun.base.base) {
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
        begin.inc();
    }
    name
}

pub unsafe fn infer_method_name_from_dictionary_global_dictionary(
    isolate: Ptr<Isolate>,
    dictionary: Tagged<GlobalDictionary>,
    fun: Tagged<JSFunction>,
    mut name: Tagged<PrimitiveHeapObject>,
) -> Tagged<PrimitiveHeapObject> {
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let range = dictionary.iterate_entries();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let i = begin.deref();
            let mut key = TaggedObject::new();
            if !dictionary.to_key_read_only_roots::<{ HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, GlobalDictionaryShape>(roots, i, key.p()) {
                break 'next;
            }
            if is_symbol(key) {
                break 'next;
            }
            let details = dictionary.details_at(i);
            if details.is_dont_enum() {
                break 'next;
            }
            let value = dictionary.value_at(i);
            if value.ne(fun.base.base) {
                if !is_accessor_pair(value) {
                    break 'next;
                }
                let pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(value);
                if pair.getter().ne(fun.base.base) && pair.setter().ne(fun.base.base) {
                    break 'next;
                }
            }
            if name.base.base.ne(key.base) {
                name = if is_undefined(name.base) {
                    cast::<PrimitiveHeapObject, Object, _, Tagged<PrimitiveHeapObject>>(key)
                } else {
                    <Tagged<PrimitiveHeapObject>>::from_tagged_null(roots.null_value())
                };
            }
        }
        begin.inc();
    }
    name
}

pub unsafe fn infer_method_name_from_dictionary_name_dictionary(
    isolate: Ptr<Isolate>,
    dictionary: Tagged<NameDictionary>,
    fun: Tagged<JSFunction>,
    mut name: Tagged<PrimitiveHeapObject>,
) -> Tagged<PrimitiveHeapObject> {
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let range = dictionary.iterate_entries();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let i = begin.deref();
            let mut key = TaggedObject::new();
            if !dictionary.to_key_read_only_roots::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, BaseShape<DirectHandle<Name>>>(roots, i, key.p()) {
                break 'next;
            }
            if is_symbol(key) {
                break 'next;
            }
            let details = dictionary.details_at_name_dictionary(i);
            if details.is_dont_enum() {
                break 'next;
            }
            let value = dictionary.value_at(i);
            if value.ne(fun.base.base) {
                if !is_accessor_pair(value) {
                    break 'next;
                }
                let pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(value);
                if pair.getter().ne(fun.base.base) && pair.setter().ne(fun.base.base) {
                    break 'next;
                }
            }
            if name.base.base.ne(key.base) {
                name = if is_undefined(name.base) {
                    cast::<PrimitiveHeapObject, Object, _, Tagged<PrimitiveHeapObject>>(key)
                } else {
                    <Tagged<PrimitiveHeapObject>>::from_tagged_null(roots.null_value())
                };
            }
        }
        begin.inc();
    }
    name
}

pub unsafe fn infer_method_name(
    isolate: Ptr<Isolate>,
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
        'outer: while !it.is_at_end() {
            'next: {
                let current = it.get_current::<JSPrototype, TaggedUnion<JSPrototype>>();
                if is_wasm_object_heap_object(current.base) {
                    break 'next;
                }
                if !is_js_object_heap_object(current.base) {
                    break 'outer;
                }
                let object = cast::<JSObject, JSPrototype, _, Tagged<JSObject>>(current);
                if is_access_check_needed_heap_object(object.base) {
                    break 'outer;
                }
                if object.has_fast_properties() {
                    name = infer_method_name_from_fast_object(isolate, object, fun, name);
                } else if is_js_global_object_heap_object(object.base) {
                    name = infer_method_name_from_dictionary_global_dictionary(
                        isolate,
                        cast::<JSGlobalObject, JSObject, _, Tagged<JSGlobalObject>>(object)
                            .global_dictionary(ACQUIRE_LOAD),
                        fun,
                        name,
                    );
                } else {
                    name = infer_method_name_from_dictionary_name_dictionary(
                        isolate,
                        object.property_dictionary(),
                        fun,
                        name,
                    );
                }
            }
            it.advance();
        }
    }
    if is_undefined(name.base) {
        return <Tagged<PrimitiveHeapObject>>::from_tagged_null(roots.null_value());
    }
    name
}

impl CallSiteInfo {
    pub unsafe fn get_method_name(info: DirectHandle<Self>) -> DirectHandle<Object, Handle<Object>> {
        let isolate = Isolate::Current();
        let receiver_or_instance =
            DirectHandle::<Object, Handle<Object>>::with_object_object(info.receiver_or_instance().base, isolate);
        if info.is_wasm() {
            return DirectHandle::from_handle_null(isolate.factory().null_value());
        }
        if is_null_or_undefined(receiver_or_instance.deref_object()) {
            return DirectHandle::from_handle_null(isolate.factory().null_value());
        }
        let function = <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, Union<JSFunction, Smi>, _, Tagged<JSFunction>>(info.function()),
            isolate,
        );
        // Class members initializer function is not a method.
        if is_class_initializer_function(function.shared().kind()) {
            return DirectHandle::from_handle_null(isolate.factory().null_value());
        }
        let receiver =
            Object::to_object_object_direct_handle(isolate, receiver_or_instance, Ptr::null()).to_handle_checked();
        let mut name = Handle_2::with_object(function.shared().name(), isolate);
        name = String::flatten_isolate_string_handle(isolate, name, AllocationType::Young);
        // ES2015 gives getters and setters name prefixes which must
        // be stripped to find the property name.
        if name.has_one_byte_prefix(string_view::of(c"get ")) || name.has_one_byte_prefix(string_view::of(c"set ")) {
            name = isolate.factory().new_proper_sub_string(DirectHandle::from_handle(name), 4, name.length());
        } else if name.length() == 0 {
            // The function doesn't have a meaningful "name" property, however
            // the parser does store an inferred name "o.foo" for the common
            // case of `o.foo = function() {...}`, so see if we can derive a
            // property name to guess from that.
            name = handle::<_, Handle_2<String>>(function.shared().inferred_name(), isolate);
            let mut index = name.length() as i32;
            while {
                index = index.wrapping_sub(1);
                index
            } >= 0
            {
                if name.get_with_isolate(index as u32, isolate) == b'.' as u16 {
                    name = isolate.factory().new_proper_sub_string(
                        DirectHandle::from_handle(name),
                        index.wrapping_add(1) as u32,
                        name.length(),
                    );
                    break;
                }
            }
        }
        if name.length() != 0 {
            rt::local!(key = PropertyKey::construct_handle(isolate, cast::<Name, String, _, _>(name)));
            rt::local!(
                it = LookupIterator::construct_with_key(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(receiver),
                    *key,
                    LookupIteratorConfiguration::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR
                )
            );
            if matches!(it.state(), LookupIteratorState::DATA) {
                if LookupIterator::get_data_value(it.raw(), AllowAllocation::new(true))
                    .is_identical_to::<JSFunction>(function)
                {
                    return DirectHandle::from_handle_string(name);
                }
            } else if matches!(it.state(), LookupIteratorState::ACCESSOR) {
                let accessors = LookupIterator::get_accessors(it.raw());
                if is_accessor_pair(accessors.deref_object()) {
                    let pair = cast::<AccessorPair, Object, _, DirectHandle<AccessorPair>>(accessors);
                    if pair.getter().eq(function.deref().base.base) || pair.setter().eq(function.deref().base.base) {
                        return DirectHandle::from_handle_string(name);
                    }
                }
            }
        }
        DirectHandle::<Object, Handle<Object>>::from_direct_handle_primitive_heap_object(direct_handle_tagged(
            infer_method_name(isolate, receiver.deref(), function.deref()),
            isolate,
        ))
    }

    pub unsafe fn get_type_name(info: DirectHandle<Self>) -> DirectHandle<Object, Handle<Object>> {
        let isolate = Isolate::Current();
        if !info.is_method_call() {
            return DirectHandle::from_handle_null(isolate.factory().null_value());
        }
        let receiver = Object::to_object_js_any_direct_handle(
            isolate,
            direct_handle_tagged(info.receiver_or_instance(), isolate),
            Ptr::null(),
        )
        .to_handle_checked();
        if is_js_proxy_heap_object(receiver.deref().base) {
            return DirectHandle::from_handle_internalized_string(isolate.factory().proxy_string());
        }
        if is_js_function_heap_object(receiver.deref().base) {
            let function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(receiver);
            let class_name = JSFunction::get_debug_name(isolate, function, AllowAllocation::new(true));
            if class_name.length() != 0 {
                return DirectHandle::from_direct_handle(class_name);
            }
        }
        DirectHandle::from_direct_handle(JSReceiver::get_constructor_name(isolate, receiver))
    }

    /// These methods are only valid for Wasm frames.
    // DCHECK(is_wasm());
    pub unsafe fn get_wasm_function_index(&self) -> u32 {
        Smi::to_int(TaggedObject::from_tagged_impl(
            cast::<Smi, Union<JSFunction, Smi>, _, TaggedSmi>(self.function()).base,
        )) as u32
    }

    // DCHECK(is_wasm());
    pub unsafe fn get_wasm_instance(&self) -> Tagged<WasmInstanceObject> {
        cast::<WasmInstanceObject, JSAny, _, _>(self.receiver_or_instance())
    }

    pub unsafe fn get_wasm_module_name(info: DirectHandle<Self>) -> DirectHandle<Object, Handle<Object>> {
        let isolate = Isolate::Current();
        if info.is_wasm() {
            let mut name = <DirectHandle<String>>::new();
            let module_object = direct_handle_tagged::<WasmModuleObject, _, Handle_2<WasmModuleObject>>(
                info.get_wasm_instance().module_object(),
                isolate,
            );
            if WasmModuleObject::get_module_name_or_null(isolate, module_object).to_handle(name.p()) {
                return DirectHandle::from_direct_handle(name);
            }
        }
        DirectHandle::from_handle_null(isolate.factory().null_value())
    }

    /// Returns the 0-based source position, which is the offset into the Script in
    /// case of JavaScript, and the wire byte offset in the module in case of Wasm.
    /// In case of async promise combinator frames, this returns the index of the
    /// promise.
    pub unsafe fn get_source_position(info: DirectHandle<Self>) -> i32 {
        let flags = info.flags();
        if flags.is_source_position_computed() {
            return info.code_offset_or_source_position();
        }
        // DCHECK(!info->is_promise_all());
        // DCHECK(!info->is_promise_all_settled());
        // DCHECK(!info->is_promise_any());
        let source_position = Self::compute_source_position(info, info.code_offset_or_source_position());
        info.set_code_offset_or_source_position(source_position, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        info.set_flags(flags.with_is_source_position_computed(true));
        source_position
    }

    /// Attempts to fill the |location| based on the |info|, and avoids
    /// triggering source position table building for JavaScript frames.
    pub unsafe fn compute_location(info: DirectHandle<Self>, location: Ptr<MessageLocation>) -> bool {
        let isolate = Isolate::Current();
        if info.is_wasm() {
            let pos = Self::get_source_position(info);
            let script = Handle_2::with_object(info.get_wasm_instance().module_object().script(), isolate);
            {
                rt::local!(t = MessageLocation::construct_with_script(script, pos, pos.wrapping_add(1)));
                *location.m() = *t;
            }
            return true;
        }
        if info.is_builtin() {
            return false;
        }
        let shared = Handle_2::with_object(info.get_shared_function_info(), isolate);
        if !shared.is_subject_to_debugging() {
            return false;
        }
        let script = Handle_2::with_object(cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()), isolate);
        if is_undefined(script.source().base) {
            return false;
        }
        if info.flags().is_source_position_computed()
            || (shared.has_bytecode_array() && shared.get_bytecode_array_isolate(isolate).has_source_position_table())
        {
            let pos = Self::get_source_position(info);
            rt::local!(
                t = MessageLocation::construct_with_script_and_shared_and_start_pos(
                    script,
                    pos,
                    pos.wrapping_add(1),
                    shared
                )
            );
            *location.m() = *t;
        } else {
            let code_offset = info.code_offset_or_source_position();
            rt::local!(t = MessageLocation::construct_with_script_and_shared(script, shared, code_offset));
            *location.m() = *t;
        }
        true
    }

    pub unsafe fn compute_source_position(info: DirectHandle<Self>, offset: i32) -> i32 {
        let isolate = Isolate::Current();
        if info.is_wasm() {
            let module = info.get_wasm_instance().trusted_data(IsolateForSandbox::from_isolate(isolate)).module();
            let func_index = info.get_wasm_function_index();
            return get_source_position(module, func_index, offset as u32);
        }
        if info.is_builtin() {
            return 0;
        }
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(info.get_shared_function_info(), isolate);
        SharedFunctionInfo::ensure_source_positions_available(isolate, shared);
        let code = info.code_object(IsolateForSandbox::from_isolate(isolate));
        rt::dcheck!(is_code_heap_object(code) || is_bytecode_array_heap_object(code));
        cast::<AbstractCode, HeapObject, _, Tagged<AbstractCode>>(code).source_position(isolate, offset)
    }

    pub unsafe fn get_script(&self) -> optional_3<Tagged<Script>> {
        if self.is_wasm() {
            return optional_3::from_value(
                self.get_wasm_instance()
                    .trusted_data(IsolateForSandbox::from_isolate(Isolate::Current()))
                    .module_object()
                    .script(),
            );
        }
        if self.is_builtin() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let script = TaggedObject::from_tagged_impl(self.get_shared_function_info().script().base);
        if is_script(script) {
            return optional_3::from_value(cast::<Script, Object, _, Tagged<Script>>(script));
        }
        optional_3::from_nullopt_t(NULLOPT)
    }

    // DCHECK(!is_wasm());
    // DCHECK(!is_builtin());
    pub unsafe fn get_shared_function_info(&self) -> Tagged<SharedFunctionInfo> {
        cast::<JSFunction, Union<JSFunction, Smi>, _, Tagged<JSFunction>>(self.function()).shared()
    }

    /// Returns the script ID if one is attached,
    /// Message::NO_SCRIPT_ID_INFO otherwise.
    pub unsafe fn get_script_with_isolate(
        isolate: Ptr<Isolate>,
        info: DirectHandle<Self>,
    ) -> MaybeDirectHandle<Script> {
        let script = info.get_script();
        if script.to_bool() {
            return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Script, _, Handle_2<Script>>(
                *script.deref_mut_2(),
                isolate,
            ));
        }
        MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE)
    }
}

pub unsafe fn is_non_empty_string(object: DirectHandle<Object, Handle<Object>>) -> bool {
    is_string(object.deref_object()) && cast::<String, Object, _, Tagged<String>>(object.deref_object()).length() > 0
}

pub unsafe fn append_file_location(
    isolate: Ptr<Isolate>,
    frame: DirectHandle<CallSiteInfo>,
    builder: Ptr<IncrementalStringBuilder>,
) {
    let script_name_or_source_url =
        DirectHandle::<Object, Handle<Object>>::with_object_object(frame.get_script_name_or_source_url(), isolate);
    if !is_string(script_name_or_source_url.deref_object()) && frame.is_eval() {
        let script = CallSiteInfo::get_script_with_isolate(isolate, frame).to_handle_checked();
        // DCHECK(script->has_eval_origin());
        append_eval_origin(isolate, script, builder);
        // Expecting source position to follow.
        builder.append_c_string_literal::<3, 3>(Ptr::new(rt::literal(b", \0")));
    }
    if is_non_empty_string(script_name_or_source_url) {
        builder.append_string_string(cast::<String, Object, _, _>(script_name_or_source_url));
    } else {
        // Source code does not originate from a file and is not native, but we
        // can still get the source position inside the source string, e.g. in
        // an eval string.
        builder.append_c_string_literal::<12, 12>(Ptr::new(rt::literal(b"<anonymous>\0")));
    }
    let line_number = CallSiteInfo::get_line_number(frame);
    if line_number != Message::NO_LINE_NUMBER_INFO {
        builder.append_character(b':');
        builder.append_int(line_number);
        let column_number = CallSiteInfo::get_column_number(frame);
        if column_number != Message::NO_COLUMN_INFO {
            builder.append_character(b':');
            builder.append_int(column_number);
        }
    }
}

/// Returns true iff
/// 1. the subject ends with '.' + pattern or ' ' + pattern, or
/// 2. subject == pattern.
pub unsafe fn string_ends_with_method_name(
    isolate: Ptr<Isolate>,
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
    let mut pattern_index = pattern_reader.length().wrapping_sub(1) as i32;
    let mut subject_index = subject_reader.length().wrapping_sub(1) as i32;
    // Iterate over len + 1.
    let mut i: u32 = 0;
    while i <= pattern_reader.length() {
        if subject_index < 0 {
            return false;
        }
        let subject_char = subject_reader.get(subject_index as u32);
        if i == pattern_reader.length() {
            if subject_char != b'.' as u32 && subject_char != b' ' as u32 {
                return false;
            }
        } else if subject_char != pattern_reader.get(pattern_index as u32) {
            return false;
        }
        pattern_index = pattern_index.wrapping_sub(1);
        subject_index -= 1;
        i = i.wrapping_add(1);
    }
    true
}

pub unsafe fn append_method_call(
    isolate: Ptr<Isolate>,
    frame: DirectHandle<CallSiteInfo>,
    builder: Ptr<IncrementalStringBuilder>,
) {
    let type_name = CallSiteInfo::get_type_name(frame);
    let method_name = CallSiteInfo::get_method_name(frame);
    let function_name = DirectHandle::<Object, Handle<Object>>::from_direct_handle_primitive_heap_object(
        CallSiteInfo::get_function_name(frame),
    );
    if is_non_empty_string(function_name) {
        let function_string = cast::<String, Object, _, DirectHandle<String>>(function_name);
        if is_non_empty_string(type_name) {
            let type_string = cast::<String, Object, _, DirectHandle<String>>(type_name);
            if String::is_identifier(isolate, function_string)
                && !String::equals_isolate(isolate, function_string, type_string)
            {
                builder.append_string_string(type_string);
                builder.append_character(b'.');
            }
        }
        builder.append_string_string(function_string);
        if is_non_empty_string(method_name) {
            let method_string = cast::<String, Object, _, DirectHandle<String>>(method_name);
            if !string_ends_with_method_name(isolate, function_string, method_string) {
                builder.append_c_string_literal::<6, 6>(Ptr::new(rt::literal(b" [as \0")));
                builder.append_string_string(method_string);
                builder.append_character(b']');
            }
        }
    } else {
        if is_non_empty_string(type_name) {
            builder.append_string_string(cast::<String, Object, _, _>(type_name));
            builder.append_character(b'.');
        }
        if is_non_empty_string(method_name) {
            builder.append_string_string(cast::<String, Object, _, _>(method_name));
        } else {
            builder.append_c_string_literal::<12, 12>(Ptr::new(rt::literal(b"<anonymous>\0")));
        }
    }
}

pub unsafe fn serialize_js_stack_frame(
    isolate: Ptr<Isolate>,
    frame: DirectHandle<CallSiteInfo>,
    builder: Ptr<IncrementalStringBuilder>,
) {
    let function_name = DirectHandle::<Object, Handle<Object>>::from_direct_handle_primitive_heap_object(
        CallSiteInfo::get_function_name(frame),
    );
    if frame.is_async() {
        builder.append_c_string_literal::<7, 7>(Ptr::new(rt::literal(b"async \0")));
        if frame.is_promise_all() || frame.is_promise_any() || frame.is_promise_all_settled() {
            if is_non_empty_string(function_name) {
                builder.append_c_string_literal::<9, 9>(Ptr::new(rt::literal(b"Promise.\0")));
                builder.append_string_string(cast::<String, Object, _, _>(function_name));
            } else {
                builder.append_c_string_literal::<12, 12>(Ptr::new(rt::literal(b"<anonymous>\0")));
            }
            builder.append_c_string_literal::<9, 9>(Ptr::new(rt::literal(b" (index \0")));
            builder.append_int(CallSiteInfo::get_source_position(frame));
            builder.append_character(b')');
            return;
        }
    }
    if frame.is_method_call() {
        append_method_call(isolate, frame, builder);
    } else if frame.is_constructor() {
        builder.append_c_string_literal::<5, 5>(Ptr::new(rt::literal(b"new \0")));
        if is_non_empty_string(function_name) {
            builder.append_string_string(cast::<String, Object, _, _>(function_name));
        } else {
            builder.append_c_string_literal::<12, 12>(Ptr::new(rt::literal(b"<anonymous>\0")));
        }
    } else if is_non_empty_string(function_name) {
        builder.append_string_string(cast::<String, Object, _, _>(function_name));
    } else {
        append_file_location(isolate, frame, builder);
        return;
    }
    builder.append_c_string_literal::<3, 3>(Ptr::new(rt::literal(b" (\0")));
    append_file_location(isolate, frame, builder);
    builder.append_character(b')');
}

pub unsafe fn serialize_wasm_stack_frame(
    isolate: Ptr<Isolate>,
    frame: DirectHandle<CallSiteInfo>,
    builder: Ptr<IncrementalStringBuilder>,
) {
    let module_name = CallSiteInfo::get_wasm_module_name(frame);
    let function_name = DirectHandle::<Object, Handle<Object>>::from_direct_handle_primitive_heap_object(
        CallSiteInfo::get_function_name(frame),
    );
    let has_name = !is_null_object(module_name.deref_object()) || !is_null_object(function_name.deref_object());
    if has_name {
        if is_null_object(module_name.deref_object()) {
            builder.append_string_string(cast::<String, Object, _, _>(function_name));
        } else {
            builder.append_string_string(cast::<String, Object, _, _>(module_name));
            if !is_null_object(function_name.deref_object()) {
                builder.append_character(b'.');
                builder.append_string_string(cast::<String, Object, _, _>(function_name));
            }
        }
        builder.append_c_string_literal::<3, 3>(Ptr::new(rt::literal(b" (\0")));
    }
    let url =
        DirectHandle::<Object, Handle<Object>>::with_object_object(frame.get_script_name_or_source_url(), isolate);
    if is_non_empty_string(url) {
        builder.append_string_string(cast::<String, Object, _, _>(url));
    } else {
        builder.append_c_string_literal::<12, 12>(Ptr::new(rt::literal(b"<anonymous>\0")));
    }
    builder.append_character(b':');
    let wasm_func_index = frame.get_wasm_function_index() as i32;
    builder.append_c_string_literal::<15, 15>(Ptr::new(rt::literal(b"wasm-function[\0")));
    builder.append_int(wasm_func_index);
    builder.append_c_string_literal::<3, 3>(Ptr::new(rt::literal(b"]:\0")));
    rt::local!(buffer, [i8; 16]);
    snprintf(
        span::from_value(array_vector(buffer)),
        c"0x%x".p(),
        rt::va!(CallSiteInfo::get_column_number(frame).wrapping_sub(1)),
    );
    builder.append_c_string(buffer.cast());
    if has_name {
        builder.append_character(b')');
    }
}

pub unsafe fn serialize_builtin_stack_frame(
    isolate: Ptr<Isolate>,
    frame: DirectHandle<CallSiteInfo>,
    builder: Ptr<IncrementalStringBuilder>,
) {
    builder.append_string_string(cast::<String, PrimitiveHeapObject, _, _>(CallSiteInfo::get_function_name(frame)));
    builder.append_c_string_literal::<15, 15>(Ptr::new(rt::literal(b" (<anonymous>)\0")));
}

pub unsafe fn serialize_call_site_info(
    isolate: Ptr<Isolate>,
    frame: DirectHandle<CallSiteInfo>,
    builder: Ptr<IncrementalStringBuilder>,
) {
    if frame.is_wasm() {
        serialize_wasm_stack_frame(isolate, frame, builder);
        return;
    }
    if frame.is_builtin() {
        serialize_builtin_stack_frame(isolate, frame, builder);
        return;
    }
    serialize_js_stack_frame(isolate, frame, builder);
}

pub unsafe fn serialize_call_site_info_should_throw(
    isolate: Ptr<Isolate>,
    frame: DirectHandle<CallSiteInfo>,
    should_throw: ShouldThrow,
) -> MaybeDirectHandle<String> {
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    serialize_call_site_info(isolate, frame, builder);
    builder.finish(should_throw)
}
