// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-stub-assembler-inl.h, src/codegen/code-stub-assembler.cc, src/codegen/code-stub-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, SMI_SHIFT_SIZE, SMI_TAG_SIZE};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_2, function_34};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::lib::utility::swap_mut;
use crate::opaque::{DestroySourceTag, IsKnownTaggedPointerTag, LoopUnrollingModeTag};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::macros::implicit_cast;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_constructor_gen::ConstructorBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1091_VALUE, SOURCE_LOCATION_IMPL_1155_VALUE, SOURCE_LOCATION_IMPL_1192_VALUE,
    SOURCE_LOCATION_IMPL_1270_VALUE, SOURCE_LOCATION_IMPL_1286_VALUE, SOURCE_LOCATION_IMPL_1342_VALUE,
    SOURCE_LOCATION_IMPL_1344_VALUE, SOURCE_LOCATION_IMPL_1394_VALUE, SOURCE_LOCATION_IMPL_1449_VALUE,
    SOURCE_LOCATION_IMPL_1450_VALUE, SOURCE_LOCATION_IMPL_1467_VALUE, SOURCE_LOCATION_IMPL_1495_VALUE,
    SOURCE_LOCATION_IMPL_1551_VALUE, SOURCE_LOCATION_IMPL_1562_VALUE, SOURCE_LOCATION_IMPL_1614_VALUE,
    SOURCE_LOCATION_IMPL_1634_VALUE, SOURCE_LOCATION_IMPL_1644_VALUE, SOURCE_LOCATION_IMPL_1673_VALUE,
    SOURCE_LOCATION_IMPL_1733_VALUE, SOURCE_LOCATION_IMPL_174_VALUE, SOURCE_LOCATION_IMPL_175_VALUE,
    SOURCE_LOCATION_IMPL_1771_VALUE, SOURCE_LOCATION_IMPL_1784_VALUE, SOURCE_LOCATION_IMPL_191_VALUE,
    SOURCE_LOCATION_IMPL_1931_VALUE, SOURCE_LOCATION_IMPL_1950_VALUE, SOURCE_LOCATION_IMPL_201_VALUE,
    SOURCE_LOCATION_IMPL_205_VALUE, SOURCE_LOCATION_IMPL_213_VALUE, SOURCE_LOCATION_IMPL_218_VALUE,
    SOURCE_LOCATION_IMPL_251_VALUE, SOURCE_LOCATION_IMPL_302_VALUE, SOURCE_LOCATION_IMPL_318_VALUE,
    SOURCE_LOCATION_IMPL_323_VALUE, SOURCE_LOCATION_IMPL_412_VALUE, SOURCE_LOCATION_IMPL_436_VALUE,
    SOURCE_LOCATION_IMPL_446_VALUE, SOURCE_LOCATION_IMPL_590_VALUE, SOURCE_LOCATION_IMPL_596_VALUE,
    SOURCE_LOCATION_IMPL_638_VALUE, SOURCE_LOCATION_IMPL_732_VALUE, SOURCE_LOCATION_IMPL_73_VALUE,
    SOURCE_LOCATION_IMPL_768_VALUE, SOURCE_LOCATION_IMPL_93_VALUE, SOURCE_LOCATION_IMPL_942_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    MACHINE_REPRESENTATION_OF_VALUE, MACHINE_TYPE_OF_VALUE, MACHINE_TYPE_OF_VALUE_2, MACHINE_TYPE_OF_VALUE_3,
    PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY, PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_UNION_2,
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T,
};
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, BuildFastArrayForEachClosure, CodeStubAssembler, CodeStubAssemblerReference,
    FastCloneJSObjectClosure, FeedbackValues, ForEachDirection, HoleConversionMode, IndexAdvanceMode,
    extract_fixed_array_flag,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    BoolT, CppHeapPointerHandleT, CppHeapPointerT, ExternalPointerHandleT, ExternalPointerT, Float32T, Float64T,
    Int16T, Int32T, Int64T, Int8T, IntPtrT, IntegralT, JSDispatchHandleT, MACHINE_REPRESENTATION_OF_VALUE_3,
    MachineRepresentationOf, MachineTypeOf, MachineTypeOfHeapObject, MachineTypeOfObject, MachineTypeOfSmi,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, RawPtrT, SandboxedPtrT, TNode, TNodeBigInt, TNodeFixedArrayBase,
    TrustedPointerHandleT, Uint16T, Uint32T, Uint64T, Uint8T, UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::{
    BinaryOperationFeedbackType, BranchHint, ConvertReceiverMode, DOUBLE_SIZE, GotoHint, TAGGED_SIZE,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerExceptionHandlerLabel, CodeAssemblerLabel,
    CodeAssemblerLabelType, CodeAssemblerVariable, MessageWithSourceLocation, ScopedExceptionHandler,
    TypedCodeAssemblerVariable, cast, cast_3, needs_bounds_check,
};
use crate::src::copies::base::logging::cmp_le_impl_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::api_callbacks::{AccessCheckInfo, InterceptorInfo};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeWrapper;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext, ScriptContextTable};
use crate::src::objects::debug_objects::{BreakPoint, CoverageInfo, StackTraceInfo};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{NEXT_ENUMERATION_INDEX_INDEX, NameDictionary};
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_shift_size, is_typed_array_elements_kind};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackVector};
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, TaggedArrayBase, TrustedFixedArray, WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_table::{ENTRY_KEY_INDEX, HashTableBase, NameToIndexHashTable, ObjectHashTable};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{AsyncGeneratorRequest, JSGeneratorObject};
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::RegExpDataWrapper;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, WeakCell};
use crate::src::objects::literal_objects::{ObjectBoilerplateDescription, PrototypeSharedClosureInfo};
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::map::Map;
use crate::src::objects::module::{JSModuleNamespace, Module};
use crate::src::objects::name::{HashFieldType, Name, Symbol};
use crate::src::objects::objects::{Object, ObjectConversion, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, Null, Oddball, Undefined};
use crate::src::objects::ordered_hash_table::{
    INITIAL_CAPACITY, LOAD_FACTOR, NOT_FOUND, OrderedHashMap, OrderedHashSet, OrderedHashTable, OrderedNameDictionary,
};
use crate::src::objects::promise::{PromiseCapability, PromiseReaction};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyKind, PropertyLocation};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{PreparseData, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::templates::{FunctionTemplateInfo, FunctionTemplateRareData, ObjectTemplateInfo};
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::turbofan_types::TurbofanType;
use crate::src::objects::union::{
    JSAny, JSCallable, JSObjectOrUndefined, JSPrototype, MaybeObject, Number, Union, Union3, Union4,
    UnionHeapNumberFixedArray, UnionHeapNumberFunctionTemplateInfo, UnionHeapObject, UnionJSObject,
    UnionJSProxyUndefined, UnionJSReceiverSmi, UnionJSReceiverSourceTextModule, UnionJSReceiverString,
};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::wasm::wasm_objects::{
    WasmCustomMap, WasmCustomMapWrapper, WasmFuncRef, WasmModuleObject, WasmStackObject, WasmStruct,
};
use crate::src::zone::zone_containers::CodeAssemblerVariableList;
use rt::offset_of;

impl CodeStubAssembler {
    #[inline]
    pub unsafe fn construct_with_target_context(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        new_target: TNode<JSReceiver>,
    ) -> TNode<JSReceiver> {
        <CodeAssemblerCheckedNode<JSAny, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<JSAny>(
            this as *mut CodeAssembler,
            CodeAssembler::construct_js_js_any(
                this as *mut CodeAssembler,
                builtin::Construct,
                context,
                TNode::<Object>::from_t_node_js_receiver(target),
                TNode::<JSAny>::from_t_node_js_receiver(new_target),
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn construct_with_target_js_any_js_any(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        new_target: TNode<JSReceiver>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
        args_3: TNode<JSAny>,
    ) -> TNode<JSReceiver> {
        <CodeAssemblerCheckedNode<JSAny, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<JSAny>(
            this as *mut CodeAssembler,
            CodeAssembler::construct_js_builtin(
                this as *mut CodeAssembler,
                builtin::Construct,
                context,
                TNode::<Object>::from_t_node_js_receiver(target),
                TNode::<JSAny>::from_t_node_js_receiver(new_target),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_2)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_3)),
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn construct_with_target_js_any_context(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        new_target: TNode<JSReceiver>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
    ) -> TNode<JSReceiver> {
        <CodeAssemblerCheckedNode<JSAny, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<JSAny>(
            this as *mut CodeAssembler,
            CodeAssembler::construct_js_context(
                this as *mut CodeAssembler,
                builtin::Construct,
                context,
                TNode::<Object>::from_t_node_js_receiver(target),
                TNode::<JSAny>::from_t_node_js_receiver(new_target),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_2)),
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn construct_context_2(
        this: *mut Self,
        context: TNode<Context>,
        new_target: TNode<JSReceiver>,
    ) -> TNode<JSReceiver> {
        Self::construct_with_target_context(this, context, new_target, new_target)
    }

    #[inline]
    pub unsafe fn construct_context_js_any(
        this: *mut Self,
        context: TNode<Context>,
        new_target: TNode<JSReceiver>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
        args_3: TNode<JSAny>,
    ) -> TNode<JSReceiver> {
        Self::construct_with_target_js_any_js_any(this, context, new_target, new_target, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn construct_context_context(
        this: *mut Self,
        context: TNode<Context>,
        new_target: TNode<JSReceiver>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
    ) -> TNode<JSReceiver> {
        Self::construct_with_target_js_any_context(this, context, new_target, new_target, args, args_2)
    }

    /// Check if lower_limit <= value <= higher_limit.
    #[inline]
    pub unsafe fn is_in_range_u32(
        this: *mut Self,
        value: TNode<Word32T>,
        lower_limit: u32,
        higher_limit: u32,
    ) -> TNode<BoolT> {
        if lower_limit == 0 {
            return CodeAssembler::uint32_less_than_or_equal(
                this as *mut CodeAssembler,
                value,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    this as *mut CodeAssembler,
                    higher_limit as i32,
                )),
            );
        }
        CodeAssembler::uint32_less_than_or_equal(
            this as *mut CodeAssembler,
            CodeAssembler::int32_sub_word32_t(
                this as *mut CodeAssembler,
                value,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    this as *mut CodeAssembler,
                    lower_limit as i32,
                )),
            ),
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                this as *mut CodeAssembler,
                higher_limit.wrapping_sub(lower_limit) as i32,
            )),
        )
    }

    #[inline]
    pub unsafe fn is_in_range_elements_kind(
        this: *mut Self,
        value: TNode<Word32T>,
        lower_limit: ElementsKind,
        higher_limit: ElementsKind,
    ) -> TNode<BoolT> {
        if matches!(lower_limit, ElementsKind::PACKED_SMI_ELEMENTS) {
            return CodeAssembler::uint32_less_than_or_equal(
                this as *mut CodeAssembler,
                value,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    this as *mut CodeAssembler,
                    higher_limit as i32,
                )),
            );
        }
        CodeAssembler::uint32_less_than_or_equal(
            this as *mut CodeAssembler,
            CodeAssembler::int32_sub_word32_t(
                this as *mut CodeAssembler,
                value,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    this as *mut CodeAssembler,
                    lower_limit as i32,
                )),
            ),
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                this as *mut CodeAssembler,
                higher_limit as i32 - lower_limit as i32,
            )),
        )
    }

    #[inline]
    pub unsafe fn is_in_range_instance_type(
        this: *mut Self,
        value: TNode<Word32T>,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
    ) -> TNode<BoolT> {
        if lower_limit == 0 {
            return CodeAssembler::uint32_less_than_or_equal(
                this as *mut CodeAssembler,
                value,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    this as *mut CodeAssembler,
                    higher_limit as i32,
                )),
            );
        }
        CodeAssembler::uint32_less_than_or_equal(
            this as *mut CodeAssembler,
            CodeAssembler::int32_sub_word32_t(
                this as *mut CodeAssembler,
                value,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    this as *mut CodeAssembler,
                    lower_limit as i32,
                )),
            ),
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                this as *mut CodeAssembler,
                higher_limit as i32 - lower_limit as i32,
            )),
        )
    }

    #[inline]
    pub unsafe fn bind_code_assembler_exception_handler_label(
        this: *mut Self,
        label: *mut CodeAssemblerExceptionHandlerLabel,
        phis: *mut TNode<JSAny>,
    ) {
        CodeAssembler::bind_code_assembler_exception_handler_label(this as *mut CodeAssembler, label, phis);
    }

    #[inline]
    pub unsafe fn load_protected_pointer_field_heap_object(
        this: *mut Self,
        object: TNode<TrustedObject>,
        offset: i32,
    ) -> TNode<HeapObject> {
        <CodeAssemblerCheckedNode<Object, false>>::to_heap_object_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_protected_pointer_from_object(
                this as *mut CodeAssembler,
                TNode::<Object>::from_t_node_trusted_object(object),
                CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    offset.wrapping_sub(HEAP_OBJECT_TAG) as isize,
                ),
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_buffer_data_int_ptr_t(this: *mut Self, buffer: TNode<RawPtrT>, offset: i32) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_cast::<IntPtrT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_machine_type_with_offset(
                this as *mut CodeAssembler,
                MachineTypeOf::<IntPtrT>::VALUE,
                buffer.to_node_ptr(),
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset as isize).to_node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn load_buffer_data_raw_ptr_t(this: *mut Self, buffer: TNode<RawPtrT>, offset: i32) -> TNode<RawPtrT> {
        CodeAssembler::unchecked_cast::<RawPtrT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_machine_type_with_offset(
                this as *mut CodeAssembler,
                MachineTypeOf::<RawPtrT>::VALUE,
                buffer.to_node_ptr(),
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset as isize).to_node_ptr(),
            ),
        )
    }

    /// Load a field from an object on the heap.
    #[inline]
    pub unsafe fn load_object_field_as_async_generator_request(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<AsyncGeneratorRequest> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_async_generator_request_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_context(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<Context> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_context_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_descriptor_array(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<DescriptorArray> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_descriptor_array_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_enum_cache(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<EnumCache> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_enum_cache_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_feedback_cell(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<FeedbackCell> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_feedback_cell_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_fixed_array(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<FixedArray> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_fixed_array_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_fixed_array_base(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<FixedArrayBase> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_fixed_array_base_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_float64_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<Float64T> {
        let machine_type = MachineTypeOf::<Float64T>::VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load an untagged field.
        CodeAssembler::unchecked_cast::<Float64T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_as_heap_object(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<HeapObject> {
        let machine_type = MachineTypeOfHeapObject::VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_heap_object_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_int16_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<Int16T> {
        let machine_type = MachineTypeOf::<Int16T>::VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load an untagged field.
        CodeAssembler::unchecked_cast::<Int16T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_as_int32_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<Int32T> {
        let machine_type = MachineTypeOf::<Int32T>::VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load an untagged field.
        CodeAssembler::unchecked_cast::<Int32T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_as_int8_t(this: *mut Self, object: TNode<HeapObject>, offset: i32) -> TNode<Int8T> {
        let machine_type = MachineTypeOf::<Int8T>::VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load an untagged field.
        CodeAssembler::unchecked_cast::<Int8T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_as_js_array_buffer(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<JSArrayBuffer> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_js_array_buffer_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_js_dispatch_handle_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<JSDispatchHandleT> {
        let machine_type = MachineTypeOf::<JSDispatchHandleT>::VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load an untagged field.
        CodeAssembler::unchecked_cast::<JSDispatchHandleT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_as_js_function(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<JSFunction> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_js_function_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_js_promise(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<JSPromise> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_js_promise_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_js_receiver(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<JSReceiver> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_js_receiver_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_map(this: *mut Self, object: TNode<HeapObject>, offset: i32) -> TNode<Map> {
        let mut machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        // If this is potentially loading a map, we need to check the offset.
        if offset as usize == offset_of!(HeapObject, map) {
            machine_type = MachineType::MapInHeader();
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_map_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_module(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<Module> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_module_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_native_context(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<NativeContext> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_native_context_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_object(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<Object> {
        let machine_type = MachineTypeOfObject::VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_object_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_object_hash_table(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<ObjectHashTable> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_object_hash_table_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_ordered_hash_map(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<OrderedHashMap> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_ordered_hash_map_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_ordered_hash_set(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<OrderedHashSet> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_ordered_hash_set_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_raw_ptr_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<RawPtrT> {
        let machine_type = MachineTypeOf::<RawPtrT>::VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load an untagged field.
        CodeAssembler::unchecked_cast::<RawPtrT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_as_shared_function_info(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<SharedFunctionInfo> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_shared_function_info_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_smi(this: *mut Self, object: TNode<HeapObject>, offset: i32) -> TNode<Smi> {
        let machine_type = MachineTypeOfSmi::VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_smi_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_string(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<String> {
        let machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_string_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_trusted_pointer_handle_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<TrustedPointerHandleT> {
        let machine_type = MachineTypeOf::<TrustedPointerHandleT>::VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load an untagged field.
        CodeAssembler::unchecked_cast::<TrustedPointerHandleT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_as_uint16_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<Uint16T> {
        let machine_type = MachineTypeOf::<Uint16T>::VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load an untagged field.
        CodeAssembler::unchecked_cast::<Uint16T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_as_uint32_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<Uint32T> {
        let machine_type = MachineTypeOf::<Uint32T>::VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load an untagged field.
        CodeAssembler::unchecked_cast::<Uint32T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_as_uint64_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<Uint64T> {
        let machine_type = MachineTypeOf::<Uint64T>::VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load an untagged field.
        CodeAssembler::unchecked_cast::<Uint64T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_as_uint8_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<Uint8T> {
        let machine_type = MachineTypeOf::<Uint8T>::VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load an untagged field.
        CodeAssembler::unchecked_cast::<Uint8T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_as_uint_ptr_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<UintPtrT> {
        let machine_type = MachineTypeOf::<UintPtrT>::VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load an untagged field.
        CodeAssembler::unchecked_cast::<UintPtrT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_as_js_prototype(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<JSPrototype> {
        let machine_type = MACHINE_TYPE_OF_VALUE_2;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_js_prototype_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_as_number(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<Number> {
        let machine_type = MACHINE_TYPE_OF_VALUE_3;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        <CodeAssemblerCheckedNode<Object, false>>::to_number_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_heap_object(object),
                raw_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_object_field_int_ptr_t_as_cpp_heap_pointer_handle_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: TNode<IntPtrT>,
    ) -> TNode<CppHeapPointerHandleT> {
        CodeAssembler::unchecked_cast::<CppHeapPointerHandleT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<CppHeapPointerHandleT>::VALUE,
                TNode::<Object>::from_t_node_heap_object(object),
                CodeAssembler::int_ptr_sub(
                    this as *mut CodeAssembler,
                    offset,
                    CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_int_ptr_t_as_external_pointer_handle_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: TNode<IntPtrT>,
    ) -> TNode<ExternalPointerHandleT> {
        CodeAssembler::unchecked_cast::<ExternalPointerHandleT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<ExternalPointerHandleT>::VALUE,
                TNode::<Object>::from_t_node_heap_object(object),
                CodeAssembler::int_ptr_sub(
                    this as *mut CodeAssembler,
                    offset,
                    CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_int_ptr_t_as_float64_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: TNode<IntPtrT>,
    ) -> TNode<Float64T> {
        CodeAssembler::unchecked_cast::<Float64T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<Float64T>::VALUE,
                TNode::<Object>::from_t_node_heap_object(object),
                CodeAssembler::int_ptr_sub(
                    this as *mut CodeAssembler,
                    offset,
                    CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_int_ptr_t_as_int32_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: TNode<IntPtrT>,
    ) -> TNode<Int32T> {
        CodeAssembler::unchecked_cast::<Int32T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<Int32T>::VALUE,
                TNode::<Object>::from_t_node_heap_object(object),
                CodeAssembler::int_ptr_sub(
                    this as *mut CodeAssembler,
                    offset,
                    CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_int_ptr_t_as_sandboxed_ptr_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: TNode<IntPtrT>,
    ) -> TNode<SandboxedPtrT> {
        CodeAssembler::unchecked_cast::<SandboxedPtrT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<SandboxedPtrT>::VALUE,
                TNode::<Object>::from_t_node_heap_object(object),
                CodeAssembler::int_ptr_sub(
                    this as *mut CodeAssembler,
                    offset,
                    CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_int_ptr_t_as_uint32_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: TNode<IntPtrT>,
    ) -> TNode<Uint32T> {
        CodeAssembler::unchecked_cast::<Uint32T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<Uint32T>::VALUE,
                TNode::<Object>::from_t_node_heap_object(object),
                CodeAssembler::int_ptr_sub(
                    this as *mut CodeAssembler,
                    offset,
                    CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_int_ptr_t_as_uint64_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: TNode<IntPtrT>,
    ) -> TNode<Uint64T> {
        CodeAssembler::unchecked_cast::<Uint64T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<Uint64T>::VALUE,
                TNode::<Object>::from_t_node_heap_object(object),
                CodeAssembler::int_ptr_sub(
                    this as *mut CodeAssembler,
                    offset,
                    CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn load_object_field_int_ptr_t_as_uint_ptr_t(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: TNode<IntPtrT>,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_cast::<UintPtrT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<UintPtrT>::VALUE,
                TNode::<Object>::from_t_node_heap_object(object),
                CodeAssembler::int_ptr_sub(
                    this as *mut CodeAssembler,
                    offset,
                    CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_array_list(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<ArrayList> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<ArrayList>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_array_list_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_boolean(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Boolean> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Boolean>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_boolean_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_byte_array(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<ByteArray> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<ByteArray>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_byte_array_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_bytecode_wrapper(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<BytecodeWrapper> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<BytecodeWrapper>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_bytecode_wrapper_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_cell(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Cell> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Cell>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_cell_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_closure_feedback_cell_array(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<ClosureFeedbackCellArray> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<ClosureFeedbackCellArray>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_closure_feedback_cell_array_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_context(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Context> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Context>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_context_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_cpp_gc_managed_base(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<CppGCManagedBase> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<CppGCManagedBase>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_cpp_gc_managed_base_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_enum_cache(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<EnumCache> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<EnumCache>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_enum_cache_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_feedback_cell(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<FeedbackCell> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<FeedbackCell>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_feedback_cell_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_fixed_array(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<FixedArray> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<FixedArray>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_fixed_array_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_fixed_array_base(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<FixedArrayBase> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<FixedArrayBase>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_fixed_array_base_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_foreign(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Foreign> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Foreign>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_foreign_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_heap_object(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<HeapObject> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<HeapObject>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_heap_object_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOfHeapObject::VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_interceptor_info(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<InterceptorInfo> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<InterceptorInfo>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_interceptor_info_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_internalized_string(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<InternalizedString> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<InternalizedString>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_internalized_string_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_array(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<JSArray> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<JSArray>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_array_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_array_buffer(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<JSArrayBuffer> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<JSArrayBuffer>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_array_buffer_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_finalization_registry(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<JSFinalizationRegistry> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<JSFinalizationRegistry>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_finalization_registry_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_function(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<JSFunction> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<JSFunction>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_function_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_generator_object(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<JSGeneratorObject> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<JSGeneratorObject>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_generator_object_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_global_proxy(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<JSGlobalProxy> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<JSGlobalProxy>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_global_proxy_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_object(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<JSObject> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<JSObject>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_object_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_promise(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<JSPromise> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<JSPromise>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_promise_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_receiver(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<JSReceiver> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<JSReceiver>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_receiver_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_map(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Map> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Map>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_map_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_module(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Module> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Module>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_module_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_name(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Name> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Name>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_name_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_name_to_index_hash_table(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<NameToIndexHashTable> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<NameToIndexHashTable>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_name_to_index_hash_table_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_native_context(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<NativeContext> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<NativeContext>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_native_context_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_object(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Object> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Object>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_object_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOfObject::VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_object_boilerplate_description(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<ObjectBoilerplateDescription> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<ObjectBoilerplateDescription>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_object_boilerplate_description_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_object_hash_table(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<ObjectHashTable> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<ObjectHashTable>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_object_hash_table_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_preparse_data(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<PreparseData> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<PreparseData>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_preparse_data_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_promise_capability(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<PromiseCapability> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<PromiseCapability>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_promise_capability_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_regexp_data_wrapper(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<RegExpDataWrapper> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<RegExpDataWrapper>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_regexp_data_wrapper_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_regexp_match_info(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<RegExpMatchInfo> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<RegExpMatchInfo>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_regexp_match_info_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_scope_info(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<ScopeInfo> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<ScopeInfo>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_scope_info_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_script(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Script> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Script>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_script_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_shared_function_info(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<SharedFunctionInfo> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<SharedFunctionInfo>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_shared_function_info_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_smi(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Smi> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Smi>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_smi_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOfSmi::VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_stack_trace_info(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<StackTraceInfo> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<StackTraceInfo>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_stack_trace_info_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_string(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<String> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<String>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_string_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_turbofan_type(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<TurbofanType> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<TurbofanType>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_turbofan_type_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_access_check_info(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<AccessCheckInfo, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<AccessCheckInfo, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_access_check_info_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_array_list_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<ArrayList, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<ArrayList, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_array_list_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_async_generator_request(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<AsyncGeneratorRequest, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<AsyncGeneratorRequest, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_async_generator_request_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_bigint(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<UnionHeapNumberFixedArray> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<UnionHeapNumberFixedArray>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_bigint_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_bigint_2(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<UnionHeapNumberFunctionTemplateInfo> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<UnionHeapNumberFunctionTemplateInfo>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_bigint_union_t_node_2(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_bigint_3(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<UnionJSReceiverSmi> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<UnionJSReceiverSmi>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_bigint_union_t_node_3(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_bigint_4(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<UnionJSReceiverSourceTextModule> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<UnionJSReceiverSourceTextModule>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_bigint_union_t_node_4(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_bigint_5(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<UnionJSReceiverString> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<UnionJSReceiverString>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_bigint_union_t_node_5(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_bigint_6(this: *mut Self, reference: CodeStubAssemblerReference) -> TNodeBigInt {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union4<BigInt, HeapNumber, Smi, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_bigint_union_t_node_6(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_break_point(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union3<BreakPoint, FixedArray, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union3<BreakPoint, FixedArray, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_break_point_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_byte_array_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<ByteArray, FixedArray>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<ByteArray, FixedArray>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_byte_array_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_byte_array_union_2(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<ByteArray, Smi>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<ByteArray, Smi>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_byte_array_union_t_node_2(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_cell_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<Cell, Smi>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<Cell, Smi>>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_cell_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_cell_union_2(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<Cell, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<Cell, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_cell_union_t_node_2(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_closure_feedback_cell_array_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union3<ClosureFeedbackCellArray, FeedbackVector, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union3<ClosureFeedbackCellArray, FeedbackVector, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_closure_feedback_cell_array_union_t_node(
            &mut CodeAssembler::cast(
                this as *mut CodeAssembler,
                CodeAssembler::load_from_object(
                    this as *mut CodeAssembler,
                    MACHINE_TYPE_OF_VALUE_2,
                    reference.object,
                    offset,
                ),
                rt::EMPTY.as_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_code(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<Code, Smi>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<Code, Smi>>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_code_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_coverage_info(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<CoverageInfo, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<CoverageInfo, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_coverage_info_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_cpp_gc_managed_base_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<CppGCManagedBase, Smi>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<CppGCManagedBase, Smi>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_cpp_gc_managed_base_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_descriptor_array(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<DescriptorArray, WasmStruct>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<DescriptorArray, WasmStruct>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_descriptor_array_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_feedback_metadata(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union3<FeedbackMetadata, ScopeInfo, TheHole>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union3<FeedbackMetadata, ScopeInfo, TheHole>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_feedback_metadata_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_fixed_array_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union3<FixedArray, SharedFunctionInfo, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union3<FixedArray, SharedFunctionInfo, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_fixed_array_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_fixed_array_union_2(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union3<FixedArray, Smi, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union3<FixedArray, Smi, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_fixed_array_union_t_node_2(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_fixed_array_union_3(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<FixedArray, Smi>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<FixedArray, Smi>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_fixed_array_union_t_node_3(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_fixed_array_union_4(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<FixedArray, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<FixedArray, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_fixed_array_union_t_node_4(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_fixed_array_base_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNodeFixedArrayBase {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union4<FixedArrayBase, PropertyArray, Smi, SwissNameDictionary>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_fixed_array_base_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_fixed_double_array(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<FixedDoubleArray, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<FixedDoubleArray, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_fixed_double_array_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_foreign_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union3<Foreign, Smi, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union3<Foreign, Smi, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_foreign_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_function_template_info(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<FunctionTemplateInfo, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<FunctionTemplateInfo, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_function_template_info_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_function_template_rare_data(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<FunctionTemplateRareData, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<FunctionTemplateRareData, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_function_template_rare_data_union_t_node(
            &mut CodeAssembler::cast(
                this as *mut CodeAssembler,
                CodeAssembler::load_from_object(
                    this as *mut CodeAssembler,
                    MACHINE_TYPE_OF_VALUE_2,
                    reference.object,
                    offset,
                ),
                rt::EMPTY.as_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_heap_number(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<HeapNumber, Smi>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<HeapNumber, Smi>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_heap_number_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_interceptor_info_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union3<InterceptorInfo, Smi, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union3<InterceptorInfo, Smi, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_interceptor_info_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_interceptor_info_union_2(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<InterceptorInfo, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<InterceptorInfo, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_interceptor_info_union_t_node_2(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_array_buffer_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<JSArrayBuffer, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<JSArrayBuffer, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_array_buffer_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_bound_function(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<UnionJSObject> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<UnionJSObject>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_bound_function_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_bound_function_2(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<UnionJSProxyUndefined> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<UnionJSProxyUndefined>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_bound_function_union_t_node_2(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_callable(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<JSCallable> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<JSCallable>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_callable_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_finalization_registry_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<JSFinalizationRegistry, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<JSFinalizationRegistry, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_finalization_registry_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_function_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union3<JSFunction, JSGeneratorObject, SharedFunctionInfo>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union3<JSFunction, JSGeneratorObject, SharedFunctionInfo>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_function_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_function_union_2(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<JSFunction, Smi>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<JSFunction, Smi>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_function_union_t_node_2(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_function_union_3(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<JSFunction, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<JSFunction, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_function_union_t_node_3(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_module_namespace(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<JSModuleNamespace, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<JSModuleNamespace, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_module_namespace_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_object_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<JSObject, TheHole>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<JSObject, TheHole>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_object_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_object_or_undefined(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<JSObjectOrUndefined> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<JSObjectOrUndefined>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_object_or_undefined_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_promise_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union3<JSPromise, PromiseCapability, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union3<JSPromise, PromiseCapability, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_promise_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_promise_union_2(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<JSPromise, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<JSPromise, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_promise_union_t_node_2(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_proxy(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<JSProxy, Null>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<JSProxy, Null>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_proxy_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_prototype(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<JSPrototype> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<JSPrototype>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_prototype_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_receiver_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union3<JSReceiver, Symbol, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union3<JSReceiver, Symbol, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_receiver_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_receiver_union_2(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<JSReceiver, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<JSReceiver, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_receiver_union_t_node_2(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_load_handler(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<LoadHandler, Smi>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<LoadHandler, Smi>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_load_handler_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_map_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<Map, WeakArrayList>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<Map, WeakArrayList>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_map_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_name_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<Name, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<Name, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_name_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_null(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<Null, WasmCustomMapWrapper>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<Null, WasmCustomMapWrapper>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_null_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_object_template_info(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<ObjectTemplateInfo, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<ObjectTemplateInfo, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_object_template_info_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_promise_reaction(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<PromiseReaction, Smi>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<PromiseReaction, Smi>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_promise_reaction_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_prototype_shared_closure_info(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<PrototypeSharedClosureInfo, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<PrototypeSharedClosureInfo, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_prototype_shared_closure_info_union_t_node(
            &mut CodeAssembler::cast(
                this as *mut CodeAssembler,
                CodeAssembler::load_from_object(
                    this as *mut CodeAssembler,
                    MACHINE_TYPE_OF_VALUE_2,
                    reference.object,
                    offset,
                ),
                rt::EMPTY.as_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_scope_info_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union3<ScopeInfo, Smi, String>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union3<ScopeInfo, Smi, String>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_scope_info_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_scope_info_union_2(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<ScopeInfo, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<ScopeInfo, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_scope_info_union_t_node_2(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_script_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<Script, SharedFunctionInfo>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<Script, SharedFunctionInfo>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_script_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_script_union_2(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<Script, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<Script, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_script_union_t_node_2(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_shared_function_info_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<SharedFunctionInfo, Smi>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<SharedFunctionInfo, Smi>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_shared_function_info_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_shared_function_info_union_2(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<SharedFunctionInfo, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<SharedFunctionInfo, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_shared_function_info_union_t_node_2(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_js_any(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<JSAny> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<JSAny>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_js_any_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_number(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Number> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Number>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_number_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_smi_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<Smi, TheHole>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<Smi, TheHole>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_smi_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_smi_union_2(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<Smi, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<Smi, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_smi_union_t_node_2(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_smi_union_3(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<Smi, WeakArrayList>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<Smi, WeakArrayList>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_smi_union_t_node_3(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_3,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_source_text_module(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<SourceTextModule, TheHole>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<SourceTextModule, TheHole>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_source_text_module_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_stack_trace_info_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<StackTraceInfo, TheHole>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<StackTraceInfo, TheHole>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_stack_trace_info_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_string_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<String, Undefined>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<String, Undefined>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_string_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_undefined(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<Undefined, WeakArrayList>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<Undefined, WeakArrayList>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_undefined_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_undefined_2(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<Undefined, WeakCell>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<Undefined, WeakCell>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_undefined_union_t_node_2(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_weak_array_list_union(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<Union<WeakArrayList, WeakFixedArray>> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<Union<WeakArrayList, WeakFixedArray>>(
                this as *mut CodeAssembler,
                map.to_node_ptr(),
            );
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_weak_array_list_union_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE_2,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_wasm_custom_map(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<WasmCustomMap> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<WasmCustomMap>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_wasm_custom_map_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_wasm_func_ref(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<WasmFuncRef> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<WasmFuncRef>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_wasm_func_ref_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_wasm_module_object(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<WasmModuleObject> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<WasmModuleObject>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_wasm_module_object_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_wasm_stack_object(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<WasmStackObject> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<WasmStackObject>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_wasm_stack_object_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_weak_array_list(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<WeakArrayList> {
        if CodeAssembler::is_map_offset_constant(this as *mut CodeAssembler, reference.offset.to_node_ptr()) {
            let map = Self::load_map(this, cast!(this, reference.object));
            return CodeAssembler::reinterpret_cast::<WeakArrayList>(this as *mut CodeAssembler, map.to_node_ptr());
        }
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_weak_array_list_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MACHINE_TYPE_OF_VALUE,
                reference.object,
                offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_reference_bool_t(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<BoolT> {
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        CodeAssembler::unchecked_cast::<BoolT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<BoolT>::VALUE,
                reference.object,
                offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_cpp_heap_pointer_t(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<CppHeapPointerT> {
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        CodeAssembler::unchecked_cast::<CppHeapPointerT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<CppHeapPointerT>::VALUE,
                reference.object,
                offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_external_pointer_t(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<ExternalPointerT> {
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        CodeAssembler::unchecked_cast::<ExternalPointerT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<ExternalPointerT>::VALUE,
                reference.object,
                offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_float32_t(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Float32T> {
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        CodeAssembler::unchecked_cast::<Float32T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<Float32T>::VALUE,
                reference.object,
                offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_float64_t(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Float64T> {
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        CodeAssembler::unchecked_cast::<Float64T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<Float64T>::VALUE,
                reference.object,
                offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_int16_t(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Int16T> {
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        CodeAssembler::unchecked_cast::<Int16T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<Int16T>::VALUE,
                reference.object,
                offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_int32_t(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Int32T> {
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        CodeAssembler::unchecked_cast::<Int32T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<Int32T>::VALUE,
                reference.object,
                offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_int64_t(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Int64T> {
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        CodeAssembler::unchecked_cast::<Int64T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<Int64T>::VALUE,
                reference.object,
                offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_int_ptr_t(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<IntPtrT> {
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        CodeAssembler::unchecked_cast::<IntPtrT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<IntPtrT>::VALUE,
                reference.object,
                offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_raw_ptr_t(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<RawPtrT> {
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        CodeAssembler::unchecked_cast::<RawPtrT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<RawPtrT>::VALUE,
                reference.object,
                offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_trusted_pointer_handle_t(
        this: *mut Self,
        reference: CodeStubAssemblerReference,
    ) -> TNode<TrustedPointerHandleT> {
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        CodeAssembler::unchecked_cast::<TrustedPointerHandleT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<TrustedPointerHandleT>::VALUE,
                reference.object,
                offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_uint16_t(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Uint16T> {
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        CodeAssembler::unchecked_cast::<Uint16T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<Uint16T>::VALUE,
                reference.object,
                offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_uint32_t(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Uint32T> {
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        CodeAssembler::unchecked_cast::<Uint32T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<Uint32T>::VALUE,
                reference.object,
                offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_uint8_t(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<Uint8T> {
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        CodeAssembler::unchecked_cast::<Uint8T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<Uint8T>::VALUE,
                reference.object,
                offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_reference_uint_ptr_t(this: *mut Self, reference: CodeStubAssemblerReference) -> TNode<UintPtrT> {
        let offset = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            reference.offset,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, HEAP_OBJECT_TAG as isize),
        );
        CodeAssembler::unchecked_cast::<UintPtrT>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                MachineTypeOf::<UintPtrT>::VALUE,
                reference.object,
                offset,
            ),
        )
    }

    #[inline]
    pub unsafe fn load_word_array_length_closure_feedback_cell_array(
        this: *mut Self,
        array: TNode<ClosureFeedbackCellArray>,
    ) -> TNode<IntPtrT> {
        CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                this as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(Self::load_object_field_as_uint32_t(
                    this,
                    TNode::<HeapObject>::from_t_node_closure_feedback_cell_array(array),
                    offset_of!(ClosureFeedbackCellArray, base.base.length) as i32,
                )),
            )),
        )
    }

    #[inline]
    pub unsafe fn load_word_array_length_regexp_match_info(
        this: *mut Self,
        array: TNode<RegExpMatchInfo>,
    ) -> TNode<IntPtrT> {
        CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                this as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(Self::load_object_field_as_uint32_t(
                    this,
                    TNode::<HeapObject>::from_t_node_regexp_match_info(array),
                    offset_of!(RegExpMatchInfo, base.base.length) as i32,
                )),
            )),
        )
    }

    #[inline]
    pub unsafe fn load_word_array_length_script_context_table(
        this: *mut Self,
        array: TNode<ScriptContextTable>,
    ) -> TNode<IntPtrT> {
        CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                this as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(Self::load_object_field_as_uint32_t(
                    this,
                    TNode::<HeapObject>::from_t_node_script_context_table(array),
                    offset_of!(ScriptContextTable, length) as i32,
                )),
            )),
        )
    }

    #[inline]
    pub unsafe fn load_word_array_length_trusted_fixed_array(
        this: *mut Self,
        array: TNode<TrustedFixedArray>,
    ) -> TNode<IntPtrT> {
        CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                this as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(Self::load_object_field_as_uint32_t(
                    this,
                    TNode::<HeapObject>::from_t_node_trusted_fixed_array(array),
                    offset_of!(TrustedFixedArray, base.base.length) as i32,
                )),
            )),
        )
    }

    #[inline]
    pub unsafe fn load_array_element_regexp_match_info(
        this: *mut Self,
        array: TNode<RegExpMatchInfo>,
        index: TNode<IntPtrT>,
        additional_offset: i32,
    ) -> TNode<Smi> {
        Self::load_array_element_i32_smi(this, array, RegExpMatchInfo::offset_of_data_start(), index, additional_offset)
    }

    #[inline]
    pub unsafe fn unsafe_store_array_element(
        this: *mut Self,
        object: TNode<RegExpMatchInfo>,
        index: i32,
        value: TNode<Smi>,
        barrier_mode: WriteBarrierMode,
    ) {
        // TODO(jgruber): This is just a barebones implementation taken from
        // store_fixed_array_or_property_array_element. We can make it more robust and
        // generic if needed.
        let offset = <TaggedArrayBase<RegExpMatchInfo, Smi>>::offset_of_element_at(index);
        if matches!(barrier_mode, WriteBarrierMode::UNSAFE_SKIP_WRITE_BARRIER) {
            Self::unsafe_store_object_field_no_write_barrier(
                this,
                TNode::<HeapObject>::from_t_node_regexp_match_info(object),
                offset,
                TNode::<Object>::from_t_node_smi(value),
            );
        } else if matches!(barrier_mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            Self::store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                this,
                TNode::<HeapObject>::from_t_node_regexp_match_info(object),
                offset,
                value,
            );
        } else if matches!(barrier_mode, WriteBarrierMode::UPDATE_WRITE_BARRIER) {
            Self::store_object_field(this, TNode::<HeapObject>::from_t_node_regexp_match_info(object), offset, value);
        } else {
            unreachable!();
        }
    }

    #[inline]
    pub unsafe fn unsafe_store_array_element_array_list(
        this: *mut Self,
        object: TNode<ArrayList>,
        index: TNode<Uint32T>,
        value: TNode<Object>,
        barrier_mode: WriteBarrierMode,
    ) {
        // TODO(jgruber): This is just a barebones implementation taken from
        // store_fixed_array_or_property_array_element. We can make it more robust and
        // generic if needed.
        let offset = Self::element_offset_from_index::<UintPtrT>(
            this,
            CodeAssembler::change_uint32_to_word(
                this as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(index),
            ),
            ElementsKind::PACKED_ELEMENTS,
            ArrayList::offset_of_data_start(),
        );
        if matches!(barrier_mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            Self::store_object_field_no_write_barrier::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
                this,
                TNode::<HeapObject>::from_t_node_array_list(object),
                offset,
                value,
            );
        } else if matches!(barrier_mode, WriteBarrierMode::UPDATE_WRITE_BARRIER) {
            Self::store_object_field_int_ptr_t_object(
                this,
                TNode::<HeapObject>::from_t_node_array_list(object),
                offset,
                value,
            );
        } else {
            unreachable!();
        }
    }

    #[inline]
    pub unsafe fn fill_fixed_array_with_value(
        this: *mut Self,
        kind: ElementsKind,
        array: TNode<FixedArray>,
        from_index: TNode<IntPtrT>,
        to_index: TNode<IntPtrT>,
        value_root_index: RootIndex,
    ) {
        Self::fill_fixed_array_with_value_fixed_array_base::<IntPtrT>(
            this,
            kind,
            CodeAssembler::unchecked_cast_t_node::<FixedArray, FixedArrayBase>(this as *mut CodeAssembler, array),
            from_index,
            to_index,
            value_root_index,
        );
    }

    /// Copies all elements from |from_array| of |length| size to
    /// |to_array| of the same size respecting the elements kind.
    #[inline]
    pub unsafe fn copy_fixed_array_elements(
        this: *mut Self,
        kind: ElementsKind,
        from_array: TNode<FixedArrayBase>,
        to_array: TNode<FixedArrayBase>,
        length: TNode<IntPtrT>,
        barrier_mode: WriteBarrierMode,
    ) {
        Self::copy_fixed_array_elements_elements_kind_first_element::<IntPtrT>(
            this,
            kind,
            from_array,
            kind,
            to_array,
            Self::int_ptr_or_smi_constant_int_ptr_t(this, 0),
            length,
            length,
            barrier_mode,
            HoleConversionMode::DontConvert,
            std::ptr::null_mut::<TypedCodeAssemblerVariable<BoolT>>(),
        );
    }

    /// Copies |element_count| elements from |from_array| starting from element
    /// zero to |to_array| of |capacity| size respecting both array's elements
    /// kinds.
    #[inline]
    pub unsafe fn copy_fixed_array_elements_elements_kind(
        this: *mut Self,
        from_kind: ElementsKind,
        from_array: TNode<FixedArrayBase>,
        to_kind: ElementsKind,
        to_array: TNode<FixedArrayBase>,
        element_count: TNode<IntPtrT>,
        capacity: TNode<IntPtrT>,
        barrier_mode: WriteBarrierMode,
    ) {
        Self::copy_fixed_array_elements_elements_kind_first_element::<IntPtrT>(
            this,
            from_kind,
            from_array,
            to_kind,
            to_array,
            Self::int_ptr_or_smi_constant_int_ptr_t(this, 0),
            element_count,
            capacity,
            barrier_mode,
            HoleConversionMode::DontConvert,
            std::ptr::null_mut::<TypedCodeAssemblerVariable<BoolT>>(),
        );
    }

    /// Returns a node that contains a decoded (unsigned!) value of a bit
    /// field |BitField| in |word32|. Returns result as an uint32 node.
    #[inline]
    pub unsafe fn decode_word32_elements_kind(this: *mut Self, word32: TNode<Word32T>) -> TNode<Uint32T> {
        Self::decode_word32_with_shift(
            this,
            word32,
            BIT_FIELD_SHIFT_2 as u32,
            BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND as u32,
        )
    }

    /// Returns a node that contains a decoded (unsigned!) value of a bit
    /// field |BitField| in |word|. Returns result as a word-size node.
    #[inline]
    pub unsafe fn decode_word_i32(this: *mut Self, word: TNode<WordT>) -> TNode<UintPtrT> {
        Self::decode_word_with_shift(this, word, BIT_FIELD_SHIFT_0 as u32, BitField::<i32, 0, 5, u8>::MASK_I32 as usize)
    }

    /// Returns a node that contains the updated values of a |BitField|.
    #[inline]
    pub unsafe fn update_word32(
        this: *mut Self,
        word: TNode<Word32T>,
        value: TNode<Uint32T>,
        starts_as_zero: bool,
    ) -> TNode<Word32T> {
        Self::update_word32_u32(
            this,
            word,
            value,
            BIT_FIELD_SHIFT_0 as u32,
            BitField::<bool, 0, 1, u8>::MASK_BOOL as u32,
            starts_as_zero,
        )
    }

    /// Returns a node that contains the updated values of a |BitField|.
    #[inline]
    pub unsafe fn update_word(
        this: *mut Self,
        word: TNode<WordT>,
        value: TNode<UintPtrT>,
        starts_as_zero: bool,
    ) -> TNode<WordT> {
        Self::update_word_u32(
            this,
            word,
            value,
            BIT_FIELD_SHIFT_0 as u32,
            <BitField<ElementsKind, 0, 6>>::MASK_ELEMENTS_KIND as usize,
            starts_as_zero,
        )
    }

    /// Returns true if the bit field |BitField| in |word32| is equal to a given
    /// constant |value|. Avoids a shift compared to using decode_word32.
    #[inline]
    pub unsafe fn is_equal_in_word32_hash_field_type(
        this: *mut Self,
        word32: TNode<Word32T>,
        value: HashFieldType,
    ) -> TNode<BoolT> {
        let masked_word32 = CodeAssembler::word32_and_word32_t_word32_t(
            this as *mut CodeAssembler,
            word32,
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                this as *mut CodeAssembler,
                <BitField<HashFieldType, 0, 2>>::MASK_HASH_FIELD_TYPE as i32,
            )),
        );
        CodeAssembler::word32_equal_word32_t(
            this as *mut CodeAssembler,
            masked_word32,
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                this as *mut CodeAssembler,
                <BitField<HashFieldType, 0, 2>>::encode(value) as i32,
            )),
        )
    }

    /// Checks if multiple values of non-overlapping bitfields are both set.
    #[inline]
    pub unsafe fn are_equal_in_word32(
        this: *mut Self,
        word32: TNode<Word32T>,
        values: PropertyKind,
        values_2: PropertyLocation,
    ) -> TNode<BoolT> {
        let combined_mask = <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND
            | <BitField<PropertyLocation, 5, 1>>::MASK_PROPERTY_LOCATION;
        let combined_encoded_values =
            <BitField<PropertyKind, 0, 1>>::encode(values) | <BitField<PropertyLocation, 5, 1>>::encode(values_2);
        let combined_masked_word32 = CodeAssembler::word32_and_word32_t_word32_t(
            this as *mut CodeAssembler,
            word32,
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                this as *mut CodeAssembler,
                combined_mask as i32,
            )),
        );
        let combined_value = CodeAssembler::int32_constant(this as *mut CodeAssembler, combined_encoded_values as i32);
        CodeAssembler::word32_equal_word32_t(
            this as *mut CodeAssembler,
            combined_masked_word32,
            TNode::<Word32T>::from_t_node_int32_t(combined_value),
        )
    }

    /// Returns true if the bit field |BitField| in |word32| is not equal to a
    /// given constant |value|. Avoids a shift compared to using decode_word32.
    #[inline]
    pub unsafe fn is_not_equal_in_word32(
        this: *mut Self,
        word32: TNode<Word32T>,
        value: HashFieldType,
    ) -> TNode<BoolT> {
        CodeAssembler::word32_binary_not(
            this as *mut CodeAssembler,
            TNode::<Word32T>::from_t_node(Self::is_equal_in_word32_hash_field_type(this, word32, value)),
        )
    }

    /// Returns true if any of the |T|'s bits in given |word| are set.
    #[inline]
    pub unsafe fn is_set_word(this: *mut Self, word: TNode<WordT>) -> TNode<BoolT> {
        Self::is_set_word_with_mask(this, word, <BitField<bool, 4, 1>>::MASK_BOOL)
    }

    #[inline]
    pub unsafe fn decrement(this: *mut Self, variable: *mut TypedCodeAssemblerVariable<Smi>, value: i32) {
        Self::increment::<Smi>(this, variable, value.wrapping_neg());
    }

    #[inline]
    pub unsafe fn set_number_of_elements(
        this: *mut Self,
        dictionary: TNode<NameDictionary>,
        num_elements_smi: TNode<Smi>,
    ) {
        // Not supposed to be used for SwissNameDictionary.
        Self::store_fixed_array_element_object(
            this,
            TNode::<FixedArray>::from_t_node_name_dictionary(dictionary),
            HashTableBase::NUMBER_OF_ELEMENTS_INDEX,
            TNode::<Object>::from_t_node_smi(num_elements_smi),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
    }

    #[inline]
    pub unsafe fn get_number_of_deleted_elements(this: *mut Self, dictionary: TNode<NameDictionary>) -> TNode<Smi> {
        // Not supposed to be used for SwissNameDictionary.
        cast_3!(
            this,
            Self::load_fixed_array_element(
                this,
                TNode::<FixedArray>::from_t_node_name_dictionary(dictionary),
                HashTableBase::NUMBER_OF_DELETED_ELEMENTS_INDEX,
                0
            )
        )
    }

    #[inline]
    pub unsafe fn set_number_of_deleted_elements(
        this: *mut Self,
        dictionary: TNode<NameDictionary>,
        num_deleted_smi: TNode<Smi>,
    ) {
        // Not supposed to be used for SwissNameDictionary.
        Self::store_fixed_array_element_object(
            this,
            TNode::<FixedArray>::from_t_node_name_dictionary(dictionary),
            HashTableBase::NUMBER_OF_DELETED_ELEMENTS_INDEX,
            TNode::<Object>::from_t_node_smi(num_deleted_smi),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
    }

    #[inline]
    pub unsafe fn get_next_enumeration_index(this: *mut Self, dictionary: TNode<NameDictionary>) -> TNode<Smi> {
        cast_3!(
            this,
            Self::load_fixed_array_element(
                this,
                TNode::<FixedArray>::from_t_node_name_dictionary(dictionary),
                NEXT_ENUMERATION_INDEX_INDEX,
                0
            )
        )
    }

    #[inline]
    pub unsafe fn set_next_enumeration_index(
        this: *mut Self,
        dictionary: TNode<NameDictionary>,
        next_enum_index_smi: TNode<Smi>,
    ) {
        Self::store_fixed_array_element_object(
            this,
            TNode::<FixedArray>::from_t_node_name_dictionary(dictionary),
            NEXT_ENUMERATION_INDEX_INDEX,
            TNode::<Object>::from_t_node_smi(next_enum_index_smi),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
    }

    #[inline]
    pub unsafe fn build_fast_loop_typed_code_assembler_variable(
        this: *mut Self,
        var_index: *mut TypedCodeAssemblerVariable<IntPtrT>,
        start_index: TNode<IntPtrT>,
        end_index: TNode<IntPtrT>,
        body: *const function<*const __policy_storage, *mut TNode<IntPtrT>>,
        increment: i32,
        unrolling_mode: StrongAlias<LoopUnrollingModeTag, bool>,
        advance_mode: IndexAdvanceMode,
    ) {
        Self::build_fast_loop_code_assembler_variable_list_typed_code_assembler_variable::<IntPtrT>(
            this,
            &CodeAssemblerVariableList::with_size_usize_zone(0, CodeAssembler::zone(this as *const CodeAssembler)),
            var_index,
            start_index,
            end_index,
            body,
            increment,
            unrolling_mode,
            advance_mode,
        );
    }

    #[inline]
    pub unsafe fn build_fast_loop(
        this: *mut Self,
        start_index: TNode<IntPtrT>,
        end_index: TNode<IntPtrT>,
        body: *const function<*const __policy_storage, *mut TNode<IntPtrT>>,
        increment: i32,
        unrolling_mode: StrongAlias<LoopUnrollingModeTag, bool>,
        advance_mode: IndexAdvanceMode,
    ) {
        Self::build_fast_loop_code_assembler_variable_list::<IntPtrT, { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(
            this,
            &CodeAssemblerVariableList::with_size_usize_zone(0, CodeAssembler::zone(this as *const CodeAssembler)),
            start_index,
            end_index,
            body,
            increment,
            unrolling_mode,
            advance_mode,
        );
    }

    #[inline]
    pub unsafe fn offset_of_element_at(this: *mut Self, index: TNode<Smi>) -> TNode<IntPtrT> {
        Self::element_offset_from_index_smi(
            this,
            index,
            ElementsKind::PACKED_ELEMENTS,
            RegExpMatchInfo::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    #[inline]
    pub unsafe fn make_type_error_message_template(
        this: *mut Self,
        message: MessageTemplate,
        context: TNode<Context>,
    ) -> TNode<HeapObject> {
        cast!(
            this,
            CodeAssembler::call_runtime_object_function_id::<Smi, Object>(
                this as *mut CodeAssembler,
                FunctionId::NewTypeError,
                TNode::<Object>::from_t_node_context(context),
                CodeAssembler::smi_constant_message_template(this as *mut CodeAssembler, message)
            )
        )
    }

    #[inline]
    pub unsafe fn make_type_error_string(
        this: *mut Self,
        message: MessageTemplate,
        context: TNode<Context>,
        args: TNode<String>,
        args_2: TNode<Object>,
    ) -> TNode<HeapObject> {
        cast!(
            this,
            CodeAssembler::call_runtime_object_t_node::<Smi, String>(
                this as *mut CodeAssembler,
                FunctionId::NewTypeError,
                TNode::<Object>::from_t_node_context(context),
                CodeAssembler::smi_constant_message_template(this as *mut CodeAssembler, message),
                args,
                args_2
            )
        )
    }

    #[inline]
    pub unsafe fn make_type_error_js_any(
        this: *mut Self,
        message: MessageTemplate,
        context: TNode<Context>,
        args: TNode<JSAny>,
    ) -> TNode<HeapObject> {
        cast!(
            this,
            CodeAssembler::call_runtime_function_id::<Smi, JSAny, Object>(
                this as *mut CodeAssembler,
                FunctionId::NewTypeError,
                TNode::<Object>::from_t_node_context(context),
                CodeAssembler::smi_constant_message_template(this as *mut CodeAssembler, message),
                args
            )
        )
    }

    // Include the non-inl header before the rest of the headers.

    /// The following Call wrappers call an object according to the semantics that
    /// one finds in the ECMAScript spec, operating on a Callable (e.g. a
    /// JSFunction or proxy) rather than an InstructionStream object.
    #[inline]
    pub unsafe fn call_convert_receiver_mode_js_any_object(
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<Object>,
        mode: ConvertReceiverMode,
        receiver: TNode<JSAny>,
    ) -> TNode<JSAny> {
        if CodeAssembler::is_undefined_constant(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_js_any(receiver),
        ) || CodeAssembler::is_null_constant(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_js_any(receiver),
        ) {
            return CodeAssembler::call_js_js_any(
                this as *mut CodeAssembler,
                Builtins::Call(ConvertReceiverMode::NullOrUndefined),
                context,
                callable,
                receiver,
            );
        }
        Self::d_check_receiver(this, mode, receiver);
        CodeAssembler::call_js_js_any(this as *mut CodeAssembler, Builtins::Call(mode), context, callable, receiver)
    }

    #[inline]
    pub unsafe fn call_convert_receiver_mode_js_any_js_any(
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<JSAny>,
        mode: ConvertReceiverMode,
        receiver: TNode<JSAny>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
    ) -> TNode<JSAny> {
        if CodeAssembler::is_undefined_constant(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_js_any(receiver),
        ) || CodeAssembler::is_null_constant(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_js_any(receiver),
        ) {
            return CodeAssembler::call_js_context::<JSAny>(
                this as *mut CodeAssembler,
                Builtins::Call(ConvertReceiverMode::NullOrUndefined),
                context,
                TNode::<Object>::from_t_node_js_any(callable),
                receiver,
                args,
                args_2,
            );
        }
        Self::d_check_receiver(this, mode, receiver);
        CodeAssembler::call_js_context::<JSAny>(
            this as *mut CodeAssembler,
            Builtins::Call(mode),
            context,
            TNode::<Object>::from_t_node_js_any(callable),
            receiver,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn call_object(
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<Object>,
        receiver: TNode<JSReceiver>,
    ) -> TNode<JSAny> {
        Self::call_convert_receiver_mode_js_any_object(
            this,
            context,
            callable,
            ConvertReceiverMode::NotNullOrUndefined,
            TNode::<JSAny>::from_t_node_js_receiver(receiver),
        )
    }

    #[inline]
    pub unsafe fn call_js_any(
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<JSAny>,
        receiver: TNode<JSReceiver>,
    ) -> TNode<JSAny> {
        Self::call_convert_receiver_mode::<JSAny>(
            this,
            context,
            callable,
            ConvertReceiverMode::NotNullOrUndefined,
            TNode::<JSAny>::from_t_node_js_receiver(receiver),
        )
    }

    #[inline]
    pub unsafe fn call_js_any_object(
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<Object>,
        receiver: TNode<JSAny>,
    ) -> TNode<JSAny> {
        Self::call_convert_receiver_mode_js_any_object(this, context, callable, ConvertReceiverMode::Any, receiver)
    }

    #[inline]
    pub unsafe fn call_function_context(
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<JSFunction>,
        mode: ConvertReceiverMode,
        receiver: TNode<JSAny>,
    ) -> TNode<JSAny> {
        if CodeAssembler::is_undefined_constant(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_js_any(receiver),
        ) || CodeAssembler::is_null_constant(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_js_any(receiver),
        ) {
            return CodeAssembler::call_js_js_any(
                this as *mut CodeAssembler,
                Builtins::CallFunction(ConvertReceiverMode::NullOrUndefined),
                context,
                TNode::<Object>::from_t_node_js_function(callable),
                receiver,
            );
        }
        Self::d_check_receiver(this, mode, receiver);
        CodeAssembler::call_js_js_any(
            this as *mut CodeAssembler,
            Builtins::CallFunction(mode),
            context,
            TNode::<Object>::from_t_node_js_function(callable),
            receiver,
        )
    }

    #[inline]
    pub unsafe fn call_function_object(
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<JSFunction>,
        mode: ConvertReceiverMode,
        receiver: TNode<JSAny>,
        args: TNode<Object>,
    ) -> TNode<JSAny> {
        if CodeAssembler::is_undefined_constant(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_js_any(receiver),
        ) || CodeAssembler::is_null_constant(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_js_any(receiver),
        ) {
            return CodeAssembler::call_js::<Object>(
                this as *mut CodeAssembler,
                Builtins::CallFunction(ConvertReceiverMode::NullOrUndefined),
                context,
                TNode::<Object>::from_t_node_js_function(callable),
                receiver,
                args,
            );
        }
        Self::d_check_receiver(this, mode, receiver);
        CodeAssembler::call_js::<Object>(
            this as *mut CodeAssembler,
            Builtins::CallFunction(mode),
            context,
            TNode::<Object>::from_t_node_js_function(callable),
            receiver,
            args,
        )
    }

    #[inline]
    pub unsafe fn call_function_js_any(
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<JSFunction>,
        mode: ConvertReceiverMode,
        receiver: TNode<JSAny>,
        args: TNode<JSAny>,
        args_2: TNode<Name>,
        args_3: TNode<JSAny>,
    ) -> TNode<JSAny> {
        if CodeAssembler::is_undefined_constant(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_js_any(receiver),
        ) || CodeAssembler::is_null_constant(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_js_any(receiver),
        ) {
            return CodeAssembler::call_js_builtin_::<JSAny, Name, JSAny>(
                this as *mut CodeAssembler,
                Builtins::CallFunction(ConvertReceiverMode::NullOrUndefined),
                context,
                TNode::<Object>::from_t_node_js_function(callable),
                receiver,
                args,
                args_2,
                args_3,
            );
        }
        Self::d_check_receiver(this, mode, receiver);
        CodeAssembler::call_js_builtin_::<JSAny, Name, JSAny>(
            this as *mut CodeAssembler,
            Builtins::CallFunction(mode),
            context,
            TNode::<Object>::from_t_node_js_function(callable),
            receiver,
            args,
            args_2,
            args_3,
        )
    }

    pub unsafe fn fast_clone_js_object(
        this: *mut Self,
        mut object: TNode<HeapObject>,
        source_map: TNode<Map>,
        target_map: TNode<Map>,
        materialize_target: impl Fn(
            TNode<Map>,
            TNode<Union<FixedArray, PropertyArray>>,
            TNode<FixedArray>,
        ) -> TNode<JSReceiver>
        + Copy,
        target_is_new: bool,
    ) -> TNode<Object> {
        rt::object!(
            done_copy_properties =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done_copy_elements =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        // This macro only suport JSObjects.
        // We do not want to deal with slack-tracking here.
        rt::object!(
            TypedCodeAssemblerVariable<Union<FixedArray, PropertyArray>>,
            var_properties =
                TypedCodeAssemblerVariable::<Union<FixedArray, PropertyArray>>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_UNION_2 as u8 },
                >(
                    TNode::<Union<FixedArray, PropertyArray>>::from_t_node_fixed_array_read_only(
                        Self::empty_fixed_array_constant(this)
                    ),
                    this as *mut CodeAssembler
                )
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArray>,
            var_elements = TypedCodeAssemblerVariable::<FixedArray>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY as u8 },
            >(
                TNode::<FixedArray>::from_t_node_read_only(Self::empty_fixed_array_constant(this)),
                this as *mut CodeAssembler
            )
        );
        // Copy the PropertyArray backing store. The source PropertyArray
        // must be either an Smi, or a PropertyArray.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: cloning properties".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1931_VALUE.p() }),
            ),
        );
        let source_properties =
            Self::load_object_field(this, object, offset_of!(JSObject, base.properties_or_hash) as i32);
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(Self::tagged_is_smi(
                this,
                TNode::<MaybeObject>::from_t_node_object(source_properties),
            )),
            done_copy_properties,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(Self::is_empty_fixed_array(
                this,
                source_properties,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_73_VALUE.p() }),
            )),
            done_copy_properties,
            GotoHint::None,
        );
        // This fastcase requires that the source object has fast properties.
        let source_property_array = <CodeAssemblerCheckedNode<Object, true>>::to_property_array_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                source_properties,
                rt::EMPTY.as_ptr(),
            ),
        );
        let length = Self::load_property_array_length(this, source_property_array);
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                this as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(length),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0)),
            )),
            done_copy_properties,
            GotoHint::None,
        );
        let property_array = Self::allocate_property_array(this, length);
        Self::fill_property_array_with_undefined(
            this,
            property_array,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0),
            length,
        );
        Self::copy_property_array_values(
            this,
            TNode::<HeapObject>::from_t_node_property_array(source_property_array),
            property_array,
            length,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            StrongAlias::<DestroySourceTag, bool>::new(false),
        );
        TypedCodeAssemblerVariable::<Union<FixedArray, PropertyArray>>::assign(
            var_properties,
            TNode::<Union<FixedArray, PropertyArray>>::from_t_node_property_array(property_array),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, done_copy_properties);
        Self::bind(this, done_copy_properties);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: cloning elements".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_942_VALUE.p() }),
            ),
        );
        let source_elements = Self::load_elements(
            this,
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                this as *mut CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(Self::tagged_equal(
                this,
                TNode::<UnionHeapObject>::from_t_node_fixed_array_base(source_elements),
                TNode::<UnionHeapObject>::from_t_node_fixed_array_read_only(Self::empty_fixed_array_constant(this)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1771_VALUE.p() }),
            )),
            done_copy_elements,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<FixedArray>::assign(
            var_elements,
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
                FixedArrayBase,
            >(
                this as *mut CodeAssembler,
                Self::clone_fixed_array(
                    this,
                    source_elements,
                    Flags::<i32, i32, i32>::from_flag(extract_fixed_array_flag::ALL_FIXED_ARRAYS_DONT_COPY_COW),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, done_copy_elements);
        Self::bind(this, done_copy_elements);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: initialize the target object".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_174_VALUE.p() }),
            ),
        );
        let mut target: TNode<JSReceiver> = materialize_target(
            target_map,
            TypedCodeAssemblerVariable::<Union<FixedArray, PropertyArray>>::value(var_properties),
            TypedCodeAssemblerVariable::<FixedArray>::value(var_elements),
        );
        // 1) Initialize unused in-object properties.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: initializing unused in-object properties".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1270_VALUE.p() }),
            ),
        );
        let target_used_payload_end =
            Self::times_tagged_size(this, Self::map_used_instance_size_in_words(this, target_map));
        let target_payload_end = Self::times_tagged_size(this, Self::load_map_instance_size_in_words(this, target_map));
        Self::initialize_fields_with_root(
            this,
            TNode::<HeapObject>::from_t_node_js_receiver(target),
            target_used_payload_end,
            target_payload_end,
            RootIndex::UndefinedValue,
        );
        // 2) Copy all used in-object properties.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: copying used in-object properties".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1784_VALUE.p() }),
            ),
        );
        let source_payload_start =
            Self::times_tagged_size(this, Self::load_map_inobject_properties_start_in_words(this, source_map));
        let target_payload_start =
            Self::times_tagged_size(this, Self::load_map_inobject_properties_start_in_words(this, target_map));
        let mut field_offset_difference =
            CodeAssembler::int_ptr_sub(this as *mut CodeAssembler, source_payload_start, target_payload_start);
        rt::object!(
            done_copy_used =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        let emit_copy_loop = {
            let field_offset_difference = &raw mut field_offset_difference;
            let object = &raw mut object;
            let target = &raw mut target;
            move |mut write_barrier: bool| {
                if write_barrier {
                    CodeAssembler::comment_message_with_source_location(
                        this as *mut CodeAssembler,
                        MessageWithSourceLocation::new(
                            c"FastCloneJSObject: copying used in-object properties with write barrier".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1344_VALUE.p() }),
                        ),
                    );
                } else {
                    CodeAssembler::comment_message_with_source_location(
                        this as *mut CodeAssembler,
                        MessageWithSourceLocation::new(
                            c"FastCloneJSObject: copying used in-object properties without write barrier".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1091_VALUE.p() }),
                        ),
                    );
                }
                {
                    rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<FastCloneJSObjectClosure>(
                        t.p(),
                        FastCloneJSObjectClosure {
                            this_: this,
                            field_offset_difference,
                            write_barrier: &raw mut write_barrier,
                            object,
                            target,
                        },
                    );
                    Self::build_fast_loop(
                        this,
                        target_payload_start,
                        target_used_payload_end,
                        t.live(),
                        TAGGED_SIZE,
                        Self::LOOP_UNROLLING,
                        IndexAdvanceMode::Post,
                    );
                }
            }
        };
        if !target_is_new {
            rt::object!(
                if_no_write_barrier =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_needs_write_barrier =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
            );
            Self::try_skip_write_barrier(
                this,
                TNode::<Object>::from_t_node_js_receiver(target),
                if_needs_write_barrier,
            );
            CodeAssembler::goto(this as *mut CodeAssembler, if_no_write_barrier);
            Self::bind(this, if_needs_write_barrier);
            emit_copy_loop(true);
            CodeAssembler::goto(this as *mut CodeAssembler, done_copy_used);
            Self::bind(this, if_no_write_barrier);
        }
        emit_copy_loop(false);
        CodeAssembler::goto(this as *mut CodeAssembler, done_copy_used);
        Self::bind(this, done_copy_used);
        // 3) Duplicate heap number boxes if needed.
        // We need to go through the {object} again here and properly clone
        // them. We use a second loop here to ensure that the GC (and heap
        // verifier) always sees properly initialized objects, i.e. never
        // hits undefined values in double fields.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: cloning heap numbers".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_446_VALUE.p() }),
            ),
        );
        {
            rt::temp!(t, ConstructorBuiltinsAssembler);
            ConstructorBuiltinsAssembler::construct(t.p(), CodeAssembler::state(this as *mut CodeAssembler));
            ConstructorBuiltinsAssembler::copy_mutable_heap_numbers_in_object(
                t.live(),
                TNode::<HeapObject>::from_t_node_js_receiver(target),
                target_payload_start,
                target_used_payload_end,
            );
        }
        TNode::from_t_node_js_receiver(target)
    }

    pub unsafe fn fast_clone_js_object_2(
        this: *mut Self,
        mut object: TNode<HeapObject>,
        source_map: TNode<Map>,
        target_map: TNode<Map>,
        materialize_target: impl Fn(TNode<Map>, TNode<HeapObject>, TNode<FixedArray>) -> TNode<JSObject> + Copy,
        target_is_new: bool,
    ) -> TNode<Object> {
        rt::object!(
            done_copy_properties =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done_copy_elements =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        // This macro only suport JSObjects.
        // We do not want to deal with slack-tracking here.
        rt::object!(
            TypedCodeAssemblerVariable<Union<FixedArray, PropertyArray>>,
            var_properties =
                TypedCodeAssemblerVariable::<Union<FixedArray, PropertyArray>>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_UNION_2 as u8 },
                >(
                    TNode::<Union<FixedArray, PropertyArray>>::from_t_node_fixed_array_read_only(
                        Self::empty_fixed_array_constant(this)
                    ),
                    this as *mut CodeAssembler
                )
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArray>,
            var_elements = TypedCodeAssemblerVariable::<FixedArray>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY as u8 },
            >(
                TNode::<FixedArray>::from_t_node_read_only(Self::empty_fixed_array_constant(this)),
                this as *mut CodeAssembler
            )
        );
        // Copy the PropertyArray backing store. The source PropertyArray
        // must be either an Smi, or a PropertyArray.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: cloning properties".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_590_VALUE.p() }),
            ),
        );
        let source_properties =
            Self::load_object_field(this, object, offset_of!(JSObject, base.properties_or_hash) as i32);
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(Self::tagged_is_smi(
                this,
                TNode::<MaybeObject>::from_t_node_object(source_properties),
            )),
            done_copy_properties,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(Self::is_empty_fixed_array(
                this,
                source_properties,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_318_VALUE.p() }),
            )),
            done_copy_properties,
            GotoHint::None,
        );
        // This fastcase requires that the source object has fast properties.
        let source_property_array = <CodeAssemblerCheckedNode<Object, true>>::to_property_array_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                source_properties,
                rt::EMPTY.as_ptr(),
            ),
        );
        let length = Self::load_property_array_length(this, source_property_array);
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                this as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(length),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0)),
            )),
            done_copy_properties,
            GotoHint::None,
        );
        let property_array = Self::allocate_property_array(this, length);
        Self::fill_property_array_with_undefined(
            this,
            property_array,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0),
            length,
        );
        Self::copy_property_array_values(
            this,
            TNode::<HeapObject>::from_t_node_property_array(source_property_array),
            property_array,
            length,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            StrongAlias::<DestroySourceTag, bool>::new(false),
        );
        TypedCodeAssemblerVariable::<Union<FixedArray, PropertyArray>>::assign(
            var_properties,
            TNode::<Union<FixedArray, PropertyArray>>::from_t_node_property_array(property_array),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, done_copy_properties);
        Self::bind(this, done_copy_properties);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: cloning elements".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_768_VALUE.p() }),
            ),
        );
        let source_elements = Self::load_elements(
            this,
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                this as *mut CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(Self::tagged_equal(
                this,
                TNode::<UnionHeapObject>::from_t_node_fixed_array_base(source_elements),
                TNode::<UnionHeapObject>::from_t_node_fixed_array_read_only(Self::empty_fixed_array_constant(this)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1467_VALUE.p() }),
            )),
            done_copy_elements,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<FixedArray>::assign(
            var_elements,
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
                FixedArrayBase,
            >(
                this as *mut CodeAssembler,
                Self::clone_fixed_array(
                    this,
                    source_elements,
                    Flags::<i32, i32, i32>::from_flag(extract_fixed_array_flag::ALL_FIXED_ARRAYS_DONT_COPY_COW),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, done_copy_elements);
        Self::bind(this, done_copy_elements);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: initialize the target object".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_205_VALUE.p() }),
            ),
        );
        let mut target = TNode::<JSReceiver>::from_t_node_js_object(materialize_target(
            target_map,
            TNode::<HeapObject>::from_t_node_fixed_array_union_fixed_array(TypedCodeAssemblerVariable::<
                Union<FixedArray, PropertyArray>,
            >::value(var_properties)),
            TypedCodeAssemblerVariable::<FixedArray>::value(var_elements),
        ));
        // 1) Initialize unused in-object properties.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: initializing unused in-object properties".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_93_VALUE.p() }),
            ),
        );
        let target_used_payload_end =
            Self::times_tagged_size(this, Self::map_used_instance_size_in_words(this, target_map));
        let target_payload_end = Self::times_tagged_size(this, Self::load_map_instance_size_in_words(this, target_map));
        Self::initialize_fields_with_root(
            this,
            TNode::<HeapObject>::from_t_node_js_receiver(target),
            target_used_payload_end,
            target_payload_end,
            RootIndex::UndefinedValue,
        );
        // 2) Copy all used in-object properties.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: copying used in-object properties".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_323_VALUE.p() }),
            ),
        );
        let source_payload_start =
            Self::times_tagged_size(this, Self::load_map_inobject_properties_start_in_words(this, source_map));
        let target_payload_start =
            Self::times_tagged_size(this, Self::load_map_inobject_properties_start_in_words(this, target_map));
        let mut field_offset_difference =
            CodeAssembler::int_ptr_sub(this as *mut CodeAssembler, source_payload_start, target_payload_start);
        rt::object!(
            done_copy_used =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        let emit_copy_loop = {
            let field_offset_difference = &raw mut field_offset_difference;
            let object = &raw mut object;
            let target = &raw mut target;
            move |mut write_barrier: bool| {
                if write_barrier {
                    CodeAssembler::comment_message_with_source_location(
                        this as *mut CodeAssembler,
                        MessageWithSourceLocation::new(
                            c"FastCloneJSObject: copying used in-object properties with write barrier".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1394_VALUE.p() }),
                        ),
                    );
                } else {
                    CodeAssembler::comment_message_with_source_location(
                        this as *mut CodeAssembler,
                        MessageWithSourceLocation::new(
                            c"FastCloneJSObject: copying used in-object properties without write barrier".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_596_VALUE.p() }),
                        ),
                    );
                }
                {
                    rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct_from_fast_clone_js_object_closure(t.p(), FastCloneJSObjectClosure { this_: this, field_offset_difference, write_barrier: &raw mut write_barrier, object, target });
                    Self::build_fast_loop(
                        this,
                        target_payload_start,
                        target_used_payload_end,
                        t.live(),
                        TAGGED_SIZE,
                        Self::LOOP_UNROLLING,
                        IndexAdvanceMode::Post,
                    );
                }
            }
        };
        if !target_is_new {
            rt::object!(
                if_no_write_barrier =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_needs_write_barrier =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
            );
            Self::try_skip_write_barrier(
                this,
                TNode::<Object>::from_t_node_js_receiver(target),
                if_needs_write_barrier,
            );
            CodeAssembler::goto(this as *mut CodeAssembler, if_no_write_barrier);
            Self::bind(this, if_needs_write_barrier);
            emit_copy_loop(true);
            CodeAssembler::goto(this as *mut CodeAssembler, done_copy_used);
            Self::bind(this, if_no_write_barrier);
        }
        emit_copy_loop(false);
        CodeAssembler::goto(this as *mut CodeAssembler, done_copy_used);
        Self::bind(this, done_copy_used);
        // 3) Duplicate heap number boxes if needed.
        // We need to go through the {object} again here and properly clone
        // them. We use a second loop here to ensure that the GC (and heap
        // verifier) always sees properly initialized objects, i.e. never
        // hits undefined values in double fields.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: cloning heap numbers".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1449_VALUE.p() }),
            ),
        );
        {
            rt::temp!(t, ConstructorBuiltinsAssembler);
            ConstructorBuiltinsAssembler::construct(t.p(), CodeAssembler::state(this as *mut CodeAssembler));
            ConstructorBuiltinsAssembler::copy_mutable_heap_numbers_in_object(
                t.live(),
                TNode::<HeapObject>::from_t_node_js_receiver(target),
                target_payload_start,
                target_used_payload_end,
            );
        }
        TNode::from_t_node_js_receiver(target)
    }

    /// Array is any array-like type that has a fixed header followed by
    /// tagged elements.
    pub unsafe fn load_array_element_i32_heap_object(
        this: *mut Self,
        array: TNode<DescriptorArray>,
        array_header_size: i32,
        index_node: TNode<IntPtrT>,
        additional_offset: i32,
    ) -> TNode<HeapObject> {
        // TODO(v8:9708): Do we want to keep both IntPtrT and UintPtrT variants?
        let header_size = array_header_size.wrapping_add(additional_offset).wrapping_sub(HEAP_OBJECT_TAG);
        let offset =
            Self::element_offset_from_index::<IntPtrT>(this, index_node, ElementsKind::HOLEY_ELEMENTS, header_size);
        let machine_type = MachineTypeOfHeapObject::VALUE;
        CodeAssembler::unchecked_cast::<HeapObject>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_descriptor_array(array),
                offset,
            ),
        )
    }

    pub unsafe fn load_array_element_i32_object(
        this: *mut Self,
        array: TNode<DescriptorArray>,
        array_header_size: i32,
        index_node: TNode<IntPtrT>,
        additional_offset: i32,
    ) -> TNode<Object> {
        // TODO(v8:9708): Do we want to keep both IntPtrT and UintPtrT variants?
        let header_size = array_header_size.wrapping_add(additional_offset).wrapping_sub(HEAP_OBJECT_TAG);
        let offset =
            Self::element_offset_from_index::<IntPtrT>(this, index_node, ElementsKind::HOLEY_ELEMENTS, header_size);
        let machine_type = MachineTypeOfObject::VALUE;
        CodeAssembler::unchecked_cast::<Object>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_descriptor_array(array),
                offset,
            ),
        )
    }

    pub unsafe fn load_array_element_i32_smi(
        this: *mut Self,
        array: TNode<RegExpMatchInfo>,
        array_header_size: i32,
        index_node: TNode<IntPtrT>,
        additional_offset: i32,
    ) -> TNode<Smi> {
        // TODO(v8:9708): Do we want to keep both IntPtrT and UintPtrT variants?
        let header_size = array_header_size.wrapping_add(additional_offset).wrapping_sub(HEAP_OBJECT_TAG);
        let offset =
            Self::element_offset_from_index::<IntPtrT>(this, index_node, ElementsKind::HOLEY_ELEMENTS, header_size);
        let machine_type = MachineTypeOfSmi::VALUE;
        CodeAssembler::unchecked_cast::<Smi>(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::<Object>::from_t_node_regexp_match_info(array),
                offset,
            ),
        )
    }

    pub unsafe fn load_fixed_array_element_t_node_uint_ptr_t(
        this: *mut Self,
        object: TNode<FixedArray>,
        index: TNode<UintPtrT>,
        additional_offset: i32,
        check_bounds: CheckBounds,
    ) -> TNode<Object> {
        // TODO(v8:9708): Do we want to keep both IntPtrT and UintPtrT variants?
        if needs_bounds_check(check_bounds) {
            Self::fixed_array_bounds_check_fixed_array_base(
                this,
                TNode::<FixedArrayBase>::from_t_node_fixed_array(object),
                index,
                additional_offset,
            );
        }
        let element = Self::load_array_element_i32::<FixedArray, UintPtrT>(
            this,
            object,
            FixedArray::offset_of_data_start_fixed_array(),
            index,
            additional_offset,
        );
        <CodeAssemblerCheckedNode<MaybeObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<MaybeObject>(
            this as *mut CodeAssembler,
            element,
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Increases the provided capacity to the next valid value, if necessary.
    pub unsafe fn allocate_ordered_hash_table(
        this: *mut Self,
        mut capacity: TNode<IntPtrT>,
    ) -> TNode<OrderedNameDictionary> {
        capacity = Self::int_ptr_round_up_to_power_of_two32(this, capacity);
        capacity = Self::int_ptr_max(
            this,
            capacity,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, INITIAL_CAPACITY as isize),
        );
        Self::allocate_ordered_hash_table_with_capacity_ordered_name_dictionary(this, capacity)
    }

    /// Uses the provided capacity (which must be valid) in verbatim.
    pub unsafe fn allocate_ordered_hash_table_with_capacity_ordered_hash_map(
        this: *mut Self,
        capacity: TNode<IntPtrT>,
    ) -> TNode<OrderedHashMap> {
        let bucket_count = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            CodeAssembler::word_shr_word_t(
                this as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(capacity),
                TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    1,
                )),
            ),
        );
        let data_table_length = CodeAssembler::int_ptr_mul(
            this as *mut CodeAssembler,
            capacity,
            CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE as isize,
            ),
        );
        let data_table_start_index = CodeAssembler::int_ptr_add(
            this as *mut CodeAssembler,
            CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_index() as isize,
            ),
            bucket_count,
        );
        let fixed_array_length =
            CodeAssembler::int_ptr_add(this as *mut CodeAssembler, data_table_start_index, data_table_length);
        // Allocate the table and add the proper map.
        let elements_kind = ElementsKind::HOLEY_ELEMENTS;
        let fixed_array_map = CodeAssembler::heap_constant_no_hole::<Map>(
            this as *mut CodeAssembler,
            OrderedHashMap::get_map(Isolate::roots_table(CodeAssembler::isolate(this as *const CodeAssembler))),
        );
        let table = <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_ordered_hash_map_t_node(
            &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                this as *mut CodeAssembler,
                Self::allocate_fixed_array_int_ptr_t(
                    this,
                    elements_kind,
                    fixed_array_length,
                    <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                    optional::<TNode<Map>>::from_v_ref(fixed_array_map),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"Initialize the OrderedHashTable fields.".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_412_VALUE.p() }),
            ),
        );
        let barrier_mode = WriteBarrierMode::SKIP_WRITE_BARRIER;
        Self::unsafe_store_fixed_array_element_object(
            this,
            TNode::<FixedArray>::from_t_node_ordered_hash_map(table),
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements_index::<{ OrderedHashMap::PREFIX_SIZE }>(),
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 0)),
            barrier_mode,
        );
        Self::unsafe_store_fixed_array_element_object(
            this,
            TNode::<FixedArray>::from_t_node_ordered_hash_map(table),
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements_index::<{ OrderedHashMap::PREFIX_SIZE }>(
            ),
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 0)),
            barrier_mode,
        );
        Self::unsafe_store_fixed_array_element_object(
            this,
            TNode::<FixedArray>::from_t_node_ordered_hash_map(table),
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets_index::<{ OrderedHashMap::PREFIX_SIZE }>(),
            TNode::<Object>::from_t_node_smi(Self::smi_from_int_ptr(this, bucket_count)),
            barrier_mode,
        );
        let object_address = CodeAssembler::bitcast_tagged_to_word(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_ordered_hash_map(table),
        );
        let not_found_sentinel = CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, NOT_FOUND);
        let mut const_capacity: isize = 0;
        if CodeAssembler::try_to_int_ptr_constant_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node_int_ptr_t(capacity),
            &raw mut const_capacity,
        ) && const_capacity == INITIAL_CAPACITY as isize
        {
            let const_bucket_count = (const_capacity / LOAD_FACTOR as isize) as i32;
            let const_data_table_length =
                (const_capacity as i32).wrapping_mul(OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE);
            let const_data_table_start_index =
                OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_index().wrapping_add(const_bucket_count);
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"Fill the buckets with kNotFound (constant capacity).".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_175_VALUE.p() }),
                ),
            );
            for i in 0..const_bucket_count {
                Self::unsafe_store_fixed_array_element_object(
                    this,
                    TNode::<FixedArray>::from_t_node_ordered_hash_map(table),
                    OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_index().wrapping_add(i),
                    TNode::<Object>::from_t_node_smi(not_found_sentinel),
                    barrier_mode,
                );
            }
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"Fill the data table with undefined (constant capacity).".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1495_VALUE.p() }),
                ),
            );
            for i in 0..const_data_table_length {
                Self::unsafe_store_fixed_array_element_object(
                    this,
                    TNode::<FixedArray>::from_t_node_ordered_hash_map(table),
                    const_data_table_start_index.wrapping_add(i),
                    TNode::<Object>::from_t_node_undefined_read_only(Self::undefined_constant(this)),
                    barrier_mode,
                );
            }
        } else {
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"Fill the buckets with kNotFound.".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1644_VALUE.p() }),
                ),
            );
            let buckets_start_address = CodeAssembler::int_ptr_add(
                this as *mut CodeAssembler,
                object_address,
                CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                        OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_index(),
                    )
                    .wrapping_sub(HEAP_OBJECT_TAG) as isize,
                ),
            );
            let buckets_end_address = CodeAssembler::int_ptr_add(
                this as *mut CodeAssembler,
                buckets_start_address,
                Self::times_tagged_size(this, bucket_count),
            );
            Self::store_fields_no_write_barrier(
                this,
                buckets_start_address,
                buckets_end_address,
                TNode::<Object>::from_t_node_smi(not_found_sentinel),
            );
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"Fill the data table with undefined.".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1562_VALUE.p() }),
                ),
            );
            let data_start_address = buckets_end_address;
            let data_end_address = CodeAssembler::int_ptr_add(
                this as *mut CodeAssembler,
                object_address,
                CodeAssembler::int_ptr_add(
                    this as *mut CodeAssembler,
                    CodeAssembler::int_ptr_constant(
                        this as *mut CodeAssembler,
                        FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG) as isize,
                    ),
                    Self::times_tagged_size(this, fixed_array_length),
                ),
            );
            Self::store_fields_no_write_barrier(
                this,
                data_start_address,
                data_end_address,
                TNode::<Object>::from_t_node_undefined_read_only(Self::undefined_constant(this)),
            );
        }
        table
    }

    pub unsafe fn allocate_ordered_hash_table_with_capacity_ordered_hash_set(
        this: *mut Self,
        capacity: TNode<IntPtrT>,
    ) -> TNode<OrderedHashSet> {
        let bucket_count = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            CodeAssembler::word_shr_word_t(
                this as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(capacity),
                TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    1,
                )),
            ),
        );
        let data_table_length = CodeAssembler::int_ptr_mul(
            this as *mut CodeAssembler,
            capacity,
            CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE as isize,
            ),
        );
        let data_table_start_index = CodeAssembler::int_ptr_add(
            this as *mut CodeAssembler,
            CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                OrderedHashTable::<OrderedHashSet, 1>::hash_table_start_index() as isize,
            ),
            bucket_count,
        );
        let fixed_array_length =
            CodeAssembler::int_ptr_add(this as *mut CodeAssembler, data_table_start_index, data_table_length);
        // Allocate the table and add the proper map.
        let elements_kind = ElementsKind::HOLEY_ELEMENTS;
        let fixed_array_map = CodeAssembler::heap_constant_no_hole::<Map>(
            this as *mut CodeAssembler,
            OrderedHashSet::get_map(Isolate::roots_table(CodeAssembler::isolate(this as *const CodeAssembler))),
        );
        let table = <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_ordered_hash_set_t_node(
            &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                this as *mut CodeAssembler,
                Self::allocate_fixed_array_int_ptr_t(
                    this,
                    elements_kind,
                    fixed_array_length,
                    <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                    optional::<TNode<Map>>::from_v_ref(fixed_array_map),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"Initialize the OrderedHashTable fields.".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_436_VALUE.p() }),
            ),
        );
        let barrier_mode = WriteBarrierMode::SKIP_WRITE_BARRIER;
        Self::unsafe_store_fixed_array_element_object(
            this,
            TNode::<FixedArray>::from_t_node_ordered_hash_set(table),
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements_index::<{ OrderedHashSet::PREFIX_SIZE }>(),
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 0)),
            barrier_mode,
        );
        Self::unsafe_store_fixed_array_element_object(
            this,
            TNode::<FixedArray>::from_t_node_ordered_hash_set(table),
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements_index::<{ OrderedHashSet::PREFIX_SIZE }>(
            ),
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 0)),
            barrier_mode,
        );
        Self::unsafe_store_fixed_array_element_object(
            this,
            TNode::<FixedArray>::from_t_node_ordered_hash_set(table),
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets_index::<{ OrderedHashSet::PREFIX_SIZE }>(),
            TNode::<Object>::from_t_node_smi(Self::smi_from_int_ptr(this, bucket_count)),
            barrier_mode,
        );
        let object_address = CodeAssembler::bitcast_tagged_to_word(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_ordered_hash_set(table),
        );
        let not_found_sentinel = CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, NOT_FOUND);
        let mut const_capacity: isize = 0;
        if CodeAssembler::try_to_int_ptr_constant_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node_int_ptr_t(capacity),
            &raw mut const_capacity,
        ) && const_capacity == INITIAL_CAPACITY as isize
        {
            let const_bucket_count = (const_capacity / LOAD_FACTOR as isize) as i32;
            let const_data_table_length =
                (const_capacity as i32).wrapping_mul(OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE);
            let const_data_table_start_index =
                OrderedHashTable::<OrderedHashSet, 1>::hash_table_start_index().wrapping_add(const_bucket_count);
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"Fill the buckets with kNotFound (constant capacity).".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_213_VALUE.p() }),
                ),
            );
            for i in 0..const_bucket_count {
                Self::unsafe_store_fixed_array_element_object(
                    this,
                    TNode::<FixedArray>::from_t_node_ordered_hash_set(table),
                    OrderedHashTable::<OrderedHashSet, 1>::hash_table_start_index().wrapping_add(i),
                    TNode::<Object>::from_t_node_smi(not_found_sentinel),
                    barrier_mode,
                );
            }
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"Fill the data table with undefined (constant capacity).".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1614_VALUE.p() }),
                ),
            );
            for i in 0..const_data_table_length {
                Self::unsafe_store_fixed_array_element_object(
                    this,
                    TNode::<FixedArray>::from_t_node_ordered_hash_set(table),
                    const_data_table_start_index.wrapping_add(i),
                    TNode::<Object>::from_t_node_undefined_read_only(Self::undefined_constant(this)),
                    barrier_mode,
                );
            }
        } else {
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"Fill the buckets with kNotFound.".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_638_VALUE.p() }),
                ),
            );
            let buckets_start_address = CodeAssembler::int_ptr_add(
                this as *mut CodeAssembler,
                object_address,
                CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                        OrderedHashTable::<OrderedHashSet, 1>::hash_table_start_index(),
                    )
                    .wrapping_sub(HEAP_OBJECT_TAG) as isize,
                ),
            );
            let buckets_end_address = CodeAssembler::int_ptr_add(
                this as *mut CodeAssembler,
                buckets_start_address,
                Self::times_tagged_size(this, bucket_count),
            );
            Self::store_fields_no_write_barrier(
                this,
                buckets_start_address,
                buckets_end_address,
                TNode::<Object>::from_t_node_smi(not_found_sentinel),
            );
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"Fill the data table with undefined.".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1286_VALUE.p() }),
                ),
            );
            let data_start_address = buckets_end_address;
            let data_end_address = CodeAssembler::int_ptr_add(
                this as *mut CodeAssembler,
                object_address,
                CodeAssembler::int_ptr_add(
                    this as *mut CodeAssembler,
                    CodeAssembler::int_ptr_constant(
                        this as *mut CodeAssembler,
                        FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG) as isize,
                    ),
                    Self::times_tagged_size(this, fixed_array_length),
                ),
            );
            Self::store_fields_no_write_barrier(
                this,
                data_start_address,
                data_end_address,
                TNode::<Object>::from_t_node_undefined_read_only(Self::undefined_constant(this)),
            );
        }
        table
    }

    pub unsafe fn allocate_ordered_hash_table_with_capacity_ordered_name_dictionary(
        this: *mut Self,
        capacity: TNode<IntPtrT>,
    ) -> TNode<OrderedNameDictionary> {
        let bucket_count = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            CodeAssembler::word_shr_word_t(
                this as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(capacity),
                TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    1,
                )),
            ),
        );
        let data_table_length = CodeAssembler::int_ptr_mul(
            this as *mut CodeAssembler,
            capacity,
            CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                OrderedHashTable::<OrderedNameDictionary, 3>::ENTRY_SIZE as isize,
            ),
        );
        let data_table_start_index = CodeAssembler::int_ptr_add(
            this as *mut CodeAssembler,
            CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                OrderedHashTable::<OrderedNameDictionary, 3>::hash_table_start_index() as isize,
            ),
            bucket_count,
        );
        let fixed_array_length =
            CodeAssembler::int_ptr_add(this as *mut CodeAssembler, data_table_start_index, data_table_length);
        // Allocate the table and add the proper map.
        let elements_kind = ElementsKind::HOLEY_ELEMENTS;
        let fixed_array_map = CodeAssembler::heap_constant_no_hole::<Map>(
            this as *mut CodeAssembler,
            OrderedNameDictionary::get_map(Isolate::roots_table(CodeAssembler::isolate(this as *const CodeAssembler))),
        );
        let table = <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_ordered_name_dictionary_t_node(
            &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                this as *mut CodeAssembler,
                Self::allocate_fixed_array_int_ptr_t(
                    this,
                    elements_kind,
                    fixed_array_length,
                    <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                    optional::<TNode<Map>>::from_v_ref(fixed_array_map),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"Initialize the OrderedHashTable fields.".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1342_VALUE.p() }),
            ),
        );
        let barrier_mode = WriteBarrierMode::SKIP_WRITE_BARRIER;
        Self::unsafe_store_fixed_array_element_object(
            this,
            TNode::<FixedArray>::from_t_node_ordered_name_dictionary(table),
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements_index::<
                { OrderedNameDictionary::PREFIX_SIZE },
            >(),
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 0)),
            barrier_mode,
        );
        Self::unsafe_store_fixed_array_element_object(
            this,
            TNode::<FixedArray>::from_t_node_ordered_name_dictionary(table),
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_deleted_elements_index::<
                { OrderedNameDictionary::PREFIX_SIZE },
            >(),
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 0)),
            barrier_mode,
        );
        Self::unsafe_store_fixed_array_element_object(
            this,
            TNode::<FixedArray>::from_t_node_ordered_name_dictionary(table),
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets_index::<
                { OrderedNameDictionary::PREFIX_SIZE },
            >(),
            TNode::<Object>::from_t_node_smi(Self::smi_from_int_ptr(this, bucket_count)),
            barrier_mode,
        );
        let object_address = CodeAssembler::bitcast_tagged_to_word(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_ordered_name_dictionary(table),
        );
        let not_found_sentinel = CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, NOT_FOUND);
        let mut const_capacity: isize = 0;
        if CodeAssembler::try_to_int_ptr_constant_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node_int_ptr_t(capacity),
            &raw mut const_capacity,
        ) && const_capacity == INITIAL_CAPACITY as isize
        {
            let const_bucket_count = (const_capacity / LOAD_FACTOR as isize) as i32;
            let const_data_table_length =
                (const_capacity as i32).wrapping_mul(OrderedHashTable::<OrderedNameDictionary, 3>::ENTRY_SIZE);
            let const_data_table_start_index =
                OrderedHashTable::<OrderedNameDictionary, 3>::hash_table_start_index().wrapping_add(const_bucket_count);
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"Fill the buckets with kNotFound (constant capacity).".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1192_VALUE.p() }),
                ),
            );
            for i in 0..const_bucket_count {
                Self::unsafe_store_fixed_array_element_object(
                    this,
                    TNode::<FixedArray>::from_t_node_ordered_name_dictionary(table),
                    OrderedHashTable::<OrderedNameDictionary, 3>::hash_table_start_index().wrapping_add(i),
                    TNode::<Object>::from_t_node_smi(not_found_sentinel),
                    barrier_mode,
                );
            }
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"Fill the data table with undefined (constant capacity).".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1634_VALUE.p() }),
                ),
            );
            for i in 0..const_data_table_length {
                Self::unsafe_store_fixed_array_element_object(
                    this,
                    TNode::<FixedArray>::from_t_node_ordered_name_dictionary(table),
                    const_data_table_start_index.wrapping_add(i),
                    TNode::<Object>::from_t_node_undefined_read_only(Self::undefined_constant(this)),
                    barrier_mode,
                );
            }
        } else {
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"Fill the buckets with kNotFound.".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_201_VALUE.p() }),
                ),
            );
            let buckets_start_address = CodeAssembler::int_ptr_add(
                this as *mut CodeAssembler,
                object_address,
                CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(OrderedHashTable::<
                        OrderedNameDictionary,
                        3,
                    >::hash_table_start_index(
                    ))
                    .wrapping_sub(HEAP_OBJECT_TAG) as isize,
                ),
            );
            let buckets_end_address = CodeAssembler::int_ptr_add(
                this as *mut CodeAssembler,
                buckets_start_address,
                Self::times_tagged_size(this, bucket_count),
            );
            Self::store_fields_no_write_barrier(
                this,
                buckets_start_address,
                buckets_end_address,
                TNode::<Object>::from_t_node_smi(not_found_sentinel),
            );
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"Fill the data table with undefined.".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_302_VALUE.p() }),
                ),
            );
            let data_start_address = buckets_end_address;
            let data_end_address = CodeAssembler::int_ptr_add(
                this as *mut CodeAssembler,
                object_address,
                CodeAssembler::int_ptr_add(
                    this as *mut CodeAssembler,
                    CodeAssembler::int_ptr_constant(
                        this as *mut CodeAssembler,
                        FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG) as isize,
                    ),
                    Self::times_tagged_size(this, fixed_array_length),
                ),
            );
            Self::store_fields_no_write_barrier(
                this,
                data_start_address,
                data_end_address,
                TNode::<Object>::from_t_node_undefined_read_only(Self::undefined_constant(this)),
            );
        }
        table
    }

    pub unsafe fn allocate_fixed_array_int_ptr_t(
        this: *mut Self,
        kind: ElementsKind,
        capacity: TNode<IntPtrT>,
        mut flags: Flags<AllocationFlag, u8>,
        mut fixed_array_map: optional<TNode<Map>>,
    ) -> TNode<FixedArrayBase> {
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"AllocateFixedArray".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_191_VALUE.p() }),
            ),
        );
        let max_length = FixedArray::MAX_LENGTH as isize;
        let mut capacity_constant: isize = 0;
        if Self::to_parameter_constant_int_ptr_t(this, capacity, &raw mut capacity_constant) {
            let _cmp = cmp_le_impl_isize(capacity_constant, max_length);
            rt::check!(_cmp, v8_fatal, c"capacity_constant <= kMaxLength");
        } else {
            rt::object!(
                if_out_of_memory =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                next = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            CodeAssembler::branch_integral_t(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(Self::int_ptr_or_smi_greater_than_int_ptr_t(
                    this,
                    capacity,
                    Self::int_ptr_or_smi_constant_int_ptr_t(this, max_length as i32),
                )),
                if_out_of_memory,
                next,
                BranchHint::None,
            );
            Self::bind(this, if_out_of_memory);
            CodeAssembler::call_runtime::<Object>(
                this as *mut CodeAssembler,
                FunctionId::FatalProcessOutOfMemoryInvalidArrayLength,
                TNode::<Object>::from_t_node_smi(Self::no_context_constant(this)),
            );
            CodeAssembler::unreachable(this as *mut CodeAssembler);
            Self::bind(this, next);
        }
        let total_size = Self::get_fixed_array_allocation_size::<IntPtrT>(this, capacity, kind);
        if Self::is_double_elements_kind(this, kind) {
            <Flags<AllocationFlag, u8>>::bitor_assign(&raw mut flags, AllocationFlag::DoubleAlignment);
        }
        let array = Self::allocate(this, total_size, flags);
        if fixed_array_map.to_bool() {
            // Conservatively only skip the write barrier if there are no allocation
            // flags, this ensures that the object hasn't ended up in LOS. Note that the
            // fixed array map is currently always immortal and technically wouldn't
            // need the write barrier even in LOS, but it's better to not take chances
            // in case this invariant changes later, since it's difficult to enforce
            // locally here.
            if flags.eq_2(AllocationFlag::None) {
                Self::store_map_no_write_barrier_map(
                    this,
                    array,
                    *optional::<TNode<Map>>::deref_mut(&raw mut fixed_array_map),
                );
            } else {
                Self::store_map(this, array, *optional::<TNode<Map>>::deref_mut(&raw mut fixed_array_map));
            }
        } else {
            let map_index: RootIndex = if Self::is_double_elements_kind(this, kind) {
                RootIndex::FixedDoubleArrayMap
            } else {
                RootIndex::FixedArrayMap
            };
            Self::store_map_no_write_barrier(this, array, map_index);
        }
        Self::store_object_field_no_write_barrier_i32::<Uint32T, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            this,
            array,
            FixedArrayBase::LENGTH_OFFSET,
            CodeAssembler::unsigned(
                this as *mut CodeAssembler,
                TNode::<Word32T>::from_t_node_int32_t(Self::truncate_int_ptr_to_int32(this, capacity)),
            ),
        );
        CodeAssembler::unchecked_cast_t_node::<HeapObject, FixedArrayBase>(this as *mut CodeAssembler, array)
    }

    pub unsafe fn allocate_fixed_array_smi(
        this: *mut Self,
        kind: ElementsKind,
        capacity: TNode<Smi>,
        mut flags: Flags<AllocationFlag, u8>,
        mut fixed_array_map: optional<TNode<Map>>,
    ) -> TNode<FixedArrayBase> {
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"AllocateFixedArray".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1450_VALUE.p() }),
            ),
        );
        let max_length = FixedArray::MAX_LENGTH as isize;
        let mut capacity_constant: isize = 0;
        if Self::to_parameter_constant(this, capacity, &raw mut capacity_constant) {
            let _cmp = cmp_le_impl_isize(capacity_constant, max_length);
            rt::check!(_cmp, v8_fatal, c"capacity_constant <= kMaxLength");
        } else {
            rt::object!(
                if_out_of_memory =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                next = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            CodeAssembler::branch_integral_t(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(Self::int_ptr_or_smi_greater_than(
                    this,
                    capacity,
                    Self::int_ptr_or_smi_constant(this, max_length as i32),
                )),
                if_out_of_memory,
                next,
                BranchHint::None,
            );
            Self::bind(this, if_out_of_memory);
            CodeAssembler::call_runtime::<Object>(
                this as *mut CodeAssembler,
                FunctionId::FatalProcessOutOfMemoryInvalidArrayLength,
                TNode::<Object>::from_t_node_smi(Self::no_context_constant(this)),
            );
            CodeAssembler::unreachable(this as *mut CodeAssembler);
            Self::bind(this, next);
        }
        let total_size = Self::get_fixed_array_allocation_size::<Smi>(this, capacity, kind);
        if Self::is_double_elements_kind(this, kind) {
            <Flags<AllocationFlag, u8>>::bitor_assign(&raw mut flags, AllocationFlag::DoubleAlignment);
        }
        let array = Self::allocate(this, total_size, flags);
        if fixed_array_map.to_bool() {
            // Conservatively only skip the write barrier if there are no allocation
            // flags, this ensures that the object hasn't ended up in LOS. Note that the
            // fixed array map is currently always immortal and technically wouldn't
            // need the write barrier even in LOS, but it's better to not take chances
            // in case this invariant changes later, since it's difficult to enforce
            // locally here.
            if flags.eq_2(AllocationFlag::None) {
                Self::store_map_no_write_barrier_map(
                    this,
                    array,
                    *optional::<TNode<Map>>::deref_mut(&raw mut fixed_array_map),
                );
            } else {
                Self::store_map(this, array, *optional::<TNode<Map>>::deref_mut(&raw mut fixed_array_map));
            }
        } else {
            let map_index: RootIndex = if Self::is_double_elements_kind(this, kind) {
                RootIndex::FixedDoubleArrayMap
            } else {
                RootIndex::FixedArrayMap
            };
            Self::store_map_no_write_barrier(this, array, map_index);
        }
        Self::store_object_field_no_write_barrier_i32::<Uint32T, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            this,
            array,
            FixedArrayBase::LENGTH_OFFSET,
            Self::positive_smi_to_uint32(this, capacity),
        );
        CodeAssembler::unchecked_cast_t_node::<HeapObject, FixedArrayBase>(this as *mut CodeAssembler, array)
    }

    /// Copies |length_in_tagged| tagged values from |src_object| + |src_offset| to
    /// |dst_object| + |dst_offset|. Offsets are measured from the start of the
    /// object (use offsetof).
    ///
    /// The elements type |T| may be Object or Smi (the latter ignores mode and
    /// always skips the barrier).
    pub unsafe fn copy_range_object(
        this: *mut Self,
        dst_object: TNode<HeapObject>,
        dst_offset: i32,
        src_object: TNode<HeapObject>,
        src_offset: i32,
        length_in_tagged: TNode<IntPtrT>,
        mode: WriteBarrierMode,
    ) {
        let barrier_mode = mode;
        // TODO(jgruber): This could be a lot more involved (e.g. better code when
        // write barriers can be skipped). Extend as needed.
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
            Self::build_fast_loop(
                this,
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0),
                length_in_tagged,
                {
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<CopyRangeClosureObject>(
                        t.p(),
                        CopyRangeClosureObject {
                            this_: this,
                            src_offset,
                            src_object,
                            dst_offset,
                            barrier_mode,
                            dst_object,
                        },
                    );
                    t.live()
                },
                1,
                Self::LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
    }

    pub unsafe fn copy_range_smi(
        this: *mut Self,
        dst_object: TNode<HeapObject>,
        dst_offset: i32,
        src_object: TNode<HeapObject>,
        src_offset: i32,
        length_in_tagged: TNode<IntPtrT>,
        mode: WriteBarrierMode,
    ) {
        // TODO(jgruber): This could be a lot more involved (e.g. better code when
        // write barriers can be skipped). Extend as needed.
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
            Self::build_fast_loop(
                this,
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0),
                length_in_tagged,
                {
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<CopyRangeClosureSmi>(
                        t.p(),
                        CopyRangeClosureSmi { this_: this, src_offset, src_object, dst_offset, dst_object },
                    );
                    t.live()
                },
                1,
                Self::LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyRangeClosureObject {
    pub this_: *mut CodeStubAssembler,
    pub src_offset: i32,
    pub src_object: TNode<HeapObject>,
    pub dst_offset: i32,
    pub barrier_mode: WriteBarrierMode,
    pub dst_object: TNode<HeapObject>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyRangeClosureSmi {
    pub this_: *mut CodeStubAssembler,
    pub src_offset: i32,
    pub src_object: TNode<HeapObject>,
    pub dst_offset: i32,
    pub dst_object: TNode<HeapObject>,
}

impl CopyRangeClosureObject {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let current_src_offset = CodeAssembler::int_ptr_add(
            (*this).this_ as *mut CodeAssembler,
            CodeStubAssembler::times_tagged_size((*this).this_, index),
            CodeAssembler::int_ptr_constant((*this).this_ as *mut CodeAssembler, (*this).src_offset as isize),
        );
        let value =
            CodeStubAssembler::load_copy_range_element::<Object>((*this).this_, (*this).src_object, current_src_offset);
        let current_dst_offset = CodeAssembler::int_ptr_add(
            (*this).this_ as *mut CodeAssembler,
            CodeStubAssembler::times_tagged_size((*this).this_, index),
            CodeAssembler::int_ptr_constant((*this).this_ as *mut CodeAssembler, (*this).dst_offset as isize),
        );
        if matches!((*this).barrier_mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            CodeStubAssembler::store_object_field_no_write_barrier::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
                (*this).this_,
                (*this).dst_object,
                current_dst_offset,
                value,
            );
        } else {
            CodeStubAssembler::store_object_field_int_ptr_t_object(
                (*this).this_,
                (*this).dst_object,
                current_dst_offset,
                value,
            );
        }
    }
}

impl CopyRangeClosureSmi {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let current_src_offset = CodeAssembler::int_ptr_add(
            (*this).this_ as *mut CodeAssembler,
            CodeStubAssembler::times_tagged_size((*this).this_, index),
            CodeAssembler::int_ptr_constant((*this).this_ as *mut CodeAssembler, (*this).src_offset as isize),
        );
        let value =
            CodeStubAssembler::load_copy_range_element::<Smi>((*this).this_, (*this).src_object, current_src_offset);
        let current_dst_offset = CodeAssembler::int_ptr_add(
            (*this).this_ as *mut CodeAssembler,
            CodeStubAssembler::times_tagged_size((*this).this_, index),
            CodeAssembler::int_ptr_constant((*this).this_ as *mut CodeAssembler, (*this).dst_offset as isize),
        );
        if WriteBarrierMode::SKIP_WRITE_BARRIER == WriteBarrierMode::SKIP_WRITE_BARRIER {
            CodeStubAssembler::store_object_field_no_write_barrier::<
                Smi,
                { MachineRepresentationOf::<Smi>::VALUE as u8 },
            >((*this).this_, (*this).dst_object, current_dst_offset, value);
        } else {
            CodeStubAssembler::store_object_field_int_ptr_t(
                (*this).this_,
                (*this).dst_object,
                current_dst_offset,
                value,
            );
        }
    }
}

impl CodeStubAssembler {
    /// Grows elements capacity of given object. Returns new elements.
    pub unsafe fn grow_elements_capacity(
        this: *mut Self,
        object: TNode<HeapObject>,
        elements: TNode<FixedArrayBase>,
        from_kind: ElementsKind,
        to_kind: ElementsKind,
        capacity: TNode<IntPtrT>,
        new_capacity: TNode<IntPtrT>,
        bailout: *mut CodeAssemblerLabel,
    ) -> TNode<FixedArrayBase> {
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"[ GrowElementsCapacity".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1733_VALUE.p() }),
            ),
        );
        // If size of the allocation for the new capacity doesn't fit in a page
        // that we can bump-pointer allocate from, fall back to the runtime.
        let max_size = FixedArrayBase::get_max_length_for_new_space_allocation(to_kind);
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(Self::uint_ptr_or_smi_greater_than_or_equal(
                this,
                new_capacity,
                Self::int_ptr_or_smi_constant_int_ptr_t(this, max_size),
            )),
            bailout,
            GotoHint::None,
        );
        // Allocate the new backing store.
        let new_elements = Self::allocate_fixed_array_int_ptr_t(
            this,
            to_kind,
            new_capacity,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            optional::<TNode<Map>>::from_nullopt_t(NULLOPT),
        );
        // Copy the elements from the old elements store to the new.
        // The size-check above guarantees that the |new_elements| is allocated
        // in new space so we can skip the write barrier.
        Self::copy_fixed_array_elements_elements_kind(
            this,
            from_kind,
            elements,
            to_kind,
            new_elements,
            capacity,
            new_capacity,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Self::store_object_field_object(
            this,
            object,
            offset_of!(JSObject, elements) as i32,
            TNode::<Object>::from_t_node_fixed_array_base(new_elements),
        );
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"] GrowElementsCapacity".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1950_VALUE.p() }),
            ),
        );
        new_elements
    }

    pub unsafe fn tagged_to_word32_or_bigint_impl_to_number(
        this: *mut Self,
        context: TNode<Context>,
        mut value: TNode<Object>,
        if_number: *mut CodeAssemblerLabel,
        var_word32: *mut TypedCodeAssemblerVariable<Word32T>,
        is_known_tagged_pointer: StrongAlias<IsKnownTaggedPointerTag, bool>,
        feedback: *const FeedbackValues,
        if_bigint: *mut CodeAssemblerLabel,
        if_bigint64: *mut CodeAssemblerLabel,
        var_maybe_bigint: *mut TypedCodeAssemblerVariable<BigInt>,
    ) {
        // We might need to loop after conversion.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(value, this as *mut CodeAssembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(this as *mut CodeAssembler)
        );
        Self::overwrite_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::None as i32);
        let mut loop_vars = CodeAssemblerVariableList::with_list(
            initializer_list::of(&[var_value as *mut CodeAssemblerVariable]),
            CodeAssembler::zone(this as *const CodeAssembler),
        );
        if !(*feedback).var_feedback.is_null() {
            CodeAssemblerVariableList::push_back(
                &raw mut loop_vars,
                &mut ((*feedback).var_feedback as *mut CodeAssemblerVariable),
            );
        }
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variables(
                this as *mut CodeAssembler,
                &raw const loop_vars,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        if !*StrongAlias::<IsKnownTaggedPointerTag, bool>::to_bool(&raw const is_known_tagged_pointer) {
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(Self::tagged_is_not_smi(
                    this,
                    TNode::<MaybeObject>::from_t_node_object(value),
                )),
                loop_,
                GotoHint::None,
            );
            // {value} is a Smi.
            TypedCodeAssemblerVariable::<Word32T>::assign(
                var_word32,
                TNode::<Word32T>::from_t_node_int32_t(Self::smi_to_int32(this, cast_3!(this, value))),
            );
            Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::SignedSmall as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, if_number);
        } else {
            CodeAssembler::goto(this as *mut CodeAssembler, loop_);
        }
        Self::bind(this, loop_);
        {
            value = TypedCodeAssemblerVariable::<Object>::value(var_value);
            rt::object!(
                not_smi =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_heap_number =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_oddball =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                maybe_bigint64 =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_bigint =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                check_if_smi =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            let value_heap_object = cast!(this, value);
            let map = Self::load_map(this, value_heap_object);
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(Self::is_heap_number_map(
                    this,
                    TNode::<Object>::from_t_node_map(map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1551_VALUE.p() }),
                )),
                is_heap_number,
                GotoHint::None,
            );
            let instance_type = Self::load_map_instance_type(this, map);
            if ObjectConversion::ToNumber == ObjectConversion::ToNumeric {
                if CodeAssembler::is64(this as *const CodeAssembler) && !if_bigint64.is_null() {
                    CodeAssembler::goto_if(
                        this as *mut CodeAssembler,
                        TNode::<IntegralT>::from_t_node(Self::is_bigint_instance_type(
                            this,
                            TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                        )),
                        maybe_bigint64,
                        GotoHint::None,
                    );
                } else {
                    CodeAssembler::goto_if(
                        this as *mut CodeAssembler,
                        TNode::<IntegralT>::from_t_node(Self::is_bigint_instance_type(
                            this,
                            TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                        )),
                        is_bigint,
                        GotoHint::None,
                    );
                }
            }
            // Not HeapNumber (or BigInt if conversion == ToNumeric).
            if !(*feedback).var_feedback.is_null() {
                // We do not require an Or with earlier feedback here because once we
                // convert the value to a Numeric, we cannot reach this path. We can
                // only reach this path on the first pass when the feedback is None.
            }
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(Self::instance_type_equal(
                    this,
                    TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                    instance_types::ODDBALL_TYPE as i32,
                )),
                is_oddball,
                GotoHint::None,
            );
            // Not an oddball either -> convert.
            let builtin: Builtin = if ObjectConversion::ToNumber == ObjectConversion::ToNumeric {
                builtin::NonNumberToNumeric
            } else {
                builtin::NonNumberToNumber
            };
            if !(*feedback).var_feedback.is_null() {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        this as *mut CodeAssembler,
                        if_exception,
                        var_exception
                    )
                );
                TypedCodeAssemblerVariable::<Object>::assign(
                    var_value,
                    CodeAssembler::call_builtin_object::<Object>(
                        this as *mut CodeAssembler,
                        builtin,
                        TNode::<Object>::from_t_node_context(context),
                        value,
                    ),
                );
            } else {
                TypedCodeAssemblerVariable::<Object>::assign(
                    var_value,
                    CodeAssembler::call_builtin_object::<Object>(
                        this as *mut CodeAssembler,
                        builtin,
                        TNode::<Object>::from_t_node_context(context),
                        value,
                    ),
                );
            }
            Self::overwrite_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::Any as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, check_if_smi);
            if !(*feedback).var_feedback.is_null() {
                Self::bind(this, if_exception);
                if !(*feedback).feedback_updater.is_null() {
                    function::<*const __policy_storage, *mut TNode<Smi>>::call(
                        (*feedback).feedback_updater,
                        CodeAssembler::smi_constant_binary_operation_feedback_type(
                            this as *mut CodeAssembler,
                            BinaryOperationFeedbackType::Any,
                        ),
                    );
                } else {
                    Self::update_feedback_heap_object(
                        this,
                        CodeAssembler::smi_constant_binary_operation_feedback_type(
                            this as *mut CodeAssembler,
                            BinaryOperationFeedbackType::Any,
                        ),
                        function_2::<TNode<HeapObject>>::call((*feedback).maybe_feedback_vector),
                        *(*feedback).slot,
                        (*feedback).update_mode,
                    );
                }
                CodeAssembler::call_runtime_object_function_id_2::<Object>(
                    this as *mut CodeAssembler,
                    FunctionId::ReThrow,
                    TNode::<Object>::from_t_node_context(context),
                    TypedCodeAssemblerVariable::<Object>::value(var_exception),
                );
                CodeAssembler::unreachable(this as *mut CodeAssembler);
            }
            Self::bind(this, is_oddball);
            TypedCodeAssemblerVariable::<Object>::assign(
                var_value,
                Self::load_object_field(this, value_heap_object, offset_of!(Oddball, to_number) as i32),
            );
            Self::overwrite_feedback(
                this,
                (*feedback).var_feedback,
                BinaryOperationFeedbackType::NumberOrOddball as i32,
            );
            CodeAssembler::goto(this as *mut CodeAssembler, check_if_smi);
            Self::bind(this, is_heap_number);
            TypedCodeAssemblerVariable::<Word32T>::assign(
                var_word32,
                TNode::<Word32T>::from_t_node_int32_t(Self::truncate_heap_number_value_to_word32(
                    this,
                    <CodeAssemblerCheckedNode<Object, true>>::to_heap_number_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        this as *mut CodeAssembler,
                        value,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
            );
            Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::Number as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, if_number);
            if ObjectConversion::ToNumber == ObjectConversion::ToNumeric {
                if CodeAssembler::is64(this as *const CodeAssembler) && !if_bigint64.is_null() {
                    Self::bind(this, maybe_bigint64);
                    Self::goto_if_large_bigint(
                        this,
                        <CodeAssemblerCheckedNode<Object, true>>::to_bigint_t_node(&mut CodeAssembler::cast_t_node::<
                            Object,
                        >(
                            this as *mut CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        )),
                        is_bigint,
                    );
                    if !var_maybe_bigint.is_null() {
                        TypedCodeAssemblerVariable::<BigInt>::assign(
                            var_maybe_bigint,
                            <CodeAssemblerCheckedNode<Object, true>>::to_bigint_t_node(
                                &mut CodeAssembler::cast_t_node::<Object>(
                                    this as *mut CodeAssembler,
                                    value,
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        );
                    }
                    Self::combine_feedback(
                        this,
                        (*feedback).var_feedback,
                        BinaryOperationFeedbackType::BigInt64 as i32,
                    );
                    CodeAssembler::goto(this as *mut CodeAssembler, if_bigint64);
                }
                Self::bind(this, is_bigint);
                if !var_maybe_bigint.is_null() {
                    TypedCodeAssemblerVariable::<BigInt>::assign(
                        var_maybe_bigint,
                        <CodeAssemblerCheckedNode<Object, true>>::to_bigint_t_node(&mut CodeAssembler::cast_t_node::<
                            Object,
                        >(
                            this as *mut CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        )),
                    );
                }
                Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::BigInt as i32);
                CodeAssembler::goto(this as *mut CodeAssembler, if_bigint);
            }
            Self::bind(this, check_if_smi);
            value = TypedCodeAssemblerVariable::<Object>::value(var_value);
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(Self::tagged_is_not_smi(
                    this,
                    TNode::<MaybeObject>::from_t_node_object(value),
                )),
                loop_,
                GotoHint::None,
            );
            // {value} is a Smi.
            TypedCodeAssemblerVariable::<Word32T>::assign(
                var_word32,
                TNode::<Word32T>::from_t_node_int32_t(Self::smi_to_int32(this, cast_3!(this, value))),
            );
            Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::SignedSmall as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, if_number);
        }
    }

    pub unsafe fn tagged_to_word32_or_bigint_impl_to_numeric(
        this: *mut Self,
        context: TNode<Context>,
        mut value: TNode<Object>,
        if_number: *mut CodeAssemblerLabel,
        var_word32: *mut TypedCodeAssemblerVariable<Word32T>,
        is_known_tagged_pointer: StrongAlias<IsKnownTaggedPointerTag, bool>,
        feedback: *const FeedbackValues,
        if_bigint: *mut CodeAssemblerLabel,
        if_bigint64: *mut CodeAssemblerLabel,
        var_maybe_bigint: *mut TypedCodeAssemblerVariable<BigInt>,
    ) {
        // We might need to loop after conversion.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(value, this as *mut CodeAssembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(this as *mut CodeAssembler)
        );
        Self::overwrite_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::None as i32);
        let mut loop_vars = CodeAssemblerVariableList::with_list(
            initializer_list::of(&[var_value as *mut CodeAssemblerVariable]),
            CodeAssembler::zone(this as *const CodeAssembler),
        );
        if !(*feedback).var_feedback.is_null() {
            CodeAssemblerVariableList::push_back(
                &raw mut loop_vars,
                &mut ((*feedback).var_feedback as *mut CodeAssemblerVariable),
            );
        }
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variables(
                this as *mut CodeAssembler,
                &raw const loop_vars,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        if !*StrongAlias::<IsKnownTaggedPointerTag, bool>::to_bool(&raw const is_known_tagged_pointer) {
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(Self::tagged_is_not_smi(
                    this,
                    TNode::<MaybeObject>::from_t_node_object(value),
                )),
                loop_,
                GotoHint::None,
            );
            // {value} is a Smi.
            TypedCodeAssemblerVariable::<Word32T>::assign(
                var_word32,
                TNode::<Word32T>::from_t_node_int32_t(Self::smi_to_int32(this, cast_3!(this, value))),
            );
            Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::SignedSmall as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, if_number);
        } else {
            CodeAssembler::goto(this as *mut CodeAssembler, loop_);
        }
        Self::bind(this, loop_);
        {
            value = TypedCodeAssemblerVariable::<Object>::value(var_value);
            rt::object!(
                not_smi =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_heap_number =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_oddball =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                maybe_bigint64 =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_bigint =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                check_if_smi =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            let value_heap_object = cast!(this, value);
            let map = Self::load_map(this, value_heap_object);
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(Self::is_heap_number_map(
                    this,
                    TNode::<Object>::from_t_node_map(map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1155_VALUE.p() }),
                )),
                is_heap_number,
                GotoHint::None,
            );
            let instance_type = Self::load_map_instance_type(this, map);
            if ObjectConversion::ToNumeric == ObjectConversion::ToNumeric {
                if CodeAssembler::is64(this as *const CodeAssembler) && !if_bigint64.is_null() {
                    CodeAssembler::goto_if(
                        this as *mut CodeAssembler,
                        TNode::<IntegralT>::from_t_node(Self::is_bigint_instance_type(
                            this,
                            TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                        )),
                        maybe_bigint64,
                        GotoHint::None,
                    );
                } else {
                    CodeAssembler::goto_if(
                        this as *mut CodeAssembler,
                        TNode::<IntegralT>::from_t_node(Self::is_bigint_instance_type(
                            this,
                            TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                        )),
                        is_bigint,
                        GotoHint::None,
                    );
                }
            }
            // Not HeapNumber (or BigInt if conversion == ToNumeric).
            if !(*feedback).var_feedback.is_null() {
                // We do not require an Or with earlier feedback here because once we
                // convert the value to a Numeric, we cannot reach this path. We can
                // only reach this path on the first pass when the feedback is None.
            }
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(Self::instance_type_equal(
                    this,
                    TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                    instance_types::ODDBALL_TYPE as i32,
                )),
                is_oddball,
                GotoHint::None,
            );
            // Not an oddball either -> convert.
            let builtin: Builtin = if ObjectConversion::ToNumeric == ObjectConversion::ToNumeric {
                builtin::NonNumberToNumeric
            } else {
                builtin::NonNumberToNumber
            };
            if !(*feedback).var_feedback.is_null() {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        this as *mut CodeAssembler,
                        if_exception,
                        var_exception
                    )
                );
                TypedCodeAssemblerVariable::<Object>::assign(
                    var_value,
                    CodeAssembler::call_builtin_object::<Object>(
                        this as *mut CodeAssembler,
                        builtin,
                        TNode::<Object>::from_t_node_context(context),
                        value,
                    ),
                );
            } else {
                TypedCodeAssemblerVariable::<Object>::assign(
                    var_value,
                    CodeAssembler::call_builtin_object::<Object>(
                        this as *mut CodeAssembler,
                        builtin,
                        TNode::<Object>::from_t_node_context(context),
                        value,
                    ),
                );
            }
            Self::overwrite_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::Any as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, check_if_smi);
            if !(*feedback).var_feedback.is_null() {
                Self::bind(this, if_exception);
                if !(*feedback).feedback_updater.is_null() {
                    function::<*const __policy_storage, *mut TNode<Smi>>::call(
                        (*feedback).feedback_updater,
                        CodeAssembler::smi_constant_binary_operation_feedback_type(
                            this as *mut CodeAssembler,
                            BinaryOperationFeedbackType::Any,
                        ),
                    );
                } else {
                    Self::update_feedback_heap_object(
                        this,
                        CodeAssembler::smi_constant_binary_operation_feedback_type(
                            this as *mut CodeAssembler,
                            BinaryOperationFeedbackType::Any,
                        ),
                        function_2::<TNode<HeapObject>>::call((*feedback).maybe_feedback_vector),
                        *(*feedback).slot,
                        (*feedback).update_mode,
                    );
                }
                CodeAssembler::call_runtime_object_function_id_2::<Object>(
                    this as *mut CodeAssembler,
                    FunctionId::ReThrow,
                    TNode::<Object>::from_t_node_context(context),
                    TypedCodeAssemblerVariable::<Object>::value(var_exception),
                );
                CodeAssembler::unreachable(this as *mut CodeAssembler);
            }
            Self::bind(this, is_oddball);
            TypedCodeAssemblerVariable::<Object>::assign(
                var_value,
                Self::load_object_field(this, value_heap_object, offset_of!(Oddball, to_number) as i32),
            );
            Self::overwrite_feedback(
                this,
                (*feedback).var_feedback,
                BinaryOperationFeedbackType::NumberOrOddball as i32,
            );
            CodeAssembler::goto(this as *mut CodeAssembler, check_if_smi);
            Self::bind(this, is_heap_number);
            TypedCodeAssemblerVariable::<Word32T>::assign(
                var_word32,
                TNode::<Word32T>::from_t_node_int32_t(Self::truncate_heap_number_value_to_word32(
                    this,
                    <CodeAssemblerCheckedNode<Object, true>>::to_heap_number_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        this as *mut CodeAssembler,
                        value,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
            );
            Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::Number as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, if_number);
            if ObjectConversion::ToNumeric == ObjectConversion::ToNumeric {
                if CodeAssembler::is64(this as *const CodeAssembler) && !if_bigint64.is_null() {
                    Self::bind(this, maybe_bigint64);
                    Self::goto_if_large_bigint(
                        this,
                        <CodeAssemblerCheckedNode<Object, true>>::to_bigint_t_node(&mut CodeAssembler::cast_t_node::<
                            Object,
                        >(
                            this as *mut CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        )),
                        is_bigint,
                    );
                    if !var_maybe_bigint.is_null() {
                        TypedCodeAssemblerVariable::<BigInt>::assign(
                            var_maybe_bigint,
                            <CodeAssemblerCheckedNode<Object, true>>::to_bigint_t_node(
                                &mut CodeAssembler::cast_t_node::<Object>(
                                    this as *mut CodeAssembler,
                                    value,
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        );
                    }
                    Self::combine_feedback(
                        this,
                        (*feedback).var_feedback,
                        BinaryOperationFeedbackType::BigInt64 as i32,
                    );
                    CodeAssembler::goto(this as *mut CodeAssembler, if_bigint64);
                }
                Self::bind(this, is_bigint);
                if !var_maybe_bigint.is_null() {
                    TypedCodeAssemblerVariable::<BigInt>::assign(
                        var_maybe_bigint,
                        <CodeAssemblerCheckedNode<Object, true>>::to_bigint_t_node(&mut CodeAssembler::cast_t_node::<
                            Object,
                        >(
                            this as *mut CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        )),
                    );
                }
                Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::BigInt as i32);
                CodeAssembler::goto(this as *mut CodeAssembler, if_bigint);
            }
            Self::bind(this, check_if_smi);
            value = TypedCodeAssemblerVariable::<Object>::value(var_value);
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(Self::tagged_is_not_smi(
                    this,
                    TNode::<MaybeObject>::from_t_node_object(value),
                )),
                loop_,
                GotoHint::None,
            );
            // {value} is a Smi.
            TypedCodeAssemblerVariable::<Word32T>::assign(
                var_word32,
                TNode::<Word32T>::from_t_node_int32_t(Self::smi_to_int32(this, cast_3!(this, value))),
            );
            Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::SignedSmall as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, if_number);
        }
    }

    /// Stores the details for the entry with the given key_index.
    /// |details| must be a Smi.
    pub unsafe fn store_details_by_key_index(
        this: *mut Self,
        container: TNode<NameDictionary>,
        key_index: TNode<IntPtrT>,
        details: TNode<Smi>,
    ) {
        let key_to_details_offset = (NameDictionary::ENTRY_DETAILS_INDEX - ENTRY_KEY_INDEX) * TAGGED_SIZE;
        Self::store_fixed_array_element_t_node::<IntPtrT>(
            this,
            TNode::<FixedArray>::from_t_node_name_dictionary(container),
            key_index,
            details,
            key_to_details_offset,
        );
    }

    /// Stores the value for the entry with the given key_index.
    pub unsafe fn store_value_by_key_index(
        this: *mut Self,
        container: TNode<NameDictionary>,
        key_index: TNode<IntPtrT>,
        value: TNode<Object>,
        write_barrier: WriteBarrierMode,
    ) {
        let key_to_value_offset = (NameDictionary::ENTRY_VALUE_INDEX - ENTRY_KEY_INDEX) * TAGGED_SIZE;
        Self::store_fixed_array_element_t_node_object::<IntPtrT>(
            this,
            TNode::<FixedArray>::from_t_node_name_dictionary(container),
            key_index,
            value,
            write_barrier,
            key_to_value_offset,
            CheckBounds::Always,
        );
    }

    pub unsafe fn add_to_dictionary(
        this: *mut Self,
        dictionary: TNode<NameDictionary>,
        key: TNode<Name>,
        value: TNode<Object>,
        bailout: *mut CodeAssemblerLabel,
        mut insertion_index: optional<TNode<IntPtrT>>,
    ) {
        let capacity = Self::get_capacity::<NameDictionary>(this, dictionary);
        let nof = Self::get_number_of_elements::<NameDictionary>(this, dictionary);
        let new_nof = Self::smi_add(this, nof, CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 1));
        // Require 33% to still be free after adding additional_elements.
        // Computing "x + (x >> 1)" on a Smi x does not return a valid Smi!
        // But that's OK here because it's only used for a comparison.
        let required_capacity_pseudo_smi = Self::smi_add(this, new_nof, Self::smi_shr(this, new_nof, 1));
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(Self::smi_below(this, capacity, required_capacity_pseudo_smi)),
            bailout,
            GotoHint::None,
        );
        // Require rehashing if more than 50% of free elements are deleted elements.
        let deleted = Self::get_number_of_deleted_elements(this, dictionary);
        let half_of_free_elements = Self::smi_shr(this, Self::smi_sub(this, capacity, new_nof), 1);
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(Self::smi_above(this, deleted, half_of_free_elements)),
            bailout,
            GotoHint::None,
        );
        let enum_index = Self::get_next_enumeration_index(this, dictionary);
        let new_enum_index =
            Self::smi_add(this, enum_index, CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 1));
        let max_enum_index =
            CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, BitField::<u32, 8, 23, u32>::MAX as i32);
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(Self::smi_above(this, new_enum_index, max_enum_index)),
            bailout,
            GotoHint::None,
        );
        // No more bailouts after this point.
        // Operations from here on can have side effects.

        Self::set_next_enumeration_index(this, dictionary, new_enum_index);
        Self::set_number_of_elements(this, dictionary, new_nof);
        if insertion_index.base.base.base.base.base.has_value() {
            Self::insert_entry(
                this,
                dictionary,
                key,
                value,
                *optional::<TNode<IntPtrT>>::deref_mut(&raw mut insertion_index),
                enum_index,
            );
        } else {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_key_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(this as *mut CodeAssembler)
            );
            Self::find_insertion_entry(this, dictionary, key, var_key_index);
            Self::insert_entry(
                this,
                dictionary,
                key,
                value,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_key_index),
                enum_index,
            );
        }
    }

    /// Implements [Descriptor/Transition]Array::GetKey.
    pub unsafe fn get_key_descriptor_array(
        this: *mut Self,
        array: TNode<DescriptorArray>,
        entry_index: TNode<Uint32T>,
    ) -> TNode<Name> {
        let key_offset: i32 = 0;
        let element = Self::load_array_element_i32::<DescriptorArray, IntPtrT>(
            this,
            array,
            DescriptorArray::offset_of_data_start(),
            Self::entry_index_to_index::<{ DescriptorArray::ENTRY_SIZE }>(this, entry_index),
            key_offset,
        );
        <CodeAssemblerCheckedNode<MaybeObject, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<MaybeObject>(
            this as *mut CodeAssembler,
            element,
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn get_key_transition_array(
        this: *mut Self,
        array: TNode<TransitionArray>,
        entry_index: TNode<Uint32T>,
    ) -> TNode<Name> {
        let key_offset = TransitionArray::to_key_index(0).wrapping_mul(TAGGED_SIZE);
        let element = Self::load_array_element_i32::<TransitionArray, IntPtrT>(
            this,
            array,
            WeakFixedArray::offset_of_data_start_transition_array(),
            Self::entry_index_to_index::<{ TransitionArray::ENTRY_SIZE }>(this, entry_index),
            key_offset,
        );
        <CodeAssemblerCheckedNode<MaybeObject, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<MaybeObject>(
            this as *mut CodeAssembler,
            element,
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn load_property_from_dictionary_name_dictionary(
        this: *mut Self,
        dictionary: TNode<NameDictionary>,
        name_index: TNode<IntPtrT>,
        var_details: *mut TypedCodeAssemblerVariable<Uint32T>,
        var_value: *mut TypedCodeAssemblerVariable<Object>,
    ) {
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"LoadPropertyFromNameDictionary".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1673_VALUE.p() }),
            ),
        );
        TypedCodeAssemblerVariable::<Uint32T>::assign(
            var_details,
            Self::load_details_by_key_index_container::<NameDictionary, { NameDictionary::ENTRY_DETAILS_INDEX }>(
                this, dictionary, name_index,
            ),
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_value,
            Self::load_value_by_key_index_container::<NameDictionary, { NameDictionary::ENTRY_VALUE_INDEX }>(
                this, dictionary, name_index,
            ),
        );
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"] LoadPropertyFromNameDictionary".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_732_VALUE.p() }),
            ),
        );
    }

    pub unsafe fn load_property_from_dictionary_swiss_name_dictionary(
        this: *mut Self,
        dictionary: TNode<SwissNameDictionary>,
        name_index: TNode<IntPtrT>,
        var_details: *mut TypedCodeAssemblerVariable<Uint32T>,
        var_value: *mut TypedCodeAssemblerVariable<Object>,
    ) {
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"LoadPropertyFromNameDictionary".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_218_VALUE.p() }),
            ),
        );
        TypedCodeAssemblerVariable::<Uint32T>::assign(
            var_details,
            Self::load_details_by_key_index_swiss_name_dictionary(this, dictionary, name_index),
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_value,
            Self::load_value_by_key_index_swiss_name_dictionary(this, dictionary, name_index),
        );
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"] LoadPropertyFromNameDictionary".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_251_VALUE.p() }),
            ),
        );
    }

    pub unsafe fn element_offset_from_index_smi(
        this: *mut Self,
        index_node: TNode<Smi>,
        kind: ElementsKind,
        base_size: i32,
    ) -> TNode<IntPtrT> {
        // TODO(v8:9708): Remove IntPtrT variant in favor of UintPtrT.
        let mut element_size_shift = elements_kind_to_shift_size(kind);
        let element_size: i32 = 1i32.wrapping_shl(element_size_shift as u32);
        let mut index: isize = 0;
        let mut smi_index_node =
            CodeAssembler::reinterpret_cast::<Smi>(this as *mut CodeAssembler, index_node.to_node_ptr());
        let smi_shift_bits = SMI_SHIFT_SIZE + SMI_TAG_SIZE;
        element_size_shift = element_size_shift.wrapping_sub(smi_shift_bits);
        let mut smi_index = TaggedSmi::new();
        let constant_index =
            CodeAssembler::try_to_smi_constant(this as *mut CodeAssembler, smi_index_node, &raw mut smi_index);
        if constant_index {
            index = smi_index.value() as isize;
        } else {
            smi_index_node = Self::normalize_smi_index(this, smi_index_node);
        }
        let intptr_index_node = CodeAssembler::bitcast_tagged_to_word_for_tag_and_smi_bits(
            this as *mut CodeAssembler,
            TNode::<UnionHeapObject>::from_t_node_smi(smi_index_node),
        );
        if constant_index {
            return CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                (base_size as isize).wrapping_add((element_size as isize).wrapping_mul(index)),
            );
        }
        let shifted_index: TNode<IntPtrT> = if element_size_shift == 0 {
            intptr_index_node
        } else if element_size_shift > 0 {
            CodeAssembler::word_shl(
                this as *mut CodeAssembler,
                intptr_index_node,
                TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    element_size_shift as isize,
                )),
            )
        } else {
            CodeAssembler::word_sar(
                this as *mut CodeAssembler,
                intptr_index_node,
                TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    element_size_shift.wrapping_neg() as isize,
                )),
            )
        };
        CodeAssembler::int_ptr_add(
            this as *mut CodeAssembler,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, base_size as isize),
            CodeAssembler::signed_word_t(
                this as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(shifted_index),
            ),
        )
    }

    pub unsafe fn element_offset_from_index_tagged_index(
        this: *mut Self,
        index_node: TNode<TaggedIndex>,
        kind: ElementsKind,
        base_size: i32,
    ) -> TNode<IntPtrT> {
        // TODO(v8:9708): Remove IntPtrT variant in favor of UintPtrT.
        let mut element_size_shift = elements_kind_to_shift_size(kind);
        let element_size: i32 = 1i32.wrapping_shl(element_size_shift as u32);
        let mut index: isize = 0;
        let tagged_index_node =
            CodeAssembler::reinterpret_cast::<TaggedIndex>(this as *mut CodeAssembler, index_node.to_node_ptr());
        element_size_shift = element_size_shift.wrapping_sub(SMI_TAG_SIZE);
        let intptr_index_node = CodeAssembler::bitcast_tagged_to_word_for_tag_and_smi_bits(
            this as *mut CodeAssembler,
            TNode::<UnionHeapObject>::from_t_node_tagged_index(tagged_index_node),
        );
        let constant_index = CodeAssembler::try_to_int_ptr_constant_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node_int_ptr_t(intptr_index_node),
            &raw mut index,
        );
        if constant_index {
            return CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                (base_size as isize).wrapping_add((element_size as isize).wrapping_mul(index)),
            );
        }
        let shifted_index: TNode<IntPtrT> = if element_size_shift == 0 {
            intptr_index_node
        } else if element_size_shift > 0 {
            CodeAssembler::word_shl(
                this as *mut CodeAssembler,
                intptr_index_node,
                TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    element_size_shift as isize,
                )),
            )
        } else {
            CodeAssembler::word_sar(
                this as *mut CodeAssembler,
                intptr_index_node,
                TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    element_size_shift.wrapping_neg() as isize,
                )),
            )
        };
        CodeAssembler::int_ptr_add(
            this as *mut CodeAssembler,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, base_size as isize),
            CodeAssembler::signed_word_t(
                this as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(shifted_index),
            ),
        )
    }

    pub unsafe fn store_element(
        this: *mut Self,
        elements: TNode<FixedArrayBase>,
        kind: ElementsKind,
        index: TNode<IntPtrT>,
        value: TNode<Object>,
    ) {
        if is_typed_array_elements_kind(kind) {
            Self::store_element_typed_array_elements::<FixedArrayBase, IntPtrT, Object>(
                this, elements, kind, index, value,
            );
        } else if Self::is_smi_elements_kind(this, kind) {
            let smi_value = cast_3!(this, value);
            Self::store_fixed_array_element_t_node::<IntPtrT>(
                this,
                <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(
                    &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                        this as *mut CodeAssembler,
                        elements,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                index,
                smi_value,
                0,
            );
        } else {
            Self::store_fixed_array_element_t_node_object::<IntPtrT>(
                this,
                <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(
                    &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                        this as *mut CodeAssembler,
                        elements,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                index,
                value,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                0,
                CheckBounds::Always,
            );
        }
    }

    pub unsafe fn store_element_float64_t(
        this: *mut Self,
        elements: TNode<FixedArrayBase>,
        kind: ElementsKind,
        index: TNode<IntPtrT>,
        value: TNode<Float64T>,
    ) {
        Self::store_fixed_double_array_element::<IntPtrT>(
            this,
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_double_array_t_node(
                &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                    this as *mut CodeAssembler,
                    elements,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            index,
            value,
            CheckBounds::Always,
        );
    }

    /// Store value to an elements array with given elements kind.
    /// TODO(turbofan): For BIGINT64_ELEMENTS and BIGUINT64_ELEMENTS
    /// we pass {value} as BigInt object instead of int64_t. We should
    /// teach TurboFan to handle int64_t on 32-bit platforms eventually.
    pub unsafe fn store_element_raw_ptr_t_int_ptr_t_bigint(
        this: *mut Self,
        elements: TNode<RawPtrT>,
        kind: ElementsKind,
        index: TNode<IntPtrT>,
        value: TNode<BigInt>,
    ) {
        Self::store_element_typed_array_int_ptr_t(this, elements, kind, index, value);
    }

    pub unsafe fn store_element_raw_ptr_t_int_ptr_t_word32_t(
        this: *mut Self,
        elements: TNode<RawPtrT>,
        kind: ElementsKind,
        index: TNode<IntPtrT>,
        value: TNode<Word32T>,
    ) {
        Self::store_element_typed_array_int_ptr_t_word32_t(this, elements, kind, index, value);
    }

    pub unsafe fn store_element_raw_ptr_t_uint_ptr_t_bigint(
        this: *mut Self,
        elements: TNode<RawPtrT>,
        kind: ElementsKind,
        index: TNode<UintPtrT>,
        value: TNode<BigInt>,
    ) {
        Self::store_element_typed_array(this, elements, kind, index, value);
    }

    pub unsafe fn store_element_raw_ptr_t_uint_ptr_t_word32_t(
        this: *mut Self,
        elements: TNode<RawPtrT>,
        kind: ElementsKind,
        index: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) {
        Self::store_element_typed_array_word32_t(this, elements, kind, index, value);
    }

    pub unsafe fn build_fast_array_for_each_int_ptr_t(
        this: *mut Self,
        mut array: TNode<Union3<FixedArray, PropertyArray, HeapObject>>,
        kind: ElementsKind,
        first_element_inclusive: TNode<IntPtrT>,
        last_element_exclusive: TNode<IntPtrT>,
        body: *const function_34,
        loop_unrolling_mode: StrongAlias<LoopUnrollingModeTag, bool>,
        direction: ForEachDirection,
    ) {
        let mut first_val: isize = 0;
        let constant_first = CodeAssembler::try_to_int_ptr_constant_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node_int_ptr_t(first_element_inclusive),
            &raw mut first_val,
        );
        let mut last_val: isize = 0;
        let constent_last = CodeAssembler::try_to_int_ptr_constant_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node_int_ptr_t(last_element_exclusive),
            &raw mut last_val,
        );
        if constant_first && constent_last {
            let delta = last_val.wrapping_sub(first_val);
            if delta <= Self::ELEMENT_LOOP_UNROLL_THRESHOLD as isize {
                if matches!(direction, ForEachDirection::Forward) {
                    let mut i = first_val;
                    while i < last_val {
                        let index = CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, i);
                        let offset = Self::element_offset_from_index::<IntPtrT>(
                            this,
                            index,
                            kind,
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
                        );
                        function_34::call(
                            body,
                            TNode::<HeapObject>::from_t_node_fixed_array_union_heap_object_2(array),
                            offset,
                        );
                        i += 1;
                    }
                } else {
                    let mut i = last_val.wrapping_sub(1);
                    while i >= first_val {
                        let index = CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, i);
                        let offset = Self::element_offset_from_index::<IntPtrT>(
                            this,
                            index,
                            kind,
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
                        );
                        function_34::call(
                            body,
                            TNode::<HeapObject>::from_t_node_fixed_array_union_heap_object_2(array),
                            offset,
                        );
                        i = i.wrapping_sub(1);
                    }
                }
                return;
            }
        }
        let mut start = Self::element_offset_from_index::<IntPtrT>(
            this,
            first_element_inclusive,
            kind,
            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
        );
        let mut limit = Self::element_offset_from_index::<IntPtrT>(
            this,
            last_element_exclusive,
            kind,
            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
        );
        if matches!(direction, ForEachDirection::Reverse) {
            swap_mut::<TNode<IntPtrT>>(&raw mut start, &raw mut limit);
        }
        let increment: i32 = if Self::is_double_elements_kind(this, kind) { DOUBLE_SIZE } else { TAGGED_SIZE };
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
            Self::build_fast_loop(
                this,
                start,
                limit,
                {
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                        BuildFastArrayForEachClosure<IntPtrT>,
                    >(
                        t.p(),
                        BuildFastArrayForEachClosure::<IntPtrT> {
                            body,
                            array: &raw mut array,
                            _of: std::marker::PhantomData,
                        },
                    );
                    t.live()
                },
                if matches!(direction, ForEachDirection::Reverse) { increment.wrapping_neg() } else { increment },
                loop_unrolling_mode,
                if matches!(direction, ForEachDirection::Reverse) {
                    IndexAdvanceMode::Pre
                } else {
                    IndexAdvanceMode::Post
                },
            );
        }
    }

    pub unsafe fn build_fast_array_for_each_smi(
        this: *mut Self,
        mut array: TNode<Union3<FixedArray, PropertyArray, HeapObject>>,
        kind: ElementsKind,
        first_element_inclusive: TNode<Smi>,
        last_element_exclusive: TNode<Smi>,
        body: *const function_34,
        loop_unrolling_mode: StrongAlias<LoopUnrollingModeTag, bool>,
        direction: ForEachDirection,
    ) {
        let mut first_val: isize = 0;
        let constant_first = CodeAssembler::try_to_int_ptr_constant(
            this as *mut CodeAssembler,
            first_element_inclusive,
            &raw mut first_val,
        );
        let mut last_val: isize = 0;
        let constent_last = CodeAssembler::try_to_int_ptr_constant(
            this as *mut CodeAssembler,
            last_element_exclusive,
            &raw mut last_val,
        );
        if constant_first && constent_last {
            let delta = last_val.wrapping_sub(first_val);
            if delta <= Self::ELEMENT_LOOP_UNROLL_THRESHOLD as isize {
                if matches!(direction, ForEachDirection::Forward) {
                    let mut i = first_val;
                    while i < last_val {
                        let index = CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, i);
                        let offset = Self::element_offset_from_index::<IntPtrT>(
                            this,
                            index,
                            kind,
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
                        );
                        function_34::call(
                            body,
                            TNode::<HeapObject>::from_t_node_fixed_array_union_heap_object_2(array),
                            offset,
                        );
                        i += 1;
                    }
                } else {
                    let mut i = last_val.wrapping_sub(1);
                    while i >= first_val {
                        let index = CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, i);
                        let offset = Self::element_offset_from_index::<IntPtrT>(
                            this,
                            index,
                            kind,
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
                        );
                        function_34::call(
                            body,
                            TNode::<HeapObject>::from_t_node_fixed_array_union_heap_object_2(array),
                            offset,
                        );
                        i = i.wrapping_sub(1);
                    }
                }
                return;
            }
        }
        let mut start = Self::element_offset_from_index_smi(
            this,
            first_element_inclusive,
            kind,
            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
        );
        let mut limit = Self::element_offset_from_index_smi(
            this,
            last_element_exclusive,
            kind,
            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
        );
        if matches!(direction, ForEachDirection::Reverse) {
            swap_mut::<TNode<IntPtrT>>(&raw mut start, &raw mut limit);
        }
        let increment: i32 = if Self::is_double_elements_kind(this, kind) { DOUBLE_SIZE } else { TAGGED_SIZE };
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
            Self::build_fast_loop(
                this,
                start,
                limit,
                {
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                        BuildFastArrayForEachClosure<Smi>,
                    >(
                        t.p(),
                        BuildFastArrayForEachClosure::<Smi> {
                            body,
                            array: &raw mut array,
                            _of: std::marker::PhantomData,
                        },
                    );
                    t.live()
                },
                if matches!(direction, ForEachDirection::Reverse) { increment.wrapping_neg() } else { increment },
                loop_unrolling_mode,
                if matches!(direction, ForEachDirection::Reverse) {
                    IndexAdvanceMode::Pre
                } else {
                    IndexAdvanceMode::Post
                },
            );
        }
    }
}
