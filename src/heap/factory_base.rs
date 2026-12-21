// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-base-inl.h, src/heap/factory-base.cc, src/heap/factory-base.h

use std::marker::PhantomData;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_maybe::NULL_MAYBE;
use crate::lib::math::isnan_f64;
use crate::lib::optional::{OptionalSharedObjectConditionalSafePublishGuard, optional_3};
use crate::lib::string_view::string_view;
use crate::src::ast::ast::{AllocateFlat, FunctionLiteral};
use crate::src::ast::ast_source_ranges::SourceRange;
use crate::src::ast::ast_value_factory::AstConsString;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{fatal_no_security_impact, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::strings::UC16_SIZE;
use crate::src::base::strong_alias::{AdaptArguments, JSDispatchHandle};
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::base::vector::{Vector, one_byte_vector, one_byte_vector_with_length};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationAlignment, AllocationHint, AllocationType, DONT_ADAPT, GarbageCollectionReason,
    HeapObjectReferenceType, MAX_REGULAR_HEAP_OBJECT_SIZE, NULL_JS_DISPATCH_HANDLE,
    PREALLOCATED_NUMBER_STRING_TABLE_SIZE, RELAXED_STORE, RELEASE_STORE, RelaxedStoreTag, ScriptEventType,
    WasmCodePointer, js_parameter_count,
};
use crate::src::copies::base::logging::cmp_ge_impl_u32;
use crate::src::execution::isolate;
use crate::src::execution::isolate::{assign_return_on_exception_3, throw_new_error, throw_new_error_2};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::handles::{
    Deref, DirectHandleCode, DirectHandleSharedFunctionInfo, DirectHandleSmiJSFunction, DirectHandleString,
    DirectHandleWasmTrustedInstanceData, Handle_2, direct_handle_ptr, direct_handle_tagged,
    direct_handle_tagged_local_isolate, handle, handle_local_isolate, handle_ptr, handle_ptr_local_isolate,
    indirect_handle_with_isolate, indirect_handle_with_isolate_local_isolate,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::numbers::conversions::{
    double_to_smi_integer, double_to_string_view, fast_i2_d, fast_ui2_d, int_to_string_view,
};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::hash_table;
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::{AliasedArgumentsEntry, SloppyArgumentsElements};
use crate::src::objects::bigint::{BigInt, BigIntBase, FreshlyAllocatedBigInt};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::code_kind::{
    CodeKind, code_kind_may_lack_source_position_table, code_kind_uses_bytecode_offset_table,
    code_kind_uses_bytecode_or_interpreter_data, code_kind_uses_deoptimization_data,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, ContextCell, NativeContext};
use crate::src::objects::debug_objects::{
    BreakPoint, BreakPointInfo, CoverageInfo, DebugScriptScopeInfo, ErrorStackData, StackFrameInfo, StackTraceInfo,
};
use crate::src::objects::deoptimization_data::{
    DeoptimizationData, DeoptimizationFrameTranslation, DeoptimizationLiteralArray,
};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{NameDictionary, NumberDictionary};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata};
use crate::src::objects::fixed_array::{
    Allocate, ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase,
    TaggedArrayBaseProtectedWeakFixedArray, TrustedFixedArray, TrustedWeakFixedArray, WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray, TrustedByteArray};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::RegisteredSymbolTable;
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, is_exposed_trusted_object, is_thin_string_heap_object_with_acquire_load_tag,
};
use crate::src::objects::hole::{
    ArgumentsMarker, BasicBlockCountersMarker, ExceptionHole, HashTableHole, Hole, OptimizedOut, PromiseHole,
    PropertyCellHole, SelfReferenceMarker, StaleRegister, TdzHole, TerminationException, TheHole, UninitializedHole,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_regexp::{RegExpData, RegExpDataWrapper};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ClassBoilerplate, ObjectBoilerplateDescription, PrototypeSharedClosureInfo,
    RegExpBoilerplateDescription,
};
use crate::src::objects::map::Map;
use crate::src::objects::microtask::{CallableTask, CallbackTask};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::promise::{PromiseCapability, PromiseResolveThenableJobTask};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{
    CreateAndSetUncompiledData, InterpreterData, PreparseData, SharedFunctionInfo, SharedFunctionInfoWrapper,
    UncompiledDataWithPreparseData, UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseData,
    UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{ModuleRequest, SourceTextModuleInfo, SourceTextModuleInfoEntry};
use crate::src::objects::string::{
    CompareCharsEqual, ConsString, InternalizedString, OneByteStringKey, SeqOneByteString, SeqTwoByteString,
    SequentialStringKey, SharedStringAccessGuardIfNeeded, String, ThinString, TwoByteStringKey,
};
use crate::src::objects::string_table::{PrepareForInsertion, StringTable};
use crate::src::objects::struct_::{AccessorPair, ClassPositions, ForInEnumeratorHolder, Tuple2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUnion, TaggedUnionString,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::templates::{FunctionTemplateInfo, FunctionTemplateRareData};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{JSAny, MaybeObject, Number, Union, UnionStringFixedArray};
use crate::src::roots::roots;
use crate::src::roots::roots::RootsTable;
use crate::src::sandbox::external_entity_table::ExternalEntityTableSpace;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::{JSDispatchEntry, JSDispatchTable};
use crate::src::strings::string_hasher::StringHasher;
use crate::src::strings::unicode::Latin1;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::memcopy::{copy_bytes, copy_chars_u16_u8, copy_chars_u8_u8, mem_copy};
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_objects::{
    WasmDispatchTable, WasmExceptionTag, WasmFuncRef, WasmImportData, WasmInternalFunction, WasmNull,
    WasmTrustedInstanceData,
};
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NumberCacheMode {
    Ignore,
    SetOnly,
    Both,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewCodeOptions {
    pub kind: CodeKind,
    pub builtin: Builtin,
    pub is_context_specialized: bool,
    pub is_turbofanned: bool,
    pub parameter_count: u16,
    pub instruction_size: i32,
    pub metadata_size: i32,
    pub inlined_bytecode_size: u32,
    pub osr_offset: BytecodeOffset,
    pub handler_table_offset: i32,
    pub constant_pool_offset: i32,
    pub code_comments_offset: i32,
    pub jump_table_info_offset: i32,
    pub unwinding_info_offset: i32,
    pub bytecode_or_interpreter_data: MaybeHandle<Union<BytecodeArray, InterpreterData>>,
    pub deoptimization_data: MaybeHandle<DeoptimizationData>,
    pub bytecode_offset_table: MaybeHandle<TrustedByteArray>,
    pub source_position_table: MaybeHandle<TrustedByteArray>,
    /// Either instruction_stream is set and instruction_start is NULL_ADDRESS, or
    /// instruction_stream is empty and instruction_start a valid target.
    pub instruction_stream: MaybeHandle<InstructionStream>,
    pub instruction_start: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryBase<Impl> {
    pub _empty: u8,
    pub _of: PhantomData<Impl>,
}

impl<Impl: Copy> FactoryBase<Impl> {
    #[inline]
    // DCHECK(std::all_of(str.begin(), str.end(), [](char c) { return static_cast<unsigned char>(c) <= 0x7f; }));
    pub unsafe fn internalize_string(&self, str_: string_view) -> Handle_2<InternalizedString>
    where
        Self: ReadOnlyRoots + InternalizeStringWithKey<OneByteStringKey>,
    {
        self.internalize_string_u8(one_byte_vector_with_length(str_.data(), str_.size()))
    }

    #[inline]
    pub unsafe fn new_string_from_ascii_checked(&self, str_: Ptr<i8>, allocation: AllocationType) -> Handle_2<String>
    where
        Self: NewStringFromOneByte,
    {
        <Self as NewStringFromOneByte>::new_string_from_one_byte(self, one_byte_vector(str_), allocation)
            .to_handle_checked()
    }

    #[inline]
    pub unsafe fn new_string_from_ascii_checked_string_view(
        &self,
        str_: string_view,
        allocation: AllocationType,
    ) -> Handle_2<String>
    where
        Self: NewStringFromOneByte,
    {
        <Self as NewStringFromOneByte>::new_string_from_one_byte(
            self,
            one_byte_vector_with_length(str_.data(), str_.length()),
            allocation,
        )
        .to_handle_checked()
    }

    #[inline]
    pub unsafe fn new_cons_string(
        &self,
        left: Handle_2<InternalizedString>,
        right: Handle_2<String>,
        allocation: AllocationType,
    ) -> MaybeHandle<String>
    where
        Self: NewConsString,
    {
        <Self as NewConsString>::new_cons_string(self, Handle_2::<String>::from_handle(left), right, allocation)
    }

    #[inline]
    pub unsafe fn impl_(&self) -> Ptr<Impl> { self.p().cast() }

    /// Converts the given boolean condition to JavaScript boolean value.
    #[inline]
    pub unsafe fn to_boolean(&self, value: bool) -> Handle_2<Boolean>
    where
        Self: TrueValue + FalseValue,
    {
        if value {
            cast::<Boolean, True, _, Handle_2<Boolean>>(<Self as TrueValue>::true_value(&self.impl_().cast::<Self>()))
        } else {
            cast::<Boolean, False, _, Handle_2<Boolean>>(<Self as FalseValue>::false_value(
                &self.impl_().cast::<Self>(),
            ))
        }
    }

    #[inline]
    pub unsafe fn make_with_allocation_accessor_pair<T: Copy>(
        &self,
        allocation: AllocationType,
    ) -> handles::DirectHandle<AccessorPair>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<AccessorPair>: DirectHandle<T, AccessorPair>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<AccessorPair>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<AccessorPair>(), witness.p()).cast::<AccessorPair>();
        result.construct(witness.p());
        <Ptr<AccessorPair> as DirectHandle<T, AccessorPair>>::direct_handle(result, <Self as Isolate<T>>::isolate(self))
    }

    #[inline]
    pub unsafe fn make_with_allocation_array_boilerplate_description<T: Copy>(
        &self,
        allocation: AllocationType,
        args: Ptr<ElementsKind>,
        args_2: Ptr<handles::DirectHandle<FixedArrayBase>>,
    ) -> handles::DirectHandle<ArrayBoilerplateDescription>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<ArrayBoilerplateDescription>: DirectHandle<T, ArrayBoilerplateDescription>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<ArrayBoilerplateDescription>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<ArrayBoilerplateDescription>(), witness.p())
            .cast::<ArrayBoilerplateDescription>();
        result.construct(witness.p(), *unwrap_allocation_arg_2(args), unwrap_allocation_arg(*args_2));
        <Ptr<ArrayBoilerplateDescription> as DirectHandle<T, ArrayBoilerplateDescription>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation_bytecode_wrapper<T: Copy>(
        &self,
        allocation: AllocationType,
    ) -> handles::DirectHandle<BytecodeWrapper>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<BytecodeWrapper>: DirectHandle<T, BytecodeWrapper>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<BytecodeWrapper>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<BytecodeWrapper>(), witness.p()).cast::<BytecodeWrapper>();
        result.construct(witness.p());
        <Ptr<BytecodeWrapper> as DirectHandle<T, BytecodeWrapper>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation<T: Copy>(
        &self,
        allocation: AllocationType,
        args: Ptr<i32>,
        args_2: Ptr<handles::Handle<Object>>,
        args_3: Ptr<Handle_2<NumberDictionary>>,
        args_4: Ptr<Handle_2<FixedArray>>,
        args_5: Ptr<handles::Handle<Object>>,
        args_6: Ptr<Handle_2<NumberDictionary>>,
        args_7: Ptr<Handle_2<FixedArray>>,
    ) -> handles::DirectHandle<ClassBoilerplate>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<ClassBoilerplate>: DirectHandle<T, ClassBoilerplate>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<ClassBoilerplate>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<ClassBoilerplate>(), witness.p()).cast::<ClassBoilerplate>();
        result.construct(
            witness.p(),
            *unwrap_allocation_arg_2(args),
            unwrap_allocation_arg_object(*args_2),
            TaggedObject::from_tagged_impl(unwrap_allocation_arg_handle(*args_3).base.base),
            unwrap_allocation_arg_handle(*args_4),
            unwrap_allocation_arg_object(*args_5),
            TaggedObject::from_tagged_impl(unwrap_allocation_arg_handle(*args_6).base.base),
            unwrap_allocation_arg_handle(*args_7),
        );
        <Ptr<ClassBoilerplate> as DirectHandle<T, ClassBoilerplate>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation_class_positions<T: Copy>(
        &self,
        allocation: AllocationType,
        args: Ptr<i32>,
        args_2: Ptr<i32>,
    ) -> handles::DirectHandle<ClassPositions>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<ClassPositions>: DirectHandle<T, ClassPositions>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<ClassPositions>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<ClassPositions>(), witness.p()).cast::<ClassPositions>();
        result.construct(witness.p(), *unwrap_allocation_arg_2(args), *unwrap_allocation_arg_2(args_2));
        <Ptr<ClassPositions> as DirectHandle<T, ClassPositions>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation_code_wrapper<T: Copy>(
        &self,
        allocation: AllocationType,
    ) -> handles::DirectHandle<CodeWrapper>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<CodeWrapper>: DirectHandle<T, CodeWrapper>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<CodeWrapper>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<CodeWrapper>(), witness.p()).cast::<CodeWrapper>();
        result.construct(witness.p());
        <Ptr<CodeWrapper> as DirectHandle<T, CodeWrapper>>::direct_handle(result, <Self as Isolate<T>>::isolate(self))
    }

    #[inline]
    pub unsafe fn make_with_allocation_function_template_rare_data<T: Copy>(
        &self,
        allocation: AllocationType,
    ) -> handles::DirectHandle<FunctionTemplateRareData>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<FunctionTemplateRareData>: DirectHandle<T, FunctionTemplateRareData>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<FunctionTemplateRareData>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<FunctionTemplateRareData>(), witness.p())
            .cast::<FunctionTemplateRareData>();
        result.construct(witness.p());
        <Ptr<FunctionTemplateRareData> as DirectHandle<T, FunctionTemplateRareData>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation_module_request<T: Copy>(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<String>>,
        args_2: Ptr<ModuleImportPhase>,
        args_3: Ptr<handles::DirectHandle<FixedArray>>,
        args_4: Ptr<i32>,
    ) -> handles::DirectHandle<ModuleRequest>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<ModuleRequest>: DirectHandle<T, ModuleRequest>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<ModuleRequest>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<ModuleRequest>(), witness.p()).cast::<ModuleRequest>();
        result.construct(
            witness.p(),
            unwrap_allocation_arg(*args),
            *unwrap_allocation_arg_2(args_2),
            unwrap_allocation_arg(*args_3),
            *unwrap_allocation_arg_2(args_4),
        );
        <Ptr<ModuleRequest> as DirectHandle<T, ModuleRequest>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation_regexp_boilerplate_description<T: Copy>(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<RegExpData>>,
        args_2: Ptr<TaggedSmi>,
    ) -> handles::DirectHandle<RegExpBoilerplateDescription>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<RegExpBoilerplateDescription>: DirectHandle<T, RegExpBoilerplateDescription>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<RegExpBoilerplateDescription>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<RegExpBoilerplateDescription>(), witness.p())
            .cast::<RegExpBoilerplateDescription>();
        result.construct(witness.p(), unwrap_allocation_arg(*args), *unwrap_allocation_arg_2(args_2));
        <Ptr<RegExpBoilerplateDescription> as DirectHandle<T, RegExpBoilerplateDescription>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation_regexp_data_wrapper<T: Copy>(
        &self,
        allocation: AllocationType,
    ) -> handles::DirectHandle<RegExpDataWrapper>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<RegExpDataWrapper>: DirectHandle<T, RegExpDataWrapper>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<RegExpDataWrapper>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<RegExpDataWrapper>(), witness.p()).cast::<RegExpDataWrapper>();
        result.construct(witness.p());
        <Ptr<RegExpDataWrapper> as DirectHandle<T, RegExpDataWrapper>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation_script_string<T: Copy>(
        &self,
        allocation: AllocationType,
        args: Ptr<DirectHandleString>,
        args_2: Ptr<i32>,
    ) -> handles::DirectHandle<Script>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<Script>: DirectHandle<T, Script>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<Script>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<Script>(), witness.p()).cast::<Script>();
        result.construct(witness.p(), unwrap_allocation_arg(*args), *unwrap_allocation_arg_2(args_2));
        <Ptr<Script> as DirectHandle<T, Script>>::direct_handle(result, <Self as Isolate<T>>::isolate(self))
    }

    #[inline]
    pub unsafe fn make_with_allocation_shared_function_info_u32<T: Copy>(
        &self,
        allocation: AllocationType,
        args: Ptr<u32>,
    ) -> handles::DirectHandle<SharedFunctionInfo>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<SharedFunctionInfo>: DirectHandle<T, SharedFunctionInfo>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<SharedFunctionInfo>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result =
            HeapObject::operator_new(size_of::<SharedFunctionInfo>(), witness.p()).cast::<SharedFunctionInfo>();
        result.construct(witness.p(), *unwrap_allocation_arg_2(args) as i32);
        <Ptr<SharedFunctionInfo> as DirectHandle<T, SharedFunctionInfo>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation_shared_function_info_shared_function_info<T: Copy>(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<SharedFunctionInfo>>,
        args_2: Ptr<Ptr<T>>,
    ) -> handles::DirectHandle<SharedFunctionInfo>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        IsolateForSandbox: New<T>,
        Ptr<SharedFunctionInfo>: DirectHandle<T, SharedFunctionInfo>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<SharedFunctionInfo>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result =
            HeapObject::operator_new(size_of::<SharedFunctionInfo>(), witness.p()).cast::<SharedFunctionInfo>();
        result.construct_with_other(
            witness.p(),
            unwrap_allocation_arg(*args),
            <IsolateForSandbox as New<T>>::new(*unwrap_allocation_arg_2(args_2)),
        );
        <Ptr<SharedFunctionInfo> as DirectHandle<T, SharedFunctionInfo>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation_source_text_module_info_entry<T: Copy>(
        &self,
        allocation: AllocationType,
        args: Ptr<DirectHandleString>,
        args_2: Ptr<DirectHandleString>,
        args_3: Ptr<DirectHandleString>,
        args_4: Ptr<i32>,
        args_5: Ptr<i32>,
        args_6: Ptr<i32>,
        args_7: Ptr<i32>,
    ) -> handles::DirectHandle<SourceTextModuleInfoEntry>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<SourceTextModuleInfoEntry>: DirectHandle<T, SourceTextModuleInfoEntry>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<SourceTextModuleInfoEntry>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<SourceTextModuleInfoEntry>(), witness.p())
            .cast::<SourceTextModuleInfoEntry>();
        result.construct(
            witness.p(),
            unwrap_allocation_arg(*args),
            unwrap_allocation_arg(*args_2),
            unwrap_allocation_arg(*args_3),
            *unwrap_allocation_arg_2(args_4),
            *unwrap_allocation_arg_2(args_5),
            *unwrap_allocation_arg_2(args_6),
            *unwrap_allocation_arg_2(args_7),
        );
        <Ptr<SourceTextModuleInfoEntry> as DirectHandle<T, SourceTextModuleInfoEntry>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation_template_object_description<T: Copy>(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<FixedArray>>,
        args_2: Ptr<handles::DirectHandle<FixedArray>>,
    ) -> handles::DirectHandle<TemplateObjectDescription>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<TemplateObjectDescription>: DirectHandle<T, TemplateObjectDescription>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<TemplateObjectDescription>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<TemplateObjectDescription>(), witness.p())
            .cast::<TemplateObjectDescription>();
        result.construct(witness.p(), unwrap_allocation_arg(*args), unwrap_allocation_arg(*args_2));
        <Ptr<TemplateObjectDescription> as DirectHandle<T, TemplateObjectDescription>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    #[inline]
    pub unsafe fn make_2<T: Copy, const ALLOCATION: u8, U: Copy>(&self) -> handles::DirectHandle<T>
    where
        Self: Make<T, U>,
    {
        <Self as Make<T, U>>::make(self, AllocationType::from_raw(ALLOCATION))
    }

    #[inline]
    pub unsafe fn make<T_2: Copy, const ALLOCATION: u8, Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        args: Ptr<T>,
        args_2: Ptr<U>,
    ) -> handles::DirectHandle<T_2>
    where
        Self: MakeWith2Args<T, U, T_2, Args0, Ptr<V>, W>,
    {
        <Self as MakeWith2Args<T, U, T_2, Args0, Ptr<V>, W>>::make(
            self,
            AllocationType::from_raw(ALLOCATION),
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn make_ref_2<T_2: Copy, const ALLOCATION: u8, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        &self,
        args: Ptr<handles::DirectHandle<T, U>>,
        args_2: Ptr<V>,
        args_3: Ptr<handles::DirectHandle<W>>,
        args_4: Ptr<X>,
    ) -> handles::DirectHandle<T_2>
    where
        Self: MakeWith4Args<
                T,
                U,
                V,
                W,
                X,
                T_2,
                Ptr<handles::DirectHandle<T, U>>,
                Ptr<V>,
                Ptr<handles::DirectHandle<W>>,
                Ptr<X>,
                Y,
            >,
    {
        <Self as MakeWith4Args<
            T,
            U,
            V,
            W,
            X,
            T_2,
            Ptr<handles::DirectHandle<T, U>>,
            Ptr<V>,
            Ptr<handles::DirectHandle<W>>,
            Ptr<X>,
            Y,
        >>::make(self, AllocationType::from_raw(ALLOCATION), args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn make_string<T: Copy>(
        &self,
        args: Ptr<DirectHandleString>,
        args_2: Ptr<DirectHandleString>,
        args_3: Ptr<DirectHandleString>,
        args_4: Ptr<i32>,
        args_5: Ptr<i32>,
        args_6: Ptr<i32>,
        args_7: Ptr<i32>,
    ) -> handles::DirectHandle<SourceTextModuleInfoEntry>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<SourceTextModuleInfoEntry>: DirectHandle<T, SourceTextModuleInfoEntry>,
    {
        self.make_with_allocation_source_text_module_info_entry::<T>(
            AllocationType::Old,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
    }

    #[inline]
    pub unsafe fn new_heap_number_from_bits<const ALLOCATION: u8, T: Copy>(&self, bits: usize) -> Handle_2<HeapNumber>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<HeapNumber>: HandleCoverageInfo<T, HeapNumber>,
    {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<HeapNumber>() as i32, AllocationType::from_raw(ALLOCATION), AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let p = HeapObject::operator_new(size_of::<HeapNumber>(), witness.p()).cast::<HeapNumber>();
        p.construct_float64(witness.p(), Float64::from_bits(bits));
        <Ptr<HeapNumber> as HandleCoverageInfo<T, HeapNumber>>::handle(p, <Self as Isolate<T>>::isolate(self))
    }

    pub unsafe fn new_code_wrapper<T: Copy>(&self) -> handles::DirectHandle<CodeWrapper>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<CodeWrapper>: DirectHandle<T, CodeWrapper>,
    {
        self.make_2::<CodeWrapper, { AllocationType::Old as u8 }, T>()
    }

    /// Allocates a fixed array-like object with given map and initialized with
    /// undefined values.
    pub unsafe fn new_fixed_array_with_map<T: Copy>(
        &self,
        map: handles::DirectHandle<Map>,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_2<FixedArray>
    where
        Self: AllocateRawArray + Isolate<T> + UndefinedValue,
        Tagged<FixedArray>: Handle<T, Handle_2<FixedArray>, FixedArray>,
    {
        // Zero-length case must be handled outside, where the knowledge about
        // the map is.
        // DCHECK_LT(0, length);
        self.new_fixed_array_with_filler::<T>(
            map,
            length,
            handles::DirectHandle::from_handle_undefined(<Self as UndefinedValue>::undefined_value(self)),
            allocation,
        )
    }

    pub unsafe fn new_fixed_array_with_filler<T: Copy>(
        &self,
        map: handles::DirectHandle<Map>,
        length: u32,
        filler: handles::DirectHandle<HeapObject>,
        allocation: AllocationType,
    ) -> Handle_2<FixedArray>
    where
        Self: AllocateRawArray + Isolate<T>,
        Tagged<FixedArray>: Handle<T, Handle_2<FixedArray>, FixedArray>,
    {
        let result = self.allocate_raw_fixed_array(length, allocation);
        // DCHECK(ReadOnlyHeap::Contains(*map));
        // DCHECK(ReadOnlyHeap::Contains(*filler));
        result.set_map_after_allocation(
            <Self as Isolate<T>>::isolate(self),
            map.deref(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let array = cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(result);
        array.set_length(length);
        memset_tagged_slot_base(array.raw_field_of_first_element().base, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object(filler.deref_heap_object()), length as usize);
        <Tagged<FixedArray> as Handle<T, Handle_2<FixedArray>, FixedArray>>::handle(
            array,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    /// Allocate a new fixed array with Tagged<Smi>(0) entries.
    pub unsafe fn new_fixed_array_with_zeroes<T: Copy>(
        &self,
        length: u32,
        allocation: AllocationType,
    ) -> handles::DirectHandle<FixedArray>
    where
        Self: EmptyFixedArray + AllocateRawArray + Isolate<T> + ReadOnlyRoots,
        Tagged<FixedArray>: DirectHandleAbstractCode<T, FixedArray, Handle_2<FixedArray>>,
    {
        if length == 0 {
            return handles::DirectHandle::from_handle(<Self as EmptyFixedArray>::empty_fixed_array(
                &self.impl_().cast::<Self>(),
            ));
        }
        if length > FixedArray::MAX_LENGTH {
            fatal_no_security_impact(c"Invalid FixedArray size %d".p(), rt::va!(length));
        }
        let result = self.allocate_raw_fixed_array(length, allocation);
        result.set_map_after_allocation(
            <Self as Isolate<T>>::isolate(self),
            Tagged::from_tagged_read_only(<Self as ReadOnlyRoots>::read_only_roots(self).fixed_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let array = cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(result);
        array.set_length(length);
        memset_tagged_slot_base(
            array.raw_field_of_first_element().base,
            TaggedUnion::from_tagged_smi(Smi::zero()),
            length as usize,
        );
        <Tagged<FixedArray> as DirectHandleAbstractCode<T, FixedArray, Handle_2<FixedArray>>>::direct_handle(
            array,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    /// Allocates a weak fixed array-like object with given map and initialized
    /// with undefined values. Length must be > 0.
    pub unsafe fn new_weak_fixed_array_with_map<T: Copy>(
        &self,
        map: Tagged<Map>,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_2<WeakFixedArray>
    where
        Self: AllocateRawArray + Isolate<T> + ReadOnlyRoots,
        Tagged<WeakFixedArray>: Handle<T, Handle_2<WeakFixedArray>, WeakFixedArray>,
    {
        // Zero-length case must be handled outside.
        // DCHECK_LT(0, length);
        // DCHECK(ReadOnlyHeap::Contains(map));
        let result = <Self as AllocateRawArray>::allocate_raw_array(
            self,
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::size_for(length as i32),
            allocation,
            AllocationHint::new(),
            AllocationAlignment::TaggedAligned,
        );
        result.set_map_after_allocation(<Self as Isolate<T>>::isolate(self), map, WriteBarrierMode::SKIP_WRITE_BARRIER);
        let array = cast::<WeakFixedArray, HeapObject, _, Tagged<WeakFixedArray>>(result);
        array.set_length(length);
        memset_tagged_slot_base(
            CompressedObjectSlot::from_slot_base(array.raw_field_of_first_element_2().base).base,
            TaggedUnion::from_tagged_read_only(<Self as ReadOnlyRoots>::read_only_roots(self).undefined_value()),
            length as usize,
        );
        <Tagged<WeakFixedArray> as Handle<T, Handle_2<WeakFixedArray>, WeakFixedArray>>::handle(
            array,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    /// Allocates a trusted weak fixed array in trusted space, initialized with
    /// zeros.
    pub unsafe fn new_trusted_weak_fixed_array<T: Copy>(&self, length: u32) -> Handle_2<TrustedWeakFixedArray>
    where
        Self: EmptyTrustedWeakFixedArray + Isolate<T>,
        TaggedArrayBase<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase>:
            Allocate<T, TrustedWeakFixedArray, { TrustedWeakFixedArray::MAP_ROOT_INDEX as u16 }>,
    {
        // TODO(saelo): Move this check to TrustedWeakFixedArray::New once we have a
        // RO trusted space.
        if length == 0 {
            return <Self as EmptyTrustedWeakFixedArray>::empty_trusted_weak_fixed_array(self);
        }
        TrustedWeakFixedArray::make::<T>(<Self as Isolate<T>>::isolate(self), length)
    }

    /// Allocates a protected weak fixed array in trusted space, initialized with
    /// zeros.
    pub unsafe fn new_protected_weak_fixed_array<T: Copy>(&self, length: u32) -> Handle_2<ProtectedWeakFixedArray>
    where
        Self: EmptyProtectedWeakFixedArray + Isolate<T>,
        TaggedArrayBaseProtectedWeakFixedArray:
            Allocate<T, ProtectedWeakFixedArray, { ProtectedWeakFixedArray::MAP_ROOT_INDEX as u16 }>,
    {
        // TODO(saelo): Move this check to ProtectedWeakFixedArray::New once we have
        // a RO trusted space.
        if length == 0 {
            return <Self as EmptyProtectedWeakFixedArray>::empty_protected_weak_fixed_array(self);
        }
        ProtectedWeakFixedArray::make::<T>(<Self as Isolate<T>>::isolate(self), length)
    }

    pub unsafe fn new_deoptimization_frame_translation(
        &self,
        length: u32,
    ) -> handles::DirectHandle<DeoptimizationFrameTranslation>
    where
        Self: NewTrustedByteArray,
    {
        handles::DirectHandle::from_handle(trusted_cast::<
            DeoptimizationFrameTranslation,
            TrustedByteArray,
            _,
            Handle_2<DeoptimizationFrameTranslation>,
        >(<Self as NewTrustedByteArray>::new_trusted_byte_array(
            self,
            length,
            AllocationType::Trusted,
        )))
    }

    /// Allocates a BytecodeArray object.
    /// The returned object will not yet be "published" (accessible from within
    /// the sandbox) as it must first be verified by the sandbox's
    /// BytecodeVerifier. Only afterwards will the object be usable.
    pub unsafe fn new_bytecode_array<T: Copy>(
        &self,
        length: i32,
        raw_bytecodes: Ptr<u8>,
        frame_size: i32,
        parameter_count: u16,
        max_arguments: u16,
        constant_pool: handles::DirectHandle<TrustedFixedArray>,
        handler_table: handles::DirectHandle<TrustedByteArray>,
    ) -> Handle_2<BytecodeArray>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T> + AllocateRawWithImmortalMap,
        Ptr<BytecodeWrapper>: DirectHandle<T, BytecodeWrapper>,
        ExposedTrustedObject: InitDontPublish<T>,
        Tagged<BytecodeArray>: Handle<T, Handle_2<BytecodeArray>, BytecodeArray>,
    {
        if length < 0 || length > BytecodeArray::MAX_LENGTH {
            fatal_no_security_impact(c"Fatal JavaScript invalid size error %d".p(), rt::va!(length));
        }
        let wrapper = self.new_bytecode_wrapper::<T>(AllocationType::Old);
        let size = BytecodeArray::size_for(length);
        let result = <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            self,
            size,
            AllocationType::Trusted,
            Tagged::from_tagged_read_only(<Self as ReadOnlyRoots>::read_only_roots(self).bytecode_array_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let instance = trusted_cast::<BytecodeArray, HeapObject, _, Tagged<BytecodeArray>>(result);
        // BytecodeArrays are initially unpublished and are only published to the
        // sandbox after bytecode verification.
        <ExposedTrustedObject as InitDontPublish<T>>::init_dont_publish(&instance, <Self as Isolate<T>>::isolate(self));
        instance.set_length(length);
        instance.set_frame_size(frame_size);
        instance.set_parameter_count(parameter_count);
        instance.set_max_arguments(max_arguments);
        instance.set_incoming_new_target_or_generator_register(Register::invalid_value());
        instance.set_constant_pool(constant_pool.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        instance.set_handler_table(handler_table.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        instance.clear_source_position_table(RELEASE_STORE);
        instance.set_wrapper(wrapper.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        copy_bytes(Ptr::new(instance.get_first_bytecode_address() as *mut u8), raw_bytecodes, length as usize);
        instance.clear_padding();
        <Tagged<BytecodeArray> as Handle<T, Handle_2<BytecodeArray>, BytecodeArray>>::handle(
            instance,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    // DCHECK(allocation == AllocationType::Old || allocation == AllocationType::SharedOld);
    pub unsafe fn new_bytecode_wrapper<T: Copy>(
        &self,
        allocation: AllocationType,
    ) -> handles::DirectHandle<BytecodeWrapper>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<BytecodeWrapper>: DirectHandle<T, BytecodeWrapper>,
    {
        self.make_with_allocation_bytecode_wrapper::<T>(allocation)
    }

    pub unsafe fn new_sloppy_arguments_elements<T: Copy>(
        &self,
        length: u32,
        context: handles::DirectHandle<Context>,
        arguments: handles::DirectHandle<FixedArray>,
        allocation: AllocationType,
    ) -> handles::DirectHandle<SloppyArgumentsElements>
    where
        Self: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<T>,
        Tagged<SloppyArgumentsElements>:
            DirectHandleAbstractCode<T, SloppyArgumentsElements, Handle_2<SloppyArgumentsElements>>,
    {
        let result = cast::<SloppyArgumentsElements, HeapObject, _, Tagged<SloppyArgumentsElements>>(
            <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
                self,
                <TaggedArrayBase<SloppyArgumentsElements, Union<Smi, Hole>>>::size_for(length as i32),
                allocation,
                Tagged::from_tagged_read_only(
                    <Self as ReadOnlyRoots>::read_only_roots(self).sloppy_arguments_elements_map(),
                ),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        let write_barrier_mode: WriteBarrierMode = if matches!(allocation, AllocationType::Young) {
            WriteBarrierMode::SKIP_WRITE_BARRIER
        } else {
            WriteBarrierMode::UPDATE_WRITE_BARRIER
        };
        result.set_length(length);
        result.set_context(context.deref(), write_barrier_mode);
        result.set_arguments(TaggedUnion::from_tagged(arguments.deref()), write_barrier_mode);
        <Tagged<SloppyArgumentsElements> as DirectHandleAbstractCode<
            T,
            SloppyArgumentsElements,
            Handle_2<SloppyArgumentsElements>,
        >>::direct_handle(result, <Self as Isolate<T>>::isolate(self))
    }

    pub unsafe fn new_array_list<T: Copy>(
        &self,
        size: u32,
        allocation: AllocationType,
    ) -> handles::DirectHandle<ArrayList>
    where
        ArrayList: MakeWithIsolate<T>,
        Self: Isolate<T>,
    {
        <ArrayList as MakeWithIsolate<T>>::make(<Self as Isolate<T>>::isolate(self), size, allocation)
    }

    pub unsafe fn new_shared_function_info_for_literal<T: Copy>(
        &self,
        literal: Ptr<FunctionLiteral>,
        script: handles::DirectHandle<Script>,
        is_toplevel: bool,
    ) -> Handle_2<SharedFunctionInfo>
    where
        Self: NewSharedFunctionInfo + Isolate<T> + ReadOnlyRoots,
        AstConsString: AllocateFlat<T>,
        SharedFunctionInfo: CreateAndSetUncompiledData<T>,
        IsolateForSandbox: New<T>,
    {
        let kind = literal.kind();
        let shared = self.new_shared_function_info_string(
            MaybeDirectHandle::from_maybe_handle(literal.get_name(<Self as Isolate<T>>::isolate(self))),
            MaybeDirectHandle::new(),
            builtin::CompileLazy,
            0,
            DONT_ADAPT,
            kind,
        );
        shared.set_function_literal_id(literal.function_literal_id(), RELAXED_STORE);
        literal.set_shared_function_info(shared);
        SharedFunctionInfo::init_from_function_literal::<T>(<Self as Isolate<T>>::isolate(self), literal, is_toplevel);
        shared.set_script_isolate_for_sandbox(
            <IsolateForSandbox as New<T>>::new(<Self as Isolate<T>>::isolate(self)),
            <Self as ReadOnlyRoots>::read_only_roots(self),
            script.deref().base,
            literal.function_literal_id(),
            false,
        );
        shared
    }

    pub unsafe fn new_shared_function_info_wrapper<T: Copy>(
        &self,
        sfi: handles::DirectHandle<SharedFunctionInfo>,
    ) -> handles::DirectHandle<SharedFunctionInfoWrapper>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        Tagged<SharedFunctionInfoWrapper>:
            DirectHandleAbstractCode<T, SharedFunctionInfoWrapper, Handle_2<SharedFunctionInfoWrapper>>,
    {
        let map = Tagged::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(self).shared_function_info_wrapper_map(),
        );
        let wrapper = trusted_cast::<SharedFunctionInfoWrapper, HeapObject, _, Tagged<SharedFunctionInfoWrapper>>(
            self.new_with_immortal_map(map, AllocationType::Trusted),
        );
        wrapper.set_shared_info(sfi.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        <Tagged<SharedFunctionInfoWrapper> as DirectHandleAbstractCode<
            T,
            SharedFunctionInfoWrapper,
            Handle_2<SharedFunctionInfoWrapper>,
        >>::direct_handle(wrapper, <Self as Isolate<T>>::isolate(self))
    }

    pub unsafe fn new_preparse_data<T: Copy>(&self, data_length: i32, children_length: i32) -> Handle_2<PreparseData>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<PreparseData>: HandleCoverageInfo<T, PreparseData>,
    {
        let size = PreparseData::size_for(data_length, children_length);
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size, AllocationType::Old, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let p = HeapObject::operator_new(size_of::<PreparseData>(), witness.p()).cast::<PreparseData>();
        p.construct(witness.p(), data_length, children_length);
        <Ptr<PreparseData> as HandleCoverageInfo<T, PreparseData>>::handle(p, <Self as Isolate<T>>::isolate(self))
    }

    pub unsafe fn new_uncompiled_data_without_preparse_data<T: Copy>(
        &self,
        inferred_name: handles::DirectHandle<String>,
        start_position: i32,
        end_position: i32,
    ) -> handles::DirectHandle<UncompiledDataWithoutPreparseData>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        ExposedTrustedObject: InitAndPublish<T>,
        Tagged<UncompiledDataWithoutPreparseData>:
            DirectHandleAbstractCode<T, UncompiledDataWithoutPreparseData, Handle_2<UncompiledDataWithoutPreparseData>>,
    {
        let size = size_of::<UncompiledDataWithoutPreparseData>() as i32;
        let map = Tagged::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(self).uncompiled_data_without_preparse_data_map(),
        );
        let result = trusted_cast::<
            UncompiledDataWithoutPreparseData,
            HeapObject,
            _,
            Tagged<UncompiledDataWithoutPreparseData>,
        >(<Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            self,
            size,
            AllocationType::Trusted,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        ));
        result.set_inferred_name(inferred_name.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_start_position(start_position);
        result.set_end_position(end_position);
        <ExposedTrustedObject as InitAndPublish<T>>::init_and_publish(&result, <Self as Isolate<T>>::isolate(self));
        <Tagged<UncompiledDataWithoutPreparseData> as DirectHandleAbstractCode<
            T,
            UncompiledDataWithoutPreparseData,
            Handle_2<UncompiledDataWithoutPreparseData>,
        >>::direct_handle(result, <Self as Isolate<T>>::isolate(self))
    }

    pub unsafe fn new_uncompiled_data_with_preparse_data<T: Copy>(
        &self,
        inferred_name: handles::DirectHandle<String>,
        start_position: i32,
        end_position: i32,
        preparse_data: handles::DirectHandle<PreparseData>,
    ) -> handles::DirectHandle<UncompiledDataWithPreparseData>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        ExposedTrustedObject: InitAndPublish<T>,
        Tagged<UncompiledDataWithPreparseData>:
            DirectHandleAbstractCode<T, UncompiledDataWithPreparseData, Handle_2<UncompiledDataWithPreparseData>>,
    {
        let size = size_of::<UncompiledDataWithPreparseData>() as i32;
        let map = Tagged::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(self).uncompiled_data_with_preparse_data_map(),
        );
        let result =
            trusted_cast::<UncompiledDataWithPreparseData, HeapObject, _, Tagged<UncompiledDataWithPreparseData>>(
                <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
                    self,
                    size,
                    AllocationType::Trusted,
                    map,
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            );
        result.set_inferred_name(inferred_name.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_start_position(start_position);
        result.set_end_position(end_position);
        result.set_preparse_data(preparse_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        <ExposedTrustedObject as InitAndPublish<T>>::init_and_publish(&result, <Self as Isolate<T>>::isolate(self));
        <Tagged<UncompiledDataWithPreparseData> as DirectHandleAbstractCode<
            T,
            UncompiledDataWithPreparseData,
            Handle_2<UncompiledDataWithPreparseData>,
        >>::direct_handle(result, <Self as Isolate<T>>::isolate(self))
    }

    pub unsafe fn new_uncompiled_data_without_preparse_data_with_job<T: Copy>(
        &self,
        inferred_name: handles::DirectHandle<String>,
        start_position: i32,
        end_position: i32,
    ) -> handles::DirectHandle<UncompiledDataWithoutPreparseDataWithJob>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        ExposedTrustedObject: InitAndPublish<T>,
        Tagged<UncompiledDataWithoutPreparseDataWithJob>: DirectHandleAbstractCode<
                T,
                UncompiledDataWithoutPreparseDataWithJob,
                Handle_2<UncompiledDataWithoutPreparseDataWithJob>,
            >,
    {
        let size = size_of::<UncompiledDataWithoutPreparseDataWithJob>() as i32;
        let map = Tagged::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(self).uncompiled_data_without_preparse_data_with_job_map(),
        );
        let result = trusted_cast::<
            UncompiledDataWithoutPreparseDataWithJob,
            HeapObject,
            _,
            Tagged<UncompiledDataWithoutPreparseDataWithJob>,
        >(<Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            self,
            size,
            AllocationType::Trusted,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        ));
        result.set_inferred_name(inferred_name.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_start_position(start_position);
        result.set_end_position(end_position);
        result.set_job(NULL_ADDRESS);
        <ExposedTrustedObject as InitAndPublish<T>>::init_and_publish(&result, <Self as Isolate<T>>::isolate(self));
        <Tagged<UncompiledDataWithoutPreparseDataWithJob> as DirectHandleAbstractCode<
            T,
            UncompiledDataWithoutPreparseDataWithJob,
            Handle_2<UncompiledDataWithoutPreparseDataWithJob>,
        >>::direct_handle(result, <Self as Isolate<T>>::isolate(self))
    }

    pub unsafe fn new_uncompiled_data_with_preparse_data_and_job<T: Copy>(
        &self,
        inferred_name: handles::DirectHandle<String>,
        start_position: i32,
        end_position: i32,
        preparse_data: handles::DirectHandle<PreparseData>,
    ) -> handles::DirectHandle<UncompiledDataWithPreparseDataAndJob>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        ExposedTrustedObject: InitAndPublish<T>,
        Tagged<UncompiledDataWithPreparseDataAndJob>: DirectHandleAbstractCode<
                T,
                UncompiledDataWithPreparseDataAndJob,
                Handle_2<UncompiledDataWithPreparseDataAndJob>,
            >,
    {
        let size = size_of::<UncompiledDataWithPreparseDataAndJob>() as i32;
        let map = Tagged::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(self).uncompiled_data_with_preparse_data_and_job_map(),
        );
        let result = trusted_cast::<
            UncompiledDataWithPreparseDataAndJob,
            HeapObject,
            _,
            Tagged<UncompiledDataWithPreparseDataAndJob>,
        >(<Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            self,
            size,
            AllocationType::Trusted,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        ));
        result.set_inferred_name(inferred_name.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_start_position(start_position);
        result.set_end_position(end_position);
        result.set_preparse_data(preparse_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_job(NULL_ADDRESS);
        <ExposedTrustedObject as InitAndPublish<T>>::init_and_publish(&result, <Self as Isolate<T>>::isolate(self));
        <Tagged<UncompiledDataWithPreparseDataAndJob> as DirectHandleAbstractCode<
            T,
            UncompiledDataWithPreparseDataAndJob,
            Handle_2<UncompiledDataWithPreparseDataAndJob>,
        >>::direct_handle(result, <Self as Isolate<T>>::isolate(self))
    }

    pub unsafe fn new_shared_function_info_string(
        &self,
        maybe_name: MaybeDirectHandle<String>,
        maybe_function_data: MaybeDirectHandle<HeapObject>,
        builtin: Builtin,
        len: i32,
        adapt: AdaptArguments,
        kind: FunctionKind,
    ) -> Handle_2<SharedFunctionInfo>
    where
        Self: NewSharedFunctionInfo,
    {
        let shared = <Self as NewSharedFunctionInfo>::new_shared_function_info(self, AllocationType::Old);
        let raw = shared.deref();
        // Function names are assumed to be flat elsewhere.
        let mut shared_name = <handles::DirectHandle<String>>::new();
        let has_shared_name = maybe_name.to_handle(shared_name.p());
        if has_shared_name {
            // DCHECK(shared_name->is_flat());
            raw.set_name_or_scope_info(
                TaggedUnionString::from_tagged(shared_name.deref()),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // DCHECK_EQ(raw->name_or_scope_info(ACQUIRE_LOAD), SharedFunctionInfo::NO_SHARED_NAME_SENTINEL);
        }
        let mut function_data = <handles::DirectHandle<HeapObject>>::new();
        if maybe_function_data.to_handle(function_data.p()) {
            // If we pass function_data then we shouldn't pass a builtin index, and
            // the function_data should not be code with a builtin.
            // DCHECK(!Builtins::is_builtin_id(builtin));
            // DCHECK(!IsInstructionStream(*function_data));
            // DCHECK(!IsCode(*function_data));
            if is_exposed_trusted_object(function_data.deref_heap_object()) {
                raw.set_trusted_data(
                    trusted_cast::<ExposedTrustedObject, HeapObject, _, _>(function_data.deref_heap_object()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            } else {
                raw.set_untrusted_data(
                    TaggedObject::from_tagged_impl(function_data.deref_heap_object().base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        } else if Builtins::IsBuiltinId(builtin) {
            raw.set_builtin_id(builtin);
            // DCHECK(raw->has_builtin_id());
            // DCHECK_EQ(Builtin::Illegal, raw->builtin_id());
        }
        raw.calculate_construct_as_builtin();
        raw.set_kind(kind);
        if *adapt.to_ref() {
            raw.set_formal_parameter_count(js_parameter_count(len) as u16);
        } else {
            raw.dont_adapt_arguments();
        }
        raw.set_length(len as u16);
        // DCHECK_IMPLIES(raw->has_builtin_id(), Builtins::check_formal_parameter_count(raw->builtin_id(), raw->length(),
        //     raw->internal_formal_parameter_count_with_receiver()));
        shared
    }

    /// Allocates a fixed array for name-value pairs of boilerplate properties and
    /// records the number of properties we need to store in the backing store.
    pub unsafe fn new_object_boilerplate_description<T: Copy>(
        &self,
        boilerplate: u32,
        backing_store_size: u32,
    ) -> Handle_2<ObjectBoilerplateDescription>
    where
        TaggedArrayBase<ObjectBoilerplateDescription, Object>:
            Allocate<T, ObjectBoilerplateDescription, { ObjectBoilerplateDescription::MAP_ROOT_INDEX as u16 }>,
        roots::ReadOnlyRoots: hash_table::New<T>,
        Self: Isolate<T>,
    {
        ObjectBoilerplateDescription::make::<T>(
            <Self as Isolate<T>>::isolate(self),
            boilerplate,
            backing_store_size,
            AllocationType::Old,
        )
    }

    /// Create a new ArrayBoilerplateDescription struct.
    pub unsafe fn new_array_boilerplate_description<T: Copy>(
        &self,
        mut elements_kind: ElementsKind,
        mut constant_values: handles::DirectHandle<FixedArrayBase>,
    ) -> Handle_2<ArrayBoilerplateDescription>
    where
        handles::DirectHandle<ArrayBoilerplateDescription>: IndirectHandle<T, Handle_2<ArrayBoilerplateDescription>>,
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<ArrayBoilerplateDescription>: DirectHandle<T, ArrayBoilerplateDescription>,
    {
        <handles::DirectHandle<ArrayBoilerplateDescription> as IndirectHandle<T, Handle_2<ArrayBoilerplateDescription>>>::indirect_handle(self.make::<ArrayBoilerplateDescription, { AllocationType::Old as u8 }, Ptr<ElementsKind>, _, _, handles::DirectHandle<FixedArrayBase>, T>(elements_kind.p(), constant_values.p()), <Self as Isolate<T>>::isolate(self))
    }

    pub unsafe fn new_regexp_boilerplate_description<T: Copy>(
        &self,
        mut data: handles::DirectHandle<RegExpData>,
        mut flags: TaggedSmi,
    ) -> handles::DirectHandle<RegExpBoilerplateDescription>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<RegExpBoilerplateDescription>: DirectHandle<T, RegExpBoilerplateDescription>,
    {
        self.make::<RegExpBoilerplateDescription, { AllocationType::Old as u8 }, Ptr<handles::DirectHandle<RegExpData>>, _, _, TaggedSmi, T>(data.p(), flags.p())
    }

    /// Create a new TemplateObjectDescription struct.
    pub unsafe fn new_template_object_description<T: Copy>(
        &self,
        mut raw_strings: handles::DirectHandle<FixedArray>,
        mut cooked_strings: handles::DirectHandle<FixedArray>,
    ) -> Handle_2<TemplateObjectDescription>
    where
        handles::DirectHandle<TemplateObjectDescription>: IndirectHandle<T, Handle_2<TemplateObjectDescription>>,
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<TemplateObjectDescription>: DirectHandle<T, TemplateObjectDescription>,
    {
        <handles::DirectHandle<TemplateObjectDescription> as IndirectHandle<T, Handle_2<TemplateObjectDescription>>>::indirect_handle(self.make::<TemplateObjectDescription, { AllocationType::Old as u8 }, Ptr<handles::DirectHandle<FixedArray>>, _, _, handles::DirectHandle<FixedArray>, T>(raw_strings.p(), cooked_strings.p()), <Self as Isolate<T>>::isolate(self))
    }

    /// Allocates a FeedbackMetadata object and zeroes the data section.
    pub unsafe fn new_feedback_metadata<T: Copy>(
        &self,
        slot_count: i32,
        create_closure_slot_count: i32,
        allocation: AllocationType,
    ) -> Handle_2<FeedbackMetadata>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<FeedbackMetadata>: HandleCoverageInfo<T, FeedbackMetadata>,
    {
        // DCHECK_LE(0, slot_count);
        let size = FeedbackMetadata::size_for(slot_count, create_closure_slot_count);
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        // Fields have been zeroed out but not initialized, so this object will not
        // pass object verification at this point.
        let p = HeapObject::operator_new(size_of::<FeedbackMetadata>(), witness.p()).cast::<FeedbackMetadata>();
        p.construct(witness.p(), slot_count, create_closure_slot_count);
        <Ptr<FeedbackMetadata> as HandleCoverageInfo<T, FeedbackMetadata>>::handle(
            p,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    pub unsafe fn new_coverage_info<T: Copy>(&self, slots: Ptr<ZoneVector<SourceRange>>) -> Handle_2<CoverageInfo>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<CoverageInfo>: HandleCoverageInfo<T, CoverageInfo>,
    {
        let slot_count = slots.size() as i32;
        let size = CoverageInfo::size_for(slot_count);
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size, AllocationType::Old, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let p = HeapObject::operator_new(size_of::<CoverageInfo>(), witness.p()).cast::<CoverageInfo>();
        p.construct(witness.p(), slots);
        <Ptr<CoverageInfo> as HandleCoverageInfo<T, CoverageInfo>>::handle(p, <Self as Isolate<T>>::isolate(self))
    }

    pub unsafe fn make_or_find_two_character_string(&self, c1: u16, c2: u16) -> Handle_2<String>
    where
        Self: ReadOnlyRoots + InternalizeStringWithKey<OneByteStringKey> + InternalizeStringWithKey<TwoByteStringKey>,
    {
        if (c1 | c2) <= Latin1::MAX_CHAR {
            let mut buffer: [u8; 2] = [c1 as u8, c2 as u8];
            return Handle_2::from_handle(self.internalize_string_u8(Vector::with_data(buffer.p().cast(), 2)));
        }
        let mut buffer: [u16; 2] = [c1, c2];
        Handle_2::from_handle(self.internalize_string_u16(Vector::with_data(buffer.p().cast(), 2)))
    }

    pub unsafe fn internalize_string_u8(&self, string: Vector<u8>) -> Handle_2<InternalizedString>
    where
        Self: ReadOnlyRoots + InternalizeStringWithKey<OneByteStringKey>,
    {
        rt::local!(
            key = OneByteStringKey::construct(
                string,
                HashSeed::from_read_only_roots(<Self as ReadOnlyRoots>::read_only_roots(self))
            )
        );
        <Self as InternalizeStringWithKey<OneByteStringKey>>::internalize_string_with_key(self, key)
    }

    pub unsafe fn internalize_string_u16(&self, string: Vector<u16>) -> Handle_2<InternalizedString>
    where
        Self: ReadOnlyRoots + InternalizeStringWithKey<TwoByteStringKey>,
    {
        rt::local!(
            key = TwoByteStringKey::construct(
                string,
                HashSeed::from_read_only_roots(<Self as ReadOnlyRoots>::read_only_roots(self))
            )
        );
        <Self as InternalizeStringWithKey<TwoByteStringKey>>::internalize_string_with_key(self, key)
    }

    pub unsafe fn new_one_byte_internalized_string(
        &self,
        str_: Vector<u8>,
        raw_hash_field: u32,
    ) -> Handle_2<InternalizedString>
    where
        Self: AllocateRawOneByteInternalizedString,
    {
        let result = <Self as AllocateRawOneByteInternalizedString>::allocate_raw_one_byte_internalized_string(
            self,
            str_.length(),
            raw_hash_field,
        );
        // No synchronization is needed since the shared string hasn't yet escaped to
        // script.
        let no_gc = DisallowGarbageCollection::new();
        {
            let object = result.arrow().arrow();
            rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
            mem_copy(object.get_chars_with_access_guard(no_gc, t).cast(), str_.begin().cast(), str_.length() as usize);
        }
        cast::<InternalizedString, SeqOneByteString, _, _>(result)
    }

    pub unsafe fn new_two_byte_internalized_string(
        &self,
        str_: Vector<u16>,
        raw_hash_field: u32,
    ) -> Handle_2<InternalizedString>
    where
        Self: AllocateRawTwoByteInternalizedString,
    {
        // DCHECK(!String::is_one_byte(str.begin(), str.length()));
        let result = <Self as AllocateRawTwoByteInternalizedString>::allocate_raw_two_byte_internalized_string(
            self,
            str_.length(),
            raw_hash_field,
        );
        // No synchronization is needed since the shared string hasn't yet escaped to
        // script.
        let no_gc = DisallowGarbageCollection::new();
        {
            let object = result.arrow().arrow();
            rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
            mem_copy(
                object.get_chars_with_access_guard(no_gc, t).cast(),
                str_.begin().cast(),
                str_.length().wrapping_mul(UC16_SIZE) as usize,
            );
        }
        cast::<InternalizedString, SeqTwoByteString, _, _>(result)
    }

    pub unsafe fn new_one_byte_internalized_string_from_two_byte(
        &self,
        str_: Vector<u16>,
        raw_hash_field: u32,
    ) -> handles::DirectHandle<InternalizedString>
    where
        Self: AllocateRawOneByteInternalizedString,
    {
        let result = <handles::DirectHandle<SeqOneByteString>>::from_handle(
            <Self as AllocateRawOneByteInternalizedString>::allocate_raw_one_byte_internalized_string(
                self,
                str_.length(),
                raw_hash_field,
            ),
        );
        let no_gc = DisallowGarbageCollection::new();
        {
            let object = result.arrow().arrow().arrow();
            rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
            copy_chars_u16_u8(
                object.get_chars_with_access_guard(no_gc, t).raw(),
                str_.begin().raw(),
                str_.length() as usize,
            );
        }
        cast::<InternalizedString, SeqOneByteString, _, _>(result)
    }

    /// Allocates and partially initializes an one-byte or two-byte String. The
    /// characters of the string are uninitialized. Currently used in regexp code
    /// only, where they are allocated in old space.
    pub unsafe fn new_raw_one_byte_string(
        &self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle<SeqOneByteString>
    where
        Self: ReadOnlyRoots + NewRawStringWithMap + RefineAllocationTypeForInPlaceInternalizableString,
    {
        // TODO(manoskouk): This sometimes uses a shared allocation type. We might
        // have to find its usages and add publish guards.
        let map =
            Tagged::from_tagged_read_only(<Self as ReadOnlyRoots>::read_only_roots(self).seq_one_byte_string_map());
        <Self as NewRawStringWithMap>::new_raw_string_with_map(self, length, map, <Self as RefineAllocationTypeForInPlaceInternalizableString>::refine_allocation_type_for_in_place_internalizable_string(self, allocation, map), hint)
    }

    pub unsafe fn new_raw_two_byte_string(
        &self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle<SeqTwoByteString>
    where
        Self: ReadOnlyRoots + NewRawStringWithMap_2 + RefineAllocationTypeForInPlaceInternalizableString,
    {
        // TODO(manoskouk): This sometimes uses a shared allocation type. We might
        // have to find its usages and add publish guards.
        let map =
            Tagged::from_tagged_read_only(<Self as ReadOnlyRoots>::read_only_roots(self).seq_two_byte_string_map());
        <Self as NewRawStringWithMap_2>::new_raw_string_with_map(self, length, map, <Self as RefineAllocationTypeForInPlaceInternalizableString>::refine_allocation_type_for_in_place_internalizable_string(self, allocation, map), hint)
    }

    pub unsafe fn new_raw_shared_one_byte_string(&self, length: u32) -> MaybeHandle<SeqOneByteString>
    where
        Self: NewRawStringWithMap + ReadOnlyRoots,
    {
        <Self as NewRawStringWithMap>::new_raw_string_with_map(
            self,
            length,
            Tagged::from_tagged_read_only(
                <Self as ReadOnlyRoots>::read_only_roots(self).shared_seq_one_byte_string_map(),
            ),
            AllocationType::SharedOld,
            AllocationHint::new(),
        )
    }

    pub unsafe fn new_raw_shared_two_byte_string(&self, length: u32) -> MaybeHandle<SeqTwoByteString>
    where
        Self: NewRawStringWithMap_2 + ReadOnlyRoots,
    {
        <Self as NewRawStringWithMap_2>::new_raw_string_with_map(
            self,
            length,
            Tagged::from_tagged_read_only(
                <Self as ReadOnlyRoots>::read_only_roots(self).shared_seq_two_byte_string_map(),
            ),
            AllocationType::SharedOld,
            AllocationHint::new(),
        )
    }

    pub unsafe fn new_cons_string_string_2<T: Copy>(
        &self,
        left: handles::DirectHandle<String>,
        right: handles::DirectHandle<String>,
        length: i32,
        one_byte: bool,
        allocation: AllocationType,
    ) -> Handle_2<String>
    where
        Self: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<T>,
        Tagged<ConsString>: Handle<T, Handle_2<ConsString>, ConsString>,
    {
        synchronization_point!(string_view::of(c"NewConsString"));
        // DCHECK_GE(length, ConsString::MIN_LENGTH);
        // DCHECK_LE(length, String::MAX_LENGTH);
        // If either of the inputs is thin, it means this is a background compilation
        // thread and the main thread made it thin after our check.
        // DCHECK_IMPLIES(is_thin_string(*left), !LocalHeap::Current()->is_main_thread());
        // DCHECK_IMPLIES(is_thin_string(*right), !LocalHeap::Current()->is_main_thread());
        let result = cast::<ConsString, HeapObject, TaggedHeapObject, Tagged<ConsString>>(if one_byte {
            self.new_with_immortal_map(
                Tagged::from_tagged_read_only(
                    <Self as ReadOnlyRoots>::read_only_roots(self).cons_one_byte_string_map(),
                ),
                allocation,
            )
        } else {
            self.new_with_immortal_map(
                Tagged::from_tagged_read_only(
                    <Self as ReadOnlyRoots>::read_only_roots(self).cons_two_byte_string_map(),
                ),
                allocation,
            )
        });
        let no_gc = DisallowGarbageCollection::new();
        rt::object!(WriteBarrierModeScope, mut mode = result.get_write_barrier_mode(no_gc));
        result.set_raw_hash_field(Name::EMPTY_HASH_FIELD as u32);
        result.set_length(length as u32);
        result.set_first(left.deref(), mode.deref());
        result.set_second(right.deref(), mode.deref());
        Handle_2::from_handle(<Tagged<ConsString> as Handle<T, Handle_2<ConsString>, ConsString>>::handle(
            result,
            <Self as Isolate<T>>::isolate(self),
        ))
    }

    pub unsafe fn number_to_string_with_number(
        &self,
        number: handles::DirectHandle<Object, handles::Handle<Object>>,
        mode: NumberCacheMode,
    ) -> Handle_2<String>
    where
        Self: SmiToString + DoubleToString,
    {
        if is_smi_object(number.deref_object()) {
            return <Self as SmiToString>::smi_to_string(
                self,
                cast::<Smi, Object, _, TaggedSmi>(number.deref_object()),
                mode,
            );
        }
        let double_value = cast::<HeapNumber, Object, _, handles::DirectHandle<HeapNumber>>(number).value();
        // Try to canonicalize doubles.
        <Self as DoubleToString>::double_to_string(self, double_value, true, mode)
    }

    /// Allocates a new BigInt with {length} digits. Only to be used by
    /// MutableBigInt::New*.
    pub unsafe fn new_bigint<T: Copy>(
        &self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_2<FreshlyAllocatedBigInt>
    where
        Self: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<T>,
        Tagged<FreshlyAllocatedBigInt>: Handle<T, Handle_2<FreshlyAllocatedBigInt>, FreshlyAllocatedBigInt>,
    {
        if length > BigIntBase::MAX_LENGTH {
            fatal_no_security_impact(c"Fatal JavaScript invalid size error %d".p(), rt::va!(length));
        }
        let result = <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            self,
            BigInt::size_for(length) as i32,
            allocation,
            Tagged::from_tagged_read_only(<Self as ReadOnlyRoots>::read_only_roots(self).bigint_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let bigint = cast::<FreshlyAllocatedBigInt, HeapObject, _, Tagged<FreshlyAllocatedBigInt>>(result);
        <Tagged<FreshlyAllocatedBigInt> as Handle<T, Handle_2<FreshlyAllocatedBigInt>, FreshlyAllocatedBigInt>>::handle(
            bigint,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    /// Create a serialized scope info.
    pub unsafe fn new_scope_info<T: Copy>(&self, length: i32, type_: AllocationType) -> Handle_2<ScopeInfo>
    where
        Self: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<T>,
        Tagged<ScopeInfo>: Handle<T, Handle_2<ScopeInfo>, ScopeInfo>,
    {
        // DCHECK(type == AllocationType::Old || type == AllocationType::ReadOnly);
        let size = ScopeInfo::size_for(length);
        let obj = <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            self,
            size,
            type_,
            Tagged::from_tagged_read_only(<Self as ReadOnlyRoots>::read_only_roots(self).scope_info_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let scope_info = cast::<ScopeInfo, HeapObject, _, Tagged<ScopeInfo>>(obj);
        scope_info.initialize_tagged_members(
            TaggedObject::from_tagged_impl(
                <Self as ReadOnlyRoots>::read_only_roots(self).undefined_value().base.base.base,
            ),
            length,
        );
        <Tagged<ScopeInfo> as Handle<T, Handle_2<ScopeInfo>, ScopeInfo>>::handle(
            scope_info,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    pub unsafe fn new_source_text_module_info<T: Copy>(&self) -> handles::DirectHandle<SourceTextModuleInfo>
    where
        Self: AllocateRawArray + Isolate<T> + UndefinedValue + ModuleInfoMap,
        Tagged<FixedArray>: Handle<T, Handle_2<FixedArray>, FixedArray>,
    {
        handles::DirectHandle::from_handle(cast::<SourceTextModuleInfo, FixedArray, _, Handle_2<SourceTextModuleInfo>>(
            self.new_fixed_array_with_map::<T>(
                handles::DirectHandle::from_handle(<Self as ModuleInfoMap>::module_info_map(self)),
                SourceTextModuleInfo::LENGTH,
                AllocationType::Old,
            ),
        ))
    }

    pub unsafe fn new_descriptor_array<T: Copy>(
        &self,
        number_of_descriptors: i32,
        slack: i32,
        allocation: AllocationType,
    ) -> Handle_2<DescriptorArray>
    where
        Self: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<T>,
        Tagged<DescriptorArray>: Handle<T, Handle_2<DescriptorArray>, DescriptorArray>,
    {
        let number_of_all_descriptors = number_of_descriptors.wrapping_add(slack);
        // Zero-length case must be handled outside.
        // DCHECK_LT(0, number_of_all_descriptors);
        let size = DescriptorArray::size_for(number_of_all_descriptors);
        let obj = <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            self,
            size,
            allocation,
            Tagged::from_tagged_read_only(<Self as ReadOnlyRoots>::read_only_roots(self).descriptor_array_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let array = cast::<DescriptorArray, HeapObject, _, Tagged<DescriptorArray>>(obj);
        array.initialize(
            Tagged::from_tagged_read_only(<Self as ReadOnlyRoots>::read_only_roots(self).empty_enum_cache()),
            <Self as ReadOnlyRoots>::read_only_roots(self).undefined_value().base.base,
            number_of_descriptors,
            slack,
        );
        <Tagged<DescriptorArray> as Handle<T, Handle_2<DescriptorArray>, DescriptorArray>>::handle(
            array,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    pub unsafe fn new_class_positions<T: Copy>(&self, mut start: i32, mut end: i32) -> Handle_2<ClassPositions>
    where
        handles::DirectHandle<ClassPositions>: IndirectHandle<T, Handle_2<ClassPositions>>,
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<ClassPositions>: DirectHandle<T, ClassPositions>,
    {
        <handles::DirectHandle<ClassPositions> as IndirectHandle<T, Handle_2<ClassPositions>>>::indirect_handle(
            self.make::<ClassPositions, { AllocationType::Old as u8 }, Ptr<i32>, _, _, i32, T>(start.p(), end.p()),
            <Self as Isolate<T>>::isolate(self),
        )
    }

    pub unsafe fn allocate_raw_fixed_array(&self, length: u32, allocation: AllocationType) -> TaggedHeapObject
    where
        Self: AllocateRawArray,
    {
        if length > FixedArray::MAX_LENGTH {
            fatal_no_security_impact(c"Fatal JavaScript invalid size error %u".p(), rt::va!(length));
        }
        <Self as AllocateRawArray>::allocate_raw_array(
            self,
            <TaggedArrayBase<FixedArray, Object>>::size_for(length as i32),
            allocation,
            AllocationHint::new(),
            AllocationAlignment::TaggedAligned,
        )
    }

    pub unsafe fn allocate_raw_weak_array_list(&self, capacity: u32, allocation: AllocationType) -> TaggedHeapObject
    where
        Self: AllocateRawArray,
    {
        if capacity > WeakArrayList::MAX_CAPACITY {
            fatal_no_security_impact(c"Fatal JavaScript invalid size error %d".p(), rt::va!(capacity));
        }
        <Self as AllocateRawArray>::allocate_raw_array(
            self,
            WeakArrayList::size_for_capacity(capacity),
            allocation,
            AllocationHint::new(),
            AllocationAlignment::TaggedAligned,
        )
    }

    pub unsafe fn new_with_immortal_map(&self, map: Tagged<Map>, allocation: AllocationType) -> TaggedHeapObject
    where
        Self: AllocateRawWithImmortalMap,
    {
        <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            self,
            map.instance_size(),
            allocation,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        )
    }

    pub unsafe fn allocate_with_witness(
        &self,
        ret: Ptr<AllocationWitness>,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) where
        Self: AllocateRaw + ReadOnlyRoots,
    {
        *ret.m() = AllocationWitness::new(
            <Self as AllocateRaw>::allocate_raw(self, size, allocation, alignment, hint),
            <Self as ReadOnlyRoots>::read_only_roots(self),
            allocation,
        );
    }

    pub unsafe fn new_swiss_name_dictionary_with_capacity<T: Copy>(
        &self,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle_2<SwissNameDictionary>
    where
        Self: EmptySwissPropertyDictionary + NewByteArray + ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        roots::ReadOnlyRoots: hash_table::New<T>,
        Tagged<SwissNameDictionary>: Handle<T, Handle_2<SwissNameDictionary>, SwissNameDictionary>,
    {
        if capacity > SwissNameDictionary::max_capacity() {
            fatal_no_security_impact(c"Fatal JavaScript invalid size error %u".p(), rt::va!(capacity));
        }
        // DCHECK(SwissNameDictionary::IsValidCapacity(capacity));
        if capacity == 0 {
            // DCHECK_NE(read_only_roots().address_at(RootIndex::EmptySwissPropertyDictionary), NULL_ADDRESS);
            return <Self as EmptySwissPropertyDictionary>::empty_swiss_property_dictionary(self);
        }
        let meta_table_length = SwissNameDictionary::meta_table_size_for(capacity);
        let meta_table = <handles::DirectHandle<ByteArray>>::from_handle(<Self as NewByteArray>::new_byte_array(
            &self.impl_().cast::<Self>(),
            meta_table_length,
            allocation,
            AllocationAlignment::TaggedAligned,
        ));
        let map =
            Tagged::from_tagged_read_only(<Self as ReadOnlyRoots>::read_only_roots(self).swiss_name_dictionary_map());
        let size = SwissNameDictionary::size_for(capacity) as i32;
        let table = cast::<SwissNameDictionary, HeapObject, _, Tagged<SwissNameDictionary>>(
            <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
                self,
                size,
                allocation,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        table.initialize(<Self as Isolate<T>>::isolate(self), meta_table.deref(), capacity);
        <Tagged<SwissNameDictionary> as Handle<T, Handle_2<SwissNameDictionary>, SwissNameDictionary>>::handle(
            table,
            <Self as Isolate<T>>::isolate(self),
        )
    }

    pub unsafe fn new_swiss_name_dictionary<T: Copy>(
        &self,
        at_least_space_for: u32,
        allocation: AllocationType,
    ) -> Handle_2<SwissNameDictionary>
    where
        Self: EmptySwissPropertyDictionary + NewByteArray + ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        roots::ReadOnlyRoots: hash_table::New<T>,
        Tagged<SwissNameDictionary>: Handle<T, Handle_2<SwissNameDictionary>, SwissNameDictionary>,
    {
        self.new_swiss_name_dictionary_with_capacity::<T>(
            SwissNameDictionary::capacity_for(at_least_space_for),
            allocation,
        )
    }

    pub unsafe fn new_function_template_rare_data<T: Copy>(&self) -> handles::DirectHandle<FunctionTemplateRareData>
    where
        Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
        Ptr<FunctionTemplateRareData>: DirectHandle<T, FunctionTemplateRareData>,
    {
        self.make_2::<FunctionTemplateRareData, { AllocationType::Old as u8 }, T>()
    }

    pub unsafe fn get_in_place_internalized_string_map(&self, from_string_map: Tagged<Map>) -> MaybeDirectHandle<Map>
    where
        Self: InternalizedTwoByteStringMap
            + InternalizedOneByteStringMap
            + ExternalInternalizedTwoByteStringMap
            + ExternalInternalizedOneByteStringMap,
    {
        let instance_type = from_string_map.instance_type();
        let mut map = MaybeDirectHandle::<Map>::new();
        match instance_type {
            instance_types::SEQ_TWO_BYTE_STRING_TYPE | instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle::<Map>::from_handle::<Map, _>(
                    <Self as InternalizedTwoByteStringMap>::internalized_two_byte_string_map(self),
                );
            }
            instance_types::SEQ_ONE_BYTE_STRING_TYPE | instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle::<Map>::from_handle::<Map, _>(
                    <Self as InternalizedOneByteStringMap>::internalized_one_byte_string_map(self),
                );
            }
            instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE | instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle::<Map>::from_handle::<Map, _>(
                    <Self as ExternalInternalizedTwoByteStringMap>::external_internalized_two_byte_string_map(self),
                );
            }
            instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE | instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle::<Map>::from_handle::<Map, _>(
                    <Self as ExternalInternalizedOneByteStringMap>::external_internalized_one_byte_string_map(self),
                );
            }
            _ => {}
        }
        // DCHECK_EQ(!map.is_null(), String::is_in_place_internalizable(instance_type));
        map
    }
}

impl FactoryBase<Factory> {
    #[inline]
    pub unsafe fn new_cons_string_string(
        &self,
        left: Handle_2<String>,
        right: Handle_2<InternalizedString>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        self.new_cons_string_left_handle(left, Handle_2::from_handle(right), allocation)
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<isolate::Isolate> { self.impl_().isolate() }

    #[inline]
    pub unsafe fn read_only_roots(&self) -> roots::ReadOnlyRoots { self.impl_().read_only_roots() }

    #[inline]
    pub unsafe fn a_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().a_string())
    }

    #[inline]
    pub unsafe fn aggregate_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().aggregate_error_string())
    }

    #[inline]
    pub unsafe fn arguments_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().arguments_string())
    }

    #[inline]
    pub unsafe fn array_buffer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().array_buffer_string())
    }

    #[inline]
    pub unsafe fn array_iterator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().array_iterator_string())
    }

    #[inline]
    pub unsafe fn array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().array_string())
    }

    #[inline]
    pub unsafe fn b_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().b_string())
    }

    #[inline]
    pub unsafe fn bigint64_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bigint64_array_string())
    }

    #[inline]
    pub unsafe fn bigint_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bigint_string())
    }

    #[inline]
    pub unsafe fn big_uint64_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().big_uint64_array_string())
    }

    #[inline]
    pub unsafe fn boolean_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().boolean_string())
    }

    #[inline]
    pub unsafe fn c_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().c_string())
    }

    #[inline]
    pub unsafe fn compile_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().compile_error_string())
    }

    #[inline]
    pub unsafe fn d_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().d_string())
    }

    #[inline]
    pub unsafe fn date_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().date_string())
    }

    #[inline]
    pub unsafe fn deferred_module_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().deferred_module_string())
    }

    #[inline]
    pub unsafe fn e_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().e_string())
    }

    #[inline]
    pub unsafe fn error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_string())
    }

    #[inline]
    pub unsafe fn eval_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().eval_error_string())
    }

    #[inline]
    pub unsafe fn f_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().f_string())
    }

    #[inline]
    pub unsafe fn finalization_registry_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().finalization_registry_string())
    }

    #[inline]
    pub unsafe fn float16_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().float16_array_string())
    }

    #[inline]
    pub unsafe fn float32_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().float32_array_string())
    }

    #[inline]
    pub unsafe fn float64_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().float64_array_string())
    }

    #[inline]
    pub unsafe fn function_prototype_apply_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_prototype_apply_string())
    }

    #[inline]
    pub unsafe fn function_prototype_call_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_prototype_call_string())
    }

    #[inline]
    pub unsafe fn function_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_string())
    }

    #[inline]
    pub unsafe fn g_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().g_string())
    }

    #[inline]
    pub unsafe fn generator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().generator_string())
    }

    #[inline]
    pub unsafe fn h_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().h_string())
    }

    #[inline]
    pub unsafe fn i_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().i_string())
    }

    #[inline]
    pub unsafe fn infinity_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().infinity_string())
    }

    #[inline]
    pub unsafe fn int16_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().int16_array_string())
    }

    #[inline]
    pub unsafe fn int32_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().int32_array_string())
    }

    #[inline]
    pub unsafe fn int8_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().int8_array_string())
    }

    #[inline]
    pub unsafe fn invalid_date_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().invalid_date_string())
    }

    #[inline]
    pub unsafe fn iterator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iterator_string())
    }

    #[inline]
    pub unsafe fn j_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().j_string())
    }

    #[inline]
    pub unsafe fn k_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().k_string())
    }

    #[inline]
    pub unsafe fn l_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().l_string())
    }

    #[inline]
    pub unsafe fn link_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().link_error_string())
    }

    #[inline]
    pub unsafe fn m_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().m_string())
    }

    #[inline]
    pub unsafe fn map_iterator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().map_iterator_string())
    }

    #[inline]
    pub unsafe fn map_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().map_string())
    }

    #[inline]
    pub unsafe fn module_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().module_string())
    }

    #[inline]
    pub unsafe fn nfc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nfc_string())
    }

    #[inline]
    pub unsafe fn nfd_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nfd_string())
    }

    #[inline]
    pub unsafe fn nfkc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nfkc_string())
    }

    #[inline]
    pub unsafe fn nfkd_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nfkd_string())
    }

    #[inline]
    pub unsafe fn n_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().n_string())
    }

    #[inline]
    pub unsafe fn nan_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nan_string())
    }

    #[inline]
    pub unsafe fn number_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().number_string())
    }

    #[inline]
    pub unsafe fn o_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().o_string())
    }

    #[inline]
    pub unsafe fn object_prototype_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().object_prototype_string())
    }

    #[inline]
    pub unsafe fn object_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().object_string())
    }

    #[inline]
    pub unsafe fn p_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().p_string())
    }

    #[inline]
    pub unsafe fn promise_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_string())
    }

    #[inline]
    pub unsafe fn proxy_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().proxy_string())
    }

    #[inline]
    pub unsafe fn q_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().q_string())
    }

    #[inline]
    pub unsafe fn r_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().r_string())
    }

    #[inline]
    pub unsafe fn range_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().range_error_string())
    }

    #[inline]
    pub unsafe fn reference_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().reference_error_string())
    }

    #[inline]
    pub unsafe fn reflect_get_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().reflect_get_string())
    }

    #[inline]
    pub unsafe fn reflect_has_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().reflect_has_string())
    }

    #[inline]
    pub unsafe fn regexp_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_string())
    }

    #[inline]
    pub unsafe fn resizable_array_buffer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().resizable_array_buffer_string())
    }

    #[inline]
    pub unsafe fn runtime_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().runtime_error_string())
    }

    #[inline]
    pub unsafe fn s_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().s_string())
    }

    #[inline]
    pub unsafe fn script_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().script_string())
    }

    #[inline]
    pub unsafe fn segment_iterator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().segment_iterator_string())
    }

    #[inline]
    pub unsafe fn segments_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().segments_string())
    }

    #[inline]
    pub unsafe fn set_iterator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().set_iterator_string())
    }

    #[inline]
    pub unsafe fn set_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().set_string())
    }

    #[inline]
    pub unsafe fn shadow_realm_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shadow_realm_string())
    }

    #[inline]
    pub unsafe fn shared_array_buffer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_array_buffer_string())
    }

    #[inline]
    pub unsafe fn string_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().string_string())
    }

    #[inline]
    pub unsafe fn suppressed_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().suppressed_error_string())
    }

    #[inline]
    pub unsafe fn suspend_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().suspend_error_string())
    }

    #[inline]
    pub unsafe fn symbol_iterator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_iterator_string())
    }

    #[inline]
    pub unsafe fn symbol_match_all_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_match_all_string())
    }

    #[inline]
    pub unsafe fn symbol_replace_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_replace_string())
    }

    #[inline]
    pub unsafe fn symbol_species_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_species_string())
    }

    #[inline]
    pub unsafe fn symbol_split_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_split_string())
    }

    #[inline]
    pub unsafe fn symbol_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_string())
    }

    #[inline]
    pub unsafe fn syntax_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().syntax_error_string())
    }

    #[inline]
    pub unsafe fn t_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().t_string())
    }

    #[inline]
    pub unsafe fn type_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().type_error_string())
    }

    #[inline]
    pub unsafe fn typed_array_length_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().typed_array_length_string())
    }

    #[inline]
    pub unsafe fn uri_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uri_error_string())
    }

    #[inline]
    pub unsafe fn utc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().utc_string())
    }

    #[inline]
    pub unsafe fn u_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().u_string())
    }

    #[inline]
    pub unsafe fn uint16_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uint16_array_string())
    }

    #[inline]
    pub unsafe fn uint32_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uint32_array_string())
    }

    #[inline]
    pub unsafe fn uint8_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uint8_array_string())
    }

    #[inline]
    pub unsafe fn uint8_clamped_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uint8_clamped_array_string())
    }

    #[inline]
    pub unsafe fn v_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().v_string())
    }

    #[inline]
    pub unsafe fn w_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().w_string())
    }

    #[inline]
    pub unsafe fn weak_map_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weak_map_string())
    }

    #[inline]
    pub unsafe fn weak_ref_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weak_ref_string())
    }

    #[inline]
    pub unsafe fn weak_set_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weak_set_string())
    }

    #[inline]
    pub unsafe fn web_assembly_exception_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().web_assembly_exception_string())
    }

    #[inline]
    pub unsafe fn web_assembly_module_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().web_assembly_module_string())
    }

    #[inline]
    pub unsafe fn x_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().x_string())
    }

    #[inline]
    pub unsafe fn y_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().y_string())
    }

    #[inline]
    pub unsafe fn z_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().z_string())
    }

    #[inline]
    pub unsafe fn a_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().a_string_2())
    }

    #[inline]
    pub unsafe fn access_check_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().access_check_info_map())
    }

    #[inline]
    pub unsafe fn accessor_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().accessor_info_map())
    }

    #[inline]
    pub unsafe fn accessor_pair_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().accessor_pair_map())
    }

    #[inline]
    pub unsafe fn accounting_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().accounting_string())
    }

    #[inline]
    pub unsafe fn add_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().add_string())
    }

    #[inline]
    pub unsafe fn adopt_text_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().adopt_text_string())
    }

    #[inline]
    pub unsafe fn aliased_arguments_entry_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().aliased_arguments_entry_map())
    }

    #[inline]
    pub unsafe fn allocation_site_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().allocation_site_map())
    }

    #[inline]
    pub unsafe fn alphabet_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().alphabet_string())
    }

    #[inline]
    pub unsafe fn always_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().always_string())
    }

    #[inline]
    pub unsafe fn ampersand_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ampersand_string())
    }

    #[inline]
    pub unsafe fn anonymous_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().anonymous_string())
    }

    #[inline]
    pub unsafe fn apply_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().apply_string())
    }

    #[inline]
    pub unsafe fn approximately_sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().approximately_sign_string())
    }

    #[inline]
    pub unsafe fn arguments_marker(&self) -> Handle_2<ArgumentsMarker> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().arguments_marker())
    }

    #[inline]
    pub unsafe fn arguments_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().arguments_string_2())
    }

    #[inline]
    pub unsafe fn arguments_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().arguments_to_string())
    }

    #[inline]
    pub unsafe fn array_boilerplate_description_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().array_boilerplate_description_map())
    }

    #[inline]
    pub unsafe fn array_buffer_wasm_memory_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().array_buffer_wasm_memory_symbol())
    }

    #[inline]
    pub unsafe fn array_list_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().array_list_map())
    }

    #[inline]
    pub unsafe fn array_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().array_to_string())
    }

    #[inline]
    pub unsafe fn as_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().as_string())
    }

    #[inline]
    pub unsafe fn ascii_ack_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_ack_string())
    }

    #[inline]
    pub unsafe fn ascii_bel_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_bel_string())
    }

    #[inline]
    pub unsafe fn ascii_bs_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_bs_string())
    }

    #[inline]
    pub unsafe fn ascii_can_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_can_string())
    }

    #[inline]
    pub unsafe fn ascii_cr_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_cr_string())
    }

    #[inline]
    pub unsafe fn ascii_dc1_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_dc1_string())
    }

    #[inline]
    pub unsafe fn ascii_dc2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_dc2_string())
    }

    #[inline]
    pub unsafe fn ascii_dc3_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_dc3_string())
    }

    #[inline]
    pub unsafe fn ascii_dc4_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_dc4_string())
    }

    #[inline]
    pub unsafe fn ascii_del_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_del_string())
    }

    #[inline]
    pub unsafe fn ascii_dle_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_dle_string())
    }

    #[inline]
    pub unsafe fn ascii_em_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_em_string())
    }

    #[inline]
    pub unsafe fn ascii_enq_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_enq_string())
    }

    #[inline]
    pub unsafe fn ascii_eot_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_eot_string())
    }

    #[inline]
    pub unsafe fn ascii_esc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_esc_string())
    }

    #[inline]
    pub unsafe fn ascii_etb_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_etb_string())
    }

    #[inline]
    pub unsafe fn ascii_etx_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_etx_string())
    }

    #[inline]
    pub unsafe fn ascii_ff_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_ff_string())
    }

    #[inline]
    pub unsafe fn ascii_fs_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_fs_string())
    }

    #[inline]
    pub unsafe fn ascii_gs_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_gs_string())
    }

    #[inline]
    pub unsafe fn ascii_ht_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_ht_string())
    }

    #[inline]
    pub unsafe fn ascii_lf_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_lf_string())
    }

    #[inline]
    pub unsafe fn ascii_nak_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_nak_string())
    }

    #[inline]
    pub unsafe fn ascii_nul_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_nul_string())
    }

    #[inline]
    pub unsafe fn ascii_rs_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_rs_string())
    }

    #[inline]
    pub unsafe fn ascii_si_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_si_string())
    }

    #[inline]
    pub unsafe fn ascii_so_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_so_string())
    }

    #[inline]
    pub unsafe fn ascii_soh_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_soh_string())
    }

    #[inline]
    pub unsafe fn ascii_stx_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_stx_string())
    }

    #[inline]
    pub unsafe fn ascii_sub_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_sub_string())
    }

    #[inline]
    pub unsafe fn ascii_syn_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_syn_string())
    }

    #[inline]
    pub unsafe fn ascii_us_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_us_string())
    }

    #[inline]
    pub unsafe fn ascii_vt_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_vt_string())
    }

    #[inline]
    pub unsafe fn assert_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().assert_string())
    }

    #[inline]
    pub unsafe fn asterisk_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().asterisk_string())
    }

    #[inline]
    pub unsafe fn async_dispose_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().async_dispose_symbol())
    }

    #[inline]
    pub unsafe fn async_generator_request_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().async_generator_request_map())
    }

    #[inline]
    pub unsafe fn async_iterator_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().async_iterator_symbol())
    }

    #[inline]
    pub unsafe fn async_resume_task_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().async_resume_task_map())
    }

    #[inline]
    pub unsafe fn async_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().async_string())
    }

    #[inline]
    pub unsafe fn at_sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().at_sign_string())
    }

    #[inline]
    pub unsafe fn atom_regexp_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().atom_regexp_data_map())
    }

    #[inline]
    pub unsafe fn auto_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().auto_string())
    }

    #[inline]
    pub unsafe fn b_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().b_string_2())
    }

    #[inline]
    pub unsafe fn backslash_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().backslash_string())
    }

    #[inline]
    pub unsafe fn backtick_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().backtick_string())
    }

    #[inline]
    pub unsafe fn base_name_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().base_name_string())
    }

    #[inline]
    pub unsafe fn basic_block_counters_marker(&self) -> Handle_2<BasicBlockCountersMarker> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().basic_block_counters_marker())
    }

    #[inline]
    pub unsafe fn bigint_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bigint_map())
    }

    #[inline]
    pub unsafe fn bigint_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bigint_string_2())
    }

    #[inline]
    pub unsafe fn bind_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bind_string())
    }

    #[inline]
    pub unsafe fn blank_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().blank_string())
    }

    #[inline]
    pub unsafe fn boolean_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().boolean_map())
    }

    #[inline]
    pub unsafe fn boolean_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().boolean_string_2())
    }

    #[inline]
    pub unsafe fn boolean_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().boolean_to_string())
    }

    #[inline]
    pub unsafe fn bound__string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bound__string())
    }

    #[inline]
    pub unsafe fn break_type_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().break_type_string())
    }

    #[inline]
    pub unsafe fn break_point_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().break_point_info_map())
    }

    #[inline]
    pub unsafe fn break_point_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().break_point_map())
    }

    #[inline]
    pub unsafe fn buffer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().buffer_string())
    }

    #[inline]
    pub unsafe fn byte_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().byte_array_map())
    }

    #[inline]
    pub unsafe fn byte_length_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().byte_length_string())
    }

    #[inline]
    pub unsafe fn byte_offset_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().byte_offset_string())
    }

    #[inline]
    pub unsafe fn bytecode_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bytecode_array_map())
    }

    #[inline]
    pub unsafe fn bytecode_wrapper_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bytecode_wrapper_map())
    }

    #[inline]
    pub unsafe fn c_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().c_string_2())
    }

    #[inline]
    pub unsafe fn calendar_id_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().calendar_id_string())
    }

    #[inline]
    pub unsafe fn calendar_name_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().calendar_name_string())
    }

    #[inline]
    pub unsafe fn calendar_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().calendar_string())
    }

    pub unsafe fn calendar_string_plain(p0: *mut Self) -> Handle_2<InternalizedString> { (*p0).calendar_string() }

    #[inline]
    pub unsafe fn calendars_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().calendars_string())
    }

    #[inline]
    pub unsafe fn call_site_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().call_site_info_map())
    }

    #[inline]
    pub unsafe fn call_site_info_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().call_site_info_symbol())
    }

    #[inline]
    pub unsafe fn callable_task_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().callable_task_map())
    }

    #[inline]
    pub unsafe fn callback_task_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().callback_task_map())
    }

    #[inline]
    pub unsafe fn callee_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().callee_string())
    }

    #[inline]
    pub unsafe fn caller_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().caller_string())
    }

    #[inline]
    pub unsafe fn cardinal_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().cardinal_string())
    }

    #[inline]
    pub unsafe fn caret_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().caret_string())
    }

    #[inline]
    pub unsafe fn case_first_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().case_first_string())
    }

    pub unsafe fn case_first_string_plain(p0: *mut Self) -> Handle_2<InternalizedString> { (*p0).case_first_string() }

    #[inline]
    pub unsafe fn cause_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().cause_string())
    }

    #[inline]
    pub unsafe fn ceil_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ceil_string())
    }

    #[inline]
    pub unsafe fn cell_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().cell_map())
    }

    #[inline]
    pub unsafe fn character_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().character_string())
    }

    #[inline]
    pub unsafe fn class_boilerplate_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().class_boilerplate_map())
    }

    #[inline]
    pub unsafe fn class_fields_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().class_fields_symbol())
    }

    #[inline]
    pub unsafe fn class_positions_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().class_positions_map())
    }

    #[inline]
    pub unsafe fn class_positions_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().class_positions_symbol())
    }

    #[inline]
    pub unsafe fn close_brace_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().close_brace_string())
    }

    #[inline]
    pub unsafe fn close_bracket_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().close_bracket_string())
    }

    #[inline]
    pub unsafe fn close_parenthesis_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().close_parenthesis_string())
    }

    #[inline]
    pub unsafe fn closure_feedback_cell_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().closure_feedback_cell_array_map())
    }

    #[inline]
    pub unsafe fn code_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().code_map())
    }

    #[inline]
    pub unsafe fn code_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().code_string())
    }

    #[inline]
    pub unsafe fn code_wrapper_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().code_wrapper_map())
    }

    #[inline]
    pub unsafe fn collation_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().collation_string())
    }

    pub unsafe fn collation_string_plain(p0: *mut Self) -> Handle_2<InternalizedString> { (*p0).collation_string() }

    #[inline]
    pub unsafe fn collations_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().collations_string())
    }

    #[inline]
    pub unsafe fn colon_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().colon_string())
    }

    #[inline]
    pub unsafe fn column_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().column_string())
    }

    #[inline]
    pub unsafe fn comma_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().comma_string())
    }

    #[inline]
    pub unsafe fn compact_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().compact_display_string())
    }

    #[inline]
    pub unsafe fn compact_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().compact_string())
    }

    #[inline]
    pub unsafe fn compare_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().compare_string())
    }

    #[inline]
    pub unsafe fn computed_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().computed_string())
    }

    #[inline]
    pub unsafe fn configurable_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().configurable_string())
    }

    #[inline]
    pub unsafe fn conjunction_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().conjunction_string())
    }

    #[inline]
    pub unsafe fn cons_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().cons_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn cons_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().cons_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn console_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().console_string())
    }

    #[inline]
    pub unsafe fn constrain_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().constrain_string())
    }

    #[inline]
    pub unsafe fn construct_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().construct_string())
    }

    #[inline]
    pub unsafe fn constructor_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().constructor_string())
    }

    #[inline]
    pub unsafe fn context_cell_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().context_cell_map())
    }

    #[inline]
    pub unsafe fn coverage_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().coverage_info_map())
    }

    #[inline]
    pub unsafe fn cpp_gc_managed_base_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().cpp_gc_managed_base_map())
    }

    #[inline]
    pub unsafe fn cpp_heap_external_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().cpp_heap_external_map())
    }

    #[inline]
    pub unsafe fn currency_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().currency_display_string())
    }

    #[inline]
    pub unsafe fn currency_sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().currency_sign_string())
    }

    #[inline]
    pub unsafe fn currency_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().currency_string())
    }

    #[inline]
    pub unsafe fn current_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().current_string())
    }

    #[inline]
    pub unsafe fn d_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().d_string_2())
    }

    #[inline]
    pub unsafe fn date_add_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().date_add_string())
    }

    #[inline]
    pub unsafe fn date_from_fields_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().date_from_fields_string())
    }

    #[inline]
    pub unsafe fn date_style_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().date_style_string())
    }

    #[inline]
    pub unsafe fn date_time_field_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().date_time_field_string())
    }

    #[inline]
    pub unsafe fn date_until_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().date_until_string())
    }

    #[inline]
    pub unsafe fn date_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().date_to_string())
    }

    #[inline]
    pub unsafe fn day_of_week_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().day_of_week_string())
    }

    #[inline]
    pub unsafe fn day_of_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().day_of_year_string())
    }

    #[inline]
    pub unsafe fn day_period_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().day_period_string())
    }

    #[inline]
    pub unsafe fn day_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().day_string())
    }

    #[inline]
    pub unsafe fn days_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().days_display_string())
    }

    #[inline]
    pub unsafe fn days_in_month_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().days_in_month_string())
    }

    #[inline]
    pub unsafe fn days_in_week_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().days_in_week_string())
    }

    #[inline]
    pub unsafe fn days_in_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().days_in_year_string())
    }

    #[inline]
    pub unsafe fn days_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().days_string())
    }

    #[inline]
    pub unsafe fn debug_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().debug_info_map())
    }

    #[inline]
    pub unsafe fn debug_script_scope_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().debug_script_scope_info_map())
    }

    #[inline]
    pub unsafe fn decimal_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().decimal_string())
    }

    #[inline]
    pub unsafe fn default_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().default_string())
    }

    #[inline]
    pub unsafe fn defer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().defer_string())
    }

    #[inline]
    pub unsafe fn define_property_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().define_property_string())
    }

    #[inline]
    pub unsafe fn delete_property_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().delete_property_string())
    }

    #[inline]
    pub unsafe fn descriptor_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().descriptor_array_map())
    }

    #[inline]
    pub unsafe fn detached_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().detached_string())
    }

    #[inline]
    pub unsafe fn detached_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().detached_symbol())
    }

    #[inline]
    pub unsafe fn dialect_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dialect_string())
    }

    #[inline]
    pub unsafe fn dictionary_template_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dictionary_template_info_map())
    }

    #[inline]
    pub unsafe fn digital_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().digital_string())
    }

    #[inline]
    pub unsafe fn direction_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().direction_string())
    }

    #[inline]
    pub unsafe fn disambiguation_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().disambiguation_string())
    }

    #[inline]
    pub unsafe fn disjunction_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().disjunction_string())
    }

    #[inline]
    pub unsafe fn dispose_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dispose_symbol())
    }

    #[inline]
    pub unsafe fn disposed_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().disposed_string())
    }

    #[inline]
    pub unsafe fn dollar_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dollar_string())
    }

    #[inline]
    pub unsafe fn done_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().done_string())
    }

    #[inline]
    pub unsafe fn dot_all_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_all_string())
    }

    #[inline]
    pub unsafe fn dot_brand_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_brand_string())
    }

    #[inline]
    pub unsafe fn dot_catch_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_catch_string())
    }

    #[inline]
    pub unsafe fn dot_default_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_default_string())
    }

    #[inline]
    pub unsafe fn dot_for_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_for_string())
    }

    #[inline]
    pub unsafe fn dot_generator_object_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_generator_object_string())
    }

    #[inline]
    pub unsafe fn dot_home_object_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_home_object_string())
    }

    #[inline]
    pub unsafe fn dot_new_target_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_new_target_string())
    }

    #[inline]
    pub unsafe fn dot_repl_result_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_repl_result_string())
    }

    #[inline]
    pub unsafe fn dot_result_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_result_string())
    }

    #[inline]
    pub unsafe fn dot_static_home_object_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_static_home_object_string())
    }

    #[inline]
    pub unsafe fn dot_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_string())
    }

    #[inline]
    pub unsafe fn dot_switch_tag_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_switch_tag_string())
    }

    #[inline]
    pub unsafe fn dot_this_function_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_this_function_string())
    }

    #[inline]
    pub unsafe fn double_quotes_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().double_quotes_string())
    }

    #[inline]
    pub unsafe fn double_string_cache_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().double_string_cache_map())
    }

    #[inline]
    pub unsafe fn e_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().e_string_2())
    }

    #[inline]
    pub unsafe fn eight_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().eight_string())
    }

    #[inline]
    pub unsafe fn element_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().element_string())
    }

    #[inline]
    pub unsafe fn elements_transition_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().elements_transition_symbol())
    }

    #[inline]
    pub unsafe fn embedder_data_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().embedder_data_array_map())
    }

    #[inline]
    pub unsafe fn empty_array_boilerplate_description(&self) -> Handle_2<ArrayBoilerplateDescription> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_array_boilerplate_description())
    }

    #[inline]
    pub unsafe fn empty_array_list(&self) -> Handle_2<ArrayList> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_array_list())
    }

    #[inline]
    pub unsafe fn empty_byte_array(&self) -> Handle_2<ByteArray> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_byte_array())
    }

    #[inline]
    pub unsafe fn empty_closure_feedback_cell_array(&self) -> Handle_2<ClosureFeedbackCellArray> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_closure_feedback_cell_array())
    }

    #[inline]
    pub unsafe fn empty_descriptor_array(&self) -> Handle_2<DescriptorArray> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_descriptor_array())
    }

    #[inline]
    pub unsafe fn empty_enum_cache(&self) -> Handle_2<EnumCache> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_enum_cache())
    }

    #[inline]
    pub unsafe fn empty_feedback_metadata(&self) -> Handle_2<FeedbackMetadata> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_feedback_metadata())
    }

    #[inline]
    pub unsafe fn empty_fixed_array(&self) -> Handle_2<FixedArray> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_fixed_array())
    }

    #[inline]
    pub unsafe fn empty_function_scope_info(&self) -> Handle_2<ScopeInfo> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_function_scope_info())
    }

    #[inline]
    pub unsafe fn empty_object_boilerplate_description(&self) -> Handle_2<ObjectBoilerplateDescription> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_object_boilerplate_description())
    }

    #[inline]
    pub unsafe fn empty_ordered_hash_map(&self) -> Handle_2<OrderedHashMap> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_ordered_hash_map())
    }

    #[inline]
    pub unsafe fn empty_ordered_hash_set(&self) -> Handle_2<OrderedHashSet> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_ordered_hash_set())
    }

    #[inline]
    pub unsafe fn empty_ordered_property_dictionary(&self) -> Handle_2<OrderedNameDictionary> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_ordered_property_dictionary())
    }

    #[inline]
    pub unsafe fn empty_property_array(&self) -> Handle_2<PropertyArray> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_property_array())
    }

    #[inline]
    pub unsafe fn empty_property_dictionary(&self) -> Handle_2<NameDictionary> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_property_dictionary())
    }

    #[inline]
    pub unsafe fn empty_scope_info(&self) -> Handle_2<ScopeInfo> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_scope_info())
    }

    #[inline]
    pub unsafe fn empty_slow_element_dictionary(&self) -> Handle_2<NumberDictionary> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_slow_element_dictionary())
    }

    #[inline]
    pub unsafe fn empty_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_string())
    }

    #[inline]
    pub unsafe fn empty_swiss_property_dictionary(&self) -> Handle_2<SwissNameDictionary> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_swiss_property_dictionary())
    }

    #[inline]
    pub unsafe fn empty_symbol_table(&self) -> Handle_2<RegisteredSymbolTable> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_symbol_table())
    }

    #[inline]
    pub unsafe fn empty_weak_array_list(&self) -> Handle_2<WeakArrayList> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_weak_array_list())
    }

    #[inline]
    pub unsafe fn empty_weak_fixed_array(&self) -> Handle_2<WeakFixedArray> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_weak_fixed_array())
    }

    #[inline]
    pub unsafe fn end_range_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().end_range_string())
    }

    #[inline]
    pub unsafe fn engineering_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().engineering_string())
    }

    #[inline]
    pub unsafe fn enum_cache_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().enum_cache_map())
    }

    #[inline]
    pub unsafe fn enumerable_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().enumerable_string())
    }

    #[inline]
    pub unsafe fn ephemeron_hash_table_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ephemeron_hash_table_map())
    }

    #[inline]
    pub unsafe fn epoch_milliseconds_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().epoch_milliseconds_string())
    }

    #[inline]
    pub unsafe fn epoch_nanoseconds_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().epoch_nanoseconds_string())
    }

    #[inline]
    pub unsafe fn equals_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().equals_string())
    }

    #[inline]
    pub unsafe fn era_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().era_year_string())
    }

    #[inline]
    pub unsafe fn era_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().era_string())
    }

    #[inline]
    pub unsafe fn error_end_pos_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_end_pos_symbol())
    }

    #[inline]
    pub unsafe fn error_message_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_message_symbol())
    }

    #[inline]
    pub unsafe fn error_script_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_script_symbol())
    }

    #[inline]
    pub unsafe fn error_stack_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_stack_data_map())
    }

    #[inline]
    pub unsafe fn error_stack_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_stack_symbol())
    }

    #[inline]
    pub unsafe fn error_start_pos_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_start_pos_symbol())
    }

    #[inline]
    pub unsafe fn error_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_string_2())
    }

    #[inline]
    pub unsafe fn error_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_to_string())
    }

    #[inline]
    pub unsafe fn errors_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().errors_string())
    }

    #[inline]
    pub unsafe fn eval_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().eval_string())
    }

    #[inline]
    pub unsafe fn except_zero_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().except_zero_string())
    }

    #[inline]
    pub unsafe fn exception(&self) -> Handle_2<ExceptionHole> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().exception())
    }

    #[inline]
    pub unsafe fn exception_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().exception_string())
    }

    #[inline]
    pub unsafe fn exclamation_mark_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().exclamation_mark_string())
    }

    #[inline]
    pub unsafe fn exec_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().exec_string())
    }

    #[inline]
    pub unsafe fn expand_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().expand_string())
    }

    #[inline]
    pub unsafe fn exponent_integer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().exponent_integer_string())
    }

    #[inline]
    pub unsafe fn exponent_minus_sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().exponent_minus_sign_string())
    }

    #[inline]
    pub unsafe fn exponent_separator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().exponent_separator_string())
    }

    #[inline]
    pub unsafe fn external_internalized_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().external_internalized_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn external_internalized_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().external_internalized_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn external_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().external_map())
    }

    #[inline]
    pub unsafe fn external_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().external_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn external_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().external_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn f_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().f_string_2())
    }

    #[inline]
    pub unsafe fn fallback_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fallback_string())
    }

    #[inline]
    pub unsafe fn false_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().false_string())
    }

    #[inline]
    pub unsafe fn false_value(&self) -> Handle_2<False> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().false_value())
    }

    #[inline]
    pub unsafe fn feedback_metadata_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().feedback_metadata_map())
    }

    #[inline]
    pub unsafe fn feedback_vector_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().feedback_vector_map())
    }

    #[inline]
    pub unsafe fn fields_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fields_string())
    }

    #[inline]
    pub unsafe fn first_day_of_week_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().first_day_of_week_string())
    }

    pub unsafe fn first_day_of_week_string_plain(p0: *mut Self) -> Handle_2<InternalizedString> {
        (*p0).first_day_of_week_string()
    }

    #[inline]
    pub unsafe fn first_day_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().first_day_string())
    }

    #[inline]
    pub unsafe fn first_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().first_string())
    }

    #[inline]
    pub unsafe fn five_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().five_string())
    }

    #[inline]
    pub unsafe fn fixed_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fixed_array_map())
    }

    #[inline]
    pub unsafe fn fixed_cow_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fixed_cow_array_map())
    }

    #[inline]
    pub unsafe fn fixed_double_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fixed_double_array_map())
    }

    #[inline]
    pub unsafe fn flags_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().flags_string())
    }

    #[inline]
    pub unsafe fn floor_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().floor_string())
    }

    #[inline]
    pub unsafe fn for_in_enumerator_holder_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().for_in_enumerator_holder_map())
    }

    #[inline]
    pub unsafe fn foreign_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().foreign_map())
    }

    #[inline]
    pub unsafe fn format_matcher_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().format_matcher_string())
    }

    #[inline]
    pub unsafe fn format_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().format_string())
    }

    #[inline]
    pub unsafe fn four_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().four_string())
    }

    #[inline]
    pub unsafe fn fraction_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fraction_string())
    }

    #[inline]
    pub unsafe fn fractional_digits_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fractional_digits_string())
    }

    #[inline]
    pub unsafe fn fractional_second_digits_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fractional_second_digits_string())
    }

    #[inline]
    pub unsafe fn fractional_second_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fractional_second_string())
    }

    #[inline]
    pub unsafe fn free_space_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().free_space_map())
    }

    #[inline]
    pub unsafe fn from_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().from_string())
    }

    #[inline]
    pub unsafe fn frozen_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().frozen_symbol())
    }

    #[inline]
    pub unsafe fn full_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().full_string())
    }

    #[inline]
    pub unsafe fn function_native_code_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_native_code_string())
    }

    #[inline]
    pub unsafe fn function_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_string_2())
    }

    #[inline]
    pub unsafe fn function_template_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_template_info_map())
    }

    #[inline]
    pub unsafe fn function_template_rare_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_template_rare_data_map())
    }

    #[inline]
    pub unsafe fn function_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_to_string())
    }

    #[inline]
    pub unsafe fn g_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().g_string_2())
    }

    #[inline]
    pub unsafe fn get_offset_nanoseconds_for_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().get_offset_nanoseconds_for_string())
    }

    #[inline]
    pub unsafe fn get_own_property_descriptor_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().get_own_property_descriptor_string())
    }

    #[inline]
    pub unsafe fn get_possible_instants_for_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().get_possible_instants_for_string())
    }

    #[inline]
    pub unsafe fn get_prototype_of_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().get_prototype_of_string())
    }

    #[inline]
    pub unsafe fn get_time_zone_transition_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().get_time_zone_transition_string())
    }

    #[inline]
    pub unsafe fn get_space_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().get_space_string())
    }

    #[inline]
    pub unsafe fn get_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().get_string())
    }

    #[inline]
    pub unsafe fn global_this_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().global_this_string())
    }

    #[inline]
    pub unsafe fn global_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().global_dictionary_map())
    }

    #[inline]
    pub unsafe fn global_property_cell_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().global_property_cell_map())
    }

    #[inline]
    pub unsafe fn global_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().global_string())
    }

    #[inline]
    pub unsafe fn global_this_binding_scope_info(&self) -> Handle_2<ScopeInfo> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().global_this_binding_scope_info())
    }

    #[inline]
    pub unsafe fn granularity_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().granularity_string())
    }

    #[inline]
    pub unsafe fn grapheme_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().grapheme_string())
    }

    #[inline]
    pub unsafe fn greater_than_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().greater_than_string())
    }

    #[inline]
    pub unsafe fn group_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().group_string())
    }

    #[inline]
    pub unsafe fn groups_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().groups_string())
    }

    #[inline]
    pub unsafe fn growable_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().growable_string())
    }

    #[inline]
    pub unsafe fn h11_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().h11_string())
    }

    #[inline]
    pub unsafe fn h12_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().h12_string())
    }

    #[inline]
    pub unsafe fn h23_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().h23_string())
    }

    #[inline]
    pub unsafe fn h24_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().h24_string())
    }

    #[inline]
    pub unsafe fn h_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().h_string_2())
    }

    #[inline]
    pub unsafe fn half_ceil_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().half_ceil_string())
    }

    #[inline]
    pub unsafe fn half_even_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().half_even_string())
    }

    #[inline]
    pub unsafe fn half_expand_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().half_expand_string())
    }

    #[inline]
    pub unsafe fn half_floor_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().half_floor_string())
    }

    #[inline]
    pub unsafe fn half_trunc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().half_trunc_string())
    }

    #[inline]
    pub unsafe fn has_indices_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().has_indices_string())
    }

    #[inline]
    pub unsafe fn has_instance_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().has_instance_symbol())
    }

    #[inline]
    pub unsafe fn has_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().has_string())
    }

    #[inline]
    pub unsafe fn hash_seed(&self) -> Handle_2<HashSeedWrapper> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hash_seed())
    }

    #[inline]
    pub unsafe fn hash_seed_wrapper_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hash_seed_wrapper_map())
    }

    #[inline]
    pub unsafe fn hash_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hash_string())
    }

    #[inline]
    pub unsafe fn hash_table_hole_value(&self) -> Handle_2<HashTableHole> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hash_table_hole_value())
    }

    #[inline]
    pub unsafe fn hash_table_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hash_table_map())
    }

    #[inline]
    pub unsafe fn heap_number_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().heap_number_map())
    }

    #[inline]
    pub unsafe fn hole_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hole_map())
    }

    #[inline]
    pub unsafe fn hole_nan_value(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hole_nan_value())
    }

    #[inline]
    pub unsafe fn hour12_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hour12_string())
    }

    #[inline]
    pub unsafe fn hour_cycle_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hour_cycle_string())
    }

    pub unsafe fn hour_cycle_string_plain(p0: *mut Self) -> Handle_2<InternalizedString> { (*p0).hour_cycle_string() }

    #[inline]
    pub unsafe fn hour_cycles_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hour_cycles_string())
    }

    #[inline]
    pub unsafe fn hour_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hour_string())
    }

    #[inline]
    pub unsafe fn hours_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hours_display_string())
    }

    #[inline]
    pub unsafe fn hours_in_day_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hours_in_day_string())
    }

    #[inline]
    pub unsafe fn hours_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hours_string())
    }

    #[inline]
    pub unsafe fn i_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().i_string_2())
    }

    #[inline]
    pub unsafe fn id_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().id_string())
    }

    #[inline]
    pub unsafe fn ideo_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ideo_string())
    }

    #[inline]
    pub unsafe fn ignore_case_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ignore_case_string())
    }

    #[inline]
    pub unsafe fn ignore_punctuation_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ignore_punctuation_string())
    }

    #[inline]
    pub unsafe fn illegal_access_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().illegal_access_string())
    }

    #[inline]
    pub unsafe fn illegal_argument_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().illegal_argument_string())
    }

    #[inline]
    pub unsafe fn immutable_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().immutable_string())
    }

    #[inline]
    pub unsafe fn in_leap_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().in_leap_year_string())
    }

    #[inline]
    pub unsafe fn index_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().index_string())
    }

    #[inline]
    pub unsafe fn indices_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().indices_string())
    }

    #[inline]
    pub unsafe fn infinity_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().infinity_string_2())
    }

    #[inline]
    pub unsafe fn infinity_value(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().infinity_value())
    }

    #[inline]
    pub unsafe fn input_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().input_string())
    }

    #[inline]
    pub unsafe fn instance_members_initializer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().instance_members_initializer_string())
    }

    #[inline]
    pub unsafe fn instruction_stream_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().instruction_stream_map())
    }

    #[inline]
    pub unsafe fn integer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().integer_string())
    }

    #[inline]
    pub unsafe fn interceptor_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().interceptor_info_map())
    }

    #[inline]
    pub unsafe fn internalized_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().internalized_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn internalized_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().internalized_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn interpreter_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().interpreter_data_map())
    }

    #[inline]
    pub unsafe fn interpreter_trampoline_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().interpreter_trampoline_symbol())
    }

    #[inline]
    pub unsafe fn intl_fallback_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().intl_fallback_symbol())
    }

    #[inline]
    pub unsafe fn invalid_prototype_validity_cell(&self) -> Handle_2<Cell> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().invalid_prototype_validity_cell())
    }

    #[inline]
    pub unsafe fn ir_regexp_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ir_regexp_data_map())
    }

    #[inline]
    pub unsafe fn is_extensible_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().is_extensible_string())
    }

    #[inline]
    pub unsafe fn is_word_like_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().is_word_like_string())
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().is_concat_spreadable_symbol())
    }

    #[inline]
    pub unsafe fn iso8601_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso8601_string())
    }

    #[inline]
    pub unsafe fn iso_day_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_day_string())
    }

    #[inline]
    pub unsafe fn iso_hour_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_hour_string())
    }

    #[inline]
    pub unsafe fn iso_microsecond_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_microsecond_string())
    }

    #[inline]
    pub unsafe fn iso_millisecond_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_millisecond_string())
    }

    #[inline]
    pub unsafe fn iso_minute_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_minute_string())
    }

    #[inline]
    pub unsafe fn iso_month_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_month_string())
    }

    #[inline]
    pub unsafe fn iso_nanosecond_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_nanosecond_string())
    }

    #[inline]
    pub unsafe fn iso_second_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_second_string())
    }

    #[inline]
    pub unsafe fn iso_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_year_string())
    }

    #[inline]
    pub unsafe fn iterator_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iterator_symbol())
    }

    #[inline]
    pub unsafe fn j_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().j_string_2())
    }

    #[inline]
    pub unsafe fn js_memory_estimate_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().js_memory_estimate_string())
    }

    #[inline]
    pub unsafe fn js_memory_range_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().js_memory_range_string())
    }

    #[inline]
    pub unsafe fn k_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().k_string_2())
    }

    #[inline]
    pub unsafe fn kana_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().kana_string())
    }

    #[inline]
    pub unsafe fn keys_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().keys_string())
    }

    #[inline]
    pub unsafe fn l_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().l_string_2())
    }

    #[inline]
    pub unsafe fn language_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().language_display_string())
    }

    #[inline]
    pub unsafe fn language_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().language_string())
    }

    #[inline]
    pub unsafe fn largest_unit_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().largest_unit_string())
    }

    #[inline]
    pub unsafe fn last_index_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().last_index_string())
    }

    #[inline]
    pub unsafe fn last_chunk_handling_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().last_chunk_handling_string())
    }

    #[inline]
    pub unsafe fn latin1_80_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_80_string())
    }

    #[inline]
    pub unsafe fn latin1_81_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_81_string())
    }

    #[inline]
    pub unsafe fn latin1_82_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_82_string())
    }

    #[inline]
    pub unsafe fn latin1_83_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_83_string())
    }

    #[inline]
    pub unsafe fn latin1_84_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_84_string())
    }

    #[inline]
    pub unsafe fn latin1_85_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_85_string())
    }

    #[inline]
    pub unsafe fn latin1_86_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_86_string())
    }

    #[inline]
    pub unsafe fn latin1_87_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_87_string())
    }

    #[inline]
    pub unsafe fn latin1_88_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_88_string())
    }

    #[inline]
    pub unsafe fn latin1_89_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_89_string())
    }

    #[inline]
    pub unsafe fn latin1_8a_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_8a_string())
    }

    #[inline]
    pub unsafe fn latin1_8b_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_8b_string())
    }

    #[inline]
    pub unsafe fn latin1_8c_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_8c_string())
    }

    #[inline]
    pub unsafe fn latin1_8d_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_8d_string())
    }

    #[inline]
    pub unsafe fn latin1_8e_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_8e_string())
    }

    #[inline]
    pub unsafe fn latin1_8f_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_8f_string())
    }

    #[inline]
    pub unsafe fn latin1_90_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_90_string())
    }

    #[inline]
    pub unsafe fn latin1_91_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_91_string())
    }

    #[inline]
    pub unsafe fn latin1_92_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_92_string())
    }

    #[inline]
    pub unsafe fn latin1_93_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_93_string())
    }

    #[inline]
    pub unsafe fn latin1_94_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_94_string())
    }

    #[inline]
    pub unsafe fn latin1_95_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_95_string())
    }

    #[inline]
    pub unsafe fn latin1_96_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_96_string())
    }

    #[inline]
    pub unsafe fn latin1_97_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_97_string())
    }

    #[inline]
    pub unsafe fn latin1_98_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_98_string())
    }

    #[inline]
    pub unsafe fn latin1_99_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_99_string())
    }

    #[inline]
    pub unsafe fn latin1_9a_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_9a_string())
    }

    #[inline]
    pub unsafe fn latin1_9b_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_9b_string())
    }

    #[inline]
    pub unsafe fn latin1_9c_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_9c_string())
    }

    #[inline]
    pub unsafe fn latin1_9d_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_9d_string())
    }

    #[inline]
    pub unsafe fn latin1_9e_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_9e_string())
    }

    #[inline]
    pub unsafe fn latin1_9f_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_9f_string())
    }

    #[inline]
    pub unsafe fn latin1_a0_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a0_string())
    }

    #[inline]
    pub unsafe fn latin1_a1_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a1_string())
    }

    #[inline]
    pub unsafe fn latin1_a2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a2_string())
    }

    #[inline]
    pub unsafe fn latin1_a3_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a3_string())
    }

    #[inline]
    pub unsafe fn latin1_a4_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a4_string())
    }

    #[inline]
    pub unsafe fn latin1_a5_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a5_string())
    }

    #[inline]
    pub unsafe fn latin1_a6_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a6_string())
    }

    #[inline]
    pub unsafe fn latin1_a7_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a7_string())
    }

    #[inline]
    pub unsafe fn latin1_a8_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a8_string())
    }

    #[inline]
    pub unsafe fn latin1_a9_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a9_string())
    }

    #[inline]
    pub unsafe fn latin1_aa_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_aa_string())
    }

    #[inline]
    pub unsafe fn latin1_ab_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ab_string())
    }

    #[inline]
    pub unsafe fn latin1_ac_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ac_string())
    }

    #[inline]
    pub unsafe fn latin1_ad_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ad_string())
    }

    #[inline]
    pub unsafe fn latin1_ae_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ae_string())
    }

    #[inline]
    pub unsafe fn latin1_af_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_af_string())
    }

    #[inline]
    pub unsafe fn latin1_b0_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b0_string())
    }

    #[inline]
    pub unsafe fn latin1_b1_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b1_string())
    }

    #[inline]
    pub unsafe fn latin1_b2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b2_string())
    }

    #[inline]
    pub unsafe fn latin1_b3_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b3_string())
    }

    #[inline]
    pub unsafe fn latin1_b4_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b4_string())
    }

    #[inline]
    pub unsafe fn latin1_b5_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b5_string())
    }

    #[inline]
    pub unsafe fn latin1_b6_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b6_string())
    }

    #[inline]
    pub unsafe fn latin1_b7_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b7_string())
    }

    #[inline]
    pub unsafe fn latin1_b8_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b8_string())
    }

    #[inline]
    pub unsafe fn latin1_b9_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b9_string())
    }

    #[inline]
    pub unsafe fn latin1_ba_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ba_string())
    }

    #[inline]
    pub unsafe fn latin1_bb_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_bb_string())
    }

    #[inline]
    pub unsafe fn latin1_bc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_bc_string())
    }

    #[inline]
    pub unsafe fn latin1_bd_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_bd_string())
    }

    #[inline]
    pub unsafe fn latin1_be_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_be_string())
    }

    #[inline]
    pub unsafe fn latin1_bf_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_bf_string())
    }

    #[inline]
    pub unsafe fn latin1_c0_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c0_string())
    }

    #[inline]
    pub unsafe fn latin1_c1_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c1_string())
    }

    #[inline]
    pub unsafe fn latin1_c2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c2_string())
    }

    #[inline]
    pub unsafe fn latin1_c3_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c3_string())
    }

    #[inline]
    pub unsafe fn latin1_c4_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c4_string())
    }

    #[inline]
    pub unsafe fn latin1_c5_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c5_string())
    }

    #[inline]
    pub unsafe fn latin1_c6_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c6_string())
    }

    #[inline]
    pub unsafe fn latin1_c7_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c7_string())
    }

    #[inline]
    pub unsafe fn latin1_c8_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c8_string())
    }

    #[inline]
    pub unsafe fn latin1_c9_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c9_string())
    }

    #[inline]
    pub unsafe fn latin1_ca_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ca_string())
    }

    #[inline]
    pub unsafe fn latin1_cb_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_cb_string())
    }

    #[inline]
    pub unsafe fn latin1_cc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_cc_string())
    }

    #[inline]
    pub unsafe fn latin1_cd_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_cd_string())
    }

    #[inline]
    pub unsafe fn latin1_ce_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ce_string())
    }

    #[inline]
    pub unsafe fn latin1_cf_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_cf_string())
    }

    #[inline]
    pub unsafe fn latin1_d0_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d0_string())
    }

    #[inline]
    pub unsafe fn latin1_d1_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d1_string())
    }

    #[inline]
    pub unsafe fn latin1_d2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d2_string())
    }

    #[inline]
    pub unsafe fn latin1_d3_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d3_string())
    }

    #[inline]
    pub unsafe fn latin1_d4_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d4_string())
    }

    #[inline]
    pub unsafe fn latin1_d5_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d5_string())
    }

    #[inline]
    pub unsafe fn latin1_d6_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d6_string())
    }

    #[inline]
    pub unsafe fn latin1_d7_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d7_string())
    }

    #[inline]
    pub unsafe fn latin1_d8_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d8_string())
    }

    #[inline]
    pub unsafe fn latin1_d9_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d9_string())
    }

    #[inline]
    pub unsafe fn latin1_da_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_da_string())
    }

    #[inline]
    pub unsafe fn latin1_db_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_db_string())
    }

    #[inline]
    pub unsafe fn latin1_dc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_dc_string())
    }

    #[inline]
    pub unsafe fn latin1_dd_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_dd_string())
    }

    #[inline]
    pub unsafe fn latin1_de_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_de_string())
    }

    #[inline]
    pub unsafe fn latin1_df_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_df_string())
    }

    #[inline]
    pub unsafe fn latin1_e0_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e0_string())
    }

    #[inline]
    pub unsafe fn latin1_e1_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e1_string())
    }

    #[inline]
    pub unsafe fn latin1_e2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e2_string())
    }

    #[inline]
    pub unsafe fn latin1_e3_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e3_string())
    }

    #[inline]
    pub unsafe fn latin1_e4_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e4_string())
    }

    #[inline]
    pub unsafe fn latin1_e5_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e5_string())
    }

    #[inline]
    pub unsafe fn latin1_e6_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e6_string())
    }

    #[inline]
    pub unsafe fn latin1_e7_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e7_string())
    }

    #[inline]
    pub unsafe fn latin1_e8_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e8_string())
    }

    #[inline]
    pub unsafe fn latin1_e9_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e9_string())
    }

    #[inline]
    pub unsafe fn latin1_ea_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ea_string())
    }

    #[inline]
    pub unsafe fn latin1_eb_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_eb_string())
    }

    #[inline]
    pub unsafe fn latin1_ec_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ec_string())
    }

    #[inline]
    pub unsafe fn latin1_ed_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ed_string())
    }

    #[inline]
    pub unsafe fn latin1_ee_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ee_string())
    }

    #[inline]
    pub unsafe fn latin1_ef_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ef_string())
    }

    #[inline]
    pub unsafe fn latin1_f0_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f0_string())
    }

    #[inline]
    pub unsafe fn latin1_f1_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f1_string())
    }

    #[inline]
    pub unsafe fn latin1_f2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f2_string())
    }

    #[inline]
    pub unsafe fn latin1_f3_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f3_string())
    }

    #[inline]
    pub unsafe fn latin1_f4_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f4_string())
    }

    #[inline]
    pub unsafe fn latin1_f5_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f5_string())
    }

    #[inline]
    pub unsafe fn latin1_f6_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f6_string())
    }

    #[inline]
    pub unsafe fn latin1_f7_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f7_string())
    }

    #[inline]
    pub unsafe fn latin1_f8_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f8_string())
    }

    #[inline]
    pub unsafe fn latin1_f9_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f9_string())
    }

    #[inline]
    pub unsafe fn latin1_fa_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_fa_string())
    }

    #[inline]
    pub unsafe fn latin1_fb_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_fb_string())
    }

    #[inline]
    pub unsafe fn latin1_fc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_fc_string())
    }

    #[inline]
    pub unsafe fn latin1_fd_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_fd_string())
    }

    #[inline]
    pub unsafe fn latin1_fe_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_fe_string())
    }

    #[inline]
    pub unsafe fn latin1_ff_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ff_string())
    }

    #[inline]
    pub unsafe fn length_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().length_string())
    }

    #[inline]
    pub unsafe fn less_precision_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().less_precision_string())
    }

    #[inline]
    pub unsafe fn less_than_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().less_than_string())
    }

    #[inline]
    pub unsafe fn let_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().let_string())
    }

    #[inline]
    pub unsafe fn letter_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().letter_string())
    }

    #[inline]
    pub unsafe fn line_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().line_string())
    }

    #[inline]
    pub unsafe fn linear_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().linear_string())
    }

    #[inline]
    pub unsafe fn list_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().list_string())
    }

    #[inline]
    pub unsafe fn literal_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().literal_string())
    }

    #[inline]
    pub unsafe fn load_handler1_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().load_handler1_map())
    }

    #[inline]
    pub unsafe fn load_handler2_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().load_handler2_map())
    }

    #[inline]
    pub unsafe fn load_handler3_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().load_handler3_map())
    }

    #[inline]
    pub unsafe fn load_handler4_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().load_handler4_map())
    }

    #[inline]
    pub unsafe fn load_handler5_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().load_handler5_map())
    }

    #[inline]
    pub unsafe fn locale_matcher_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().locale_matcher_string())
    }

    #[inline]
    pub unsafe fn locale_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().locale_string())
    }

    #[inline]
    pub unsafe fn long_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().long_string())
    }

    #[inline]
    pub unsafe fn loose_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().loose_string())
    }

    #[inline]
    pub unsafe fn lower_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().lower_string())
    }

    #[inline]
    pub unsafe fn ltr_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ltr_string())
    }

    #[inline]
    pub unsafe fn m_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().m_string_2())
    }

    #[inline]
    pub unsafe fn many_closures_cell(&self) -> Handle_2<FeedbackCell> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().many_closures_cell())
    }

    #[inline]
    pub unsafe fn many_closures_cell_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().many_closures_cell_map())
    }

    #[inline]
    pub unsafe fn match_all_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().match_all_symbol())
    }

    #[inline]
    pub unsafe fn match_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().match_symbol())
    }

    #[inline]
    pub unsafe fn max_byte_length_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().max_byte_length_string())
    }

    #[inline]
    pub unsafe fn max_safe_integer(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().max_safe_integer())
    }

    #[inline]
    pub unsafe fn max_uint_32(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().max_uint_32())
    }

    #[inline]
    pub unsafe fn maximum_fraction_digits_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().maximum_fraction_digits_string())
    }

    #[inline]
    pub unsafe fn maximum_significant_digits_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().maximum_significant_digits_string())
    }

    #[inline]
    pub unsafe fn medium_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().medium_string())
    }

    #[inline]
    pub unsafe fn mega_dom_handler_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().mega_dom_handler_map())
    }

    #[inline]
    pub unsafe fn mega_dom_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().mega_dom_symbol())
    }

    #[inline]
    pub unsafe fn megamorphic_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().megamorphic_symbol())
    }

    #[inline]
    pub unsafe fn merge_fields_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().merge_fields_string())
    }

    #[inline]
    pub unsafe fn message_object_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().message_object_map())
    }

    #[inline]
    pub unsafe fn message_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().message_string())
    }

    #[inline]
    pub unsafe fn meta_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().meta_map())
    }

    #[inline]
    pub unsafe fn meta_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().meta_string())
    }

    #[inline]
    pub unsafe fn microsecond_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().microsecond_string())
    }

    #[inline]
    pub unsafe fn microseconds_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().microseconds_display_string())
    }

    #[inline]
    pub unsafe fn microseconds_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().microseconds_string())
    }

    #[inline]
    pub unsafe fn millisecond_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().millisecond_string())
    }

    #[inline]
    pub unsafe fn milliseconds_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().milliseconds_display_string())
    }

    #[inline]
    pub unsafe fn milliseconds_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().milliseconds_string())
    }

    #[inline]
    pub unsafe fn min2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().min2_string())
    }

    #[inline]
    pub unsafe fn minimal_days_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minimal_days_string())
    }

    #[inline]
    pub unsafe fn minimum_fraction_digits_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minimum_fraction_digits_string())
    }

    #[inline]
    pub unsafe fn minimum_integer_digits_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minimum_integer_digits_string())
    }

    #[inline]
    pub unsafe fn minimum_significant_digits_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minimum_significant_digits_string())
    }

    #[inline]
    pub unsafe fn minus_sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minus_sign_string())
    }

    #[inline]
    pub unsafe fn minus_0(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minus_0())
    }

    #[inline]
    pub unsafe fn minus_infinity_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minus_infinity_string())
    }

    #[inline]
    pub unsafe fn minus_infinity_value(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minus_infinity_value())
    }

    #[inline]
    pub unsafe fn minus_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minus_string())
    }

    #[inline]
    pub unsafe fn minus_zero_value(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minus_zero_value())
    }

    #[inline]
    pub unsafe fn minute_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minute_string())
    }

    #[inline]
    pub unsafe fn minutes_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minutes_display_string())
    }

    #[inline]
    pub unsafe fn minutes_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minutes_string())
    }

    #[inline]
    pub unsafe fn module_info_entry_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().module_info_entry_map())
    }

    #[inline]
    pub unsafe fn module_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().module_info_map())
    }

    #[inline]
    pub unsafe fn module_request_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().module_request_map())
    }

    #[inline]
    pub unsafe fn month_code_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().month_code_string())
    }

    #[inline]
    pub unsafe fn month_day_from_fields_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().month_day_from_fields_string())
    }

    #[inline]
    pub unsafe fn month_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().month_string())
    }

    #[inline]
    pub unsafe fn months_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().months_display_string())
    }

    #[inline]
    pub unsafe fn months_in_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().months_in_year_string())
    }

    #[inline]
    pub unsafe fn months_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().months_string())
    }

    #[inline]
    pub unsafe fn more_precision_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().more_precision_string())
    }

    #[inline]
    pub unsafe fn multiline_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().multiline_string())
    }

    #[inline]
    pub unsafe fn n_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().n_string_2())
    }

    #[inline]
    pub unsafe fn name_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().name_dictionary_map())
    }

    #[inline]
    pub unsafe fn name_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().name_string())
    }

    #[inline]
    pub unsafe fn name_to_index_hash_table_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().name_to_index_hash_table_map())
    }

    #[inline]
    pub unsafe fn nan_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nan_string_2())
    }

    #[inline]
    pub unsafe fn nan_value(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nan_value())
    }

    #[inline]
    pub unsafe fn nanosecond_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nanosecond_string())
    }

    #[inline]
    pub unsafe fn nanoseconds_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nanoseconds_display_string())
    }

    #[inline]
    pub unsafe fn nanoseconds_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nanoseconds_string())
    }

    #[inline]
    pub unsafe fn narrow_symbol_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().narrow_symbol_string())
    }

    #[inline]
    pub unsafe fn narrow_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().narrow_string())
    }

    #[inline]
    pub unsafe fn native_context_index_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().native_context_index_symbol())
    }

    #[inline]
    pub unsafe fn native_scope_info(&self) -> Handle_2<ScopeInfo> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().native_scope_info())
    }

    #[inline]
    pub unsafe fn native_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().native_string())
    }

    #[inline]
    pub unsafe fn negative_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().negative_string())
    }

    #[inline]
    pub unsafe fn never_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().never_string())
    }

    #[inline]
    pub unsafe fn next_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().next_string())
    }

    #[inline]
    pub unsafe fn nine_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nine_string())
    }

    #[inline]
    pub unsafe fn no_closures_cell_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().no_closures_cell_map())
    }

    #[inline]
    pub unsafe fn none_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().none_string())
    }

    #[inline]
    pub unsafe fn nonextensible_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nonextensible_symbol())
    }

    #[inline]
    pub unsafe fn noop_indexed_interceptor_info(&self) -> Handle_2<InterceptorInfo> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().noop_indexed_interceptor_info())
    }

    #[inline]
    pub unsafe fn noop_named_interceptor_info(&self) -> Handle_2<InterceptorInfo> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().noop_named_interceptor_info())
    }

    #[inline]
    pub unsafe fn normal_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().normal_string())
    }

    #[inline]
    pub unsafe fn not_equal_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().not_equal_string())
    }

    #[inline]
    pub unsafe fn not_mapped_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().not_mapped_symbol())
    }

    #[inline]
    pub unsafe fn notation_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().notation_string())
    }

    #[inline]
    pub unsafe fn null_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().null_map())
    }

    #[inline]
    pub unsafe fn null_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().null_string())
    }

    #[inline]
    pub unsafe fn null_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().null_to_string())
    }

    #[inline]
    pub unsafe fn null_value(&self) -> Handle_2<Null> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().null_value())
    }

    #[inline]
    pub unsafe fn number_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().number_dictionary_map())
    }

    #[inline]
    pub unsafe fn number_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().number_string_2())
    }

    #[inline]
    pub unsafe fn number_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().number_to_string())
    }

    #[inline]
    pub unsafe fn numbering_system_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().numbering_system_string())
    }

    pub unsafe fn numbering_system_string_plain(p0: *mut Self) -> Handle_2<InternalizedString> {
        (*p0).numbering_system_string()
    }

    #[inline]
    pub unsafe fn numbering_systems_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().numbering_systems_string())
    }

    #[inline]
    pub unsafe fn numeric_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().numeric_string())
    }

    pub unsafe fn numeric_string_plain(p0: *mut Self) -> Handle_2<InternalizedString> { (*p0).numeric_string() }

    #[inline]
    pub unsafe fn o_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().o_string_2())
    }

    #[inline]
    pub unsafe fn object_boilerplate_description_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().object_boilerplate_description_map())
    }

    #[inline]
    pub unsafe fn object_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().object_string_2())
    }

    #[inline]
    pub unsafe fn object_template_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().object_template_info_map())
    }

    #[inline]
    pub unsafe fn object_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().object_to_string())
    }

    #[inline]
    pub unsafe fn offset_nanoseconds_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().offset_nanoseconds_string())
    }

    #[inline]
    pub unsafe fn offset_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().offset_string())
    }

    #[inline]
    pub unsafe fn ok_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ok_string())
    }

    #[inline]
    pub unsafe fn on_heap_basic_block_profiler_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().on_heap_basic_block_profiler_data_map())
    }

    #[inline]
    pub unsafe fn one_closure_cell_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().one_closure_cell_map())
    }

    #[inline]
    pub unsafe fn one_pointer_filler_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().one_pointer_filler_map())
    }

    #[inline]
    pub unsafe fn one_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().one_string())
    }

    #[inline]
    pub unsafe fn open_brace_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().open_brace_string())
    }

    #[inline]
    pub unsafe fn open_bracket_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().open_bracket_string())
    }

    #[inline]
    pub unsafe fn open_parenthesis_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().open_parenthesis_string())
    }

    #[inline]
    pub unsafe fn optimized_out(&self) -> Handle_2<OptimizedOut> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().optimized_out())
    }

    #[inline]
    pub unsafe fn ordered_hash_map_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ordered_hash_map_map())
    }

    #[inline]
    pub unsafe fn ordered_hash_set_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ordered_hash_set_map())
    }

    #[inline]
    pub unsafe fn ordered_name_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ordered_name_dictionary_map())
    }

    #[inline]
    pub unsafe fn ordinal_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ordinal_string())
    }

    #[inline]
    pub unsafe fn other_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().other_string())
    }

    #[inline]
    pub unsafe fn overflow_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().overflow_string())
    }

    #[inline]
    pub unsafe fn own_keys_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().own_keys_string())
    }

    #[inline]
    pub unsafe fn p_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().p_string_2())
    }

    #[inline]
    pub unsafe fn percent_sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().percent_sign_string())
    }

    #[inline]
    pub unsafe fn percent_sign_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().percent_sign_string_2())
    }

    #[inline]
    pub unsafe fn percent_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().percent_string())
    }

    #[inline]
    pub unsafe fn pipe_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().pipe_string())
    }

    #[inline]
    pub unsafe fn plain_date_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().plain_date_string())
    }

    #[inline]
    pub unsafe fn plain_time_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().plain_time_string())
    }

    #[inline]
    pub unsafe fn plus_sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().plus_sign_string())
    }

    #[inline]
    pub unsafe fn plus_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().plus_string())
    }

    #[inline]
    pub unsafe fn position_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().position_string())
    }

    #[inline]
    pub unsafe fn preallocated_number_string_table(&self) -> Handle_2<FixedArray> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().preallocated_number_string_table())
    }

    #[inline]
    pub unsafe fn preparse_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().preparse_data_map())
    }

    #[inline]
    pub unsafe fn prevent_extensions_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().prevent_extensions_string())
    }

    #[inline]
    pub unsafe fn private_constructor_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().private_constructor_string())
    }

    #[inline]
    pub unsafe fn promise_awaited_by_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_awaited_by_symbol())
    }

    #[inline]
    pub unsafe fn promise_capability_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_capability_map())
    }

    #[inline]
    pub unsafe fn promise_debug_message_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_debug_message_symbol())
    }

    #[inline]
    pub unsafe fn promise_forwarding_handler_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_forwarding_handler_symbol())
    }

    #[inline]
    pub unsafe fn promise_fulfill_reaction_job_task_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_fulfill_reaction_job_task_map())
    }

    #[inline]
    pub unsafe fn promise_handled_by_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_handled_by_symbol())
    }

    #[inline]
    pub unsafe fn promise_hole_value(&self) -> Handle_2<PromiseHole> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_hole_value())
    }

    #[inline]
    pub unsafe fn promise_reaction_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_reaction_map())
    }

    #[inline]
    pub unsafe fn promise_reject_reaction_job_task_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_reject_reaction_job_task_map())
    }

    #[inline]
    pub unsafe fn promise_resolve_thenable_job_task_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_resolve_thenable_job_task_map())
    }

    #[inline]
    pub unsafe fn promise_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_string_2())
    }

    #[inline]
    pub unsafe fn property_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().property_array_map())
    }

    #[inline]
    pub unsafe fn property_cell_hole_value(&self) -> Handle_2<PropertyCellHole> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().property_cell_hole_value())
    }

    #[inline]
    pub unsafe fn property_descriptor_object_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().property_descriptor_object_map())
    }

    #[inline]
    pub unsafe fn protected_fixed_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().protected_fixed_array_map())
    }

    #[inline]
    pub unsafe fn protected_weak_fixed_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().protected_weak_fixed_array_map())
    }

    #[inline]
    pub unsafe fn proto_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().proto_string())
    }

    #[inline]
    pub unsafe fn prototype_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().prototype_info_map())
    }

    #[inline]
    pub unsafe fn prototype_shared_closure_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().prototype_shared_closure_info_map())
    }

    #[inline]
    pub unsafe fn prototype_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().prototype_string())
    }

    #[inline]
    pub unsafe fn proxy_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().proxy_string_2())
    }

    #[inline]
    pub unsafe fn q_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().q_string_2())
    }

    #[inline]
    pub unsafe fn quarter_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().quarter_string())
    }

    #[inline]
    pub unsafe fn query_colon_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().query_colon_string())
    }

    #[inline]
    pub unsafe fn question_mark_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().question_mark_string())
    }

    #[inline]
    pub unsafe fn r_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().r_string_2())
    }

    #[inline]
    pub unsafe fn raw_json_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().raw_json_string())
    }

    #[inline]
    pub unsafe fn raw_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().raw_string())
    }

    #[inline]
    pub unsafe fn read_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().read_string())
    }

    #[inline]
    pub unsafe fn regexp_boilerplate_description_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_boilerplate_description_map())
    }

    #[inline]
    pub unsafe fn regexp_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_data_map())
    }

    #[inline]
    pub unsafe fn regexp_data_wrapper_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_data_wrapper_map())
    }

    #[inline]
    pub unsafe fn regexp_match_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_match_info_map())
    }

    #[inline]
    pub unsafe fn regexp_result_regexp_input_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_result_regexp_input_symbol())
    }

    #[inline]
    pub unsafe fn regexp_result_regexp_last_index_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_result_regexp_last_index_symbol())
    }

    #[inline]
    pub unsafe fn regexp_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_to_string())
    }

    #[inline]
    pub unsafe fn region_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().region_string())
    }

    #[inline]
    pub unsafe fn registered_symbol_table_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().registered_symbol_table_map())
    }

    #[inline]
    pub unsafe fn reject_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().reject_string())
    }

    #[inline]
    pub unsafe fn related_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().related_year_string())
    }

    #[inline]
    pub unsafe fn relative_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().relative_to_string())
    }

    #[inline]
    pub unsafe fn replace_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().replace_symbol())
    }

    #[inline]
    pub unsafe fn resizable_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().resizable_string())
    }

    #[inline]
    pub unsafe fn resolve_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().resolve_string())
    }

    #[inline]
    pub unsafe fn return_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().return_string())
    }

    #[inline]
    pub unsafe fn revoke_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().revoke_string())
    }

    #[inline]
    pub unsafe fn rounding_increment_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().rounding_increment_string())
    }

    #[inline]
    pub unsafe fn rounding_mode_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().rounding_mode_string())
    }

    #[inline]
    pub unsafe fn rounding_priority_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().rounding_priority_string())
    }

    #[inline]
    pub unsafe fn rtl_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().rtl_string())
    }

    #[inline]
    pub unsafe fn s_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().s_string_2())
    }

    #[inline]
    pub unsafe fn scientific_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().scientific_string())
    }

    #[inline]
    pub unsafe fn scope_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().scope_info_map())
    }

    #[inline]
    pub unsafe fn script_context_table_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().script_context_table_map())
    }

    #[inline]
    pub unsafe fn script_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().script_map())
    }

    #[inline]
    pub unsafe fn script_or_module_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().script_or_module_map())
    }

    #[inline]
    pub unsafe fn script_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().script_string_2())
    }

    #[inline]
    pub unsafe fn sealed_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sealed_symbol())
    }

    #[inline]
    pub unsafe fn search_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().search_symbol())
    }

    #[inline]
    pub unsafe fn second_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().second_string())
    }

    #[inline]
    pub unsafe fn seconds_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().seconds_display_string())
    }

    #[inline]
    pub unsafe fn seconds_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().seconds_string())
    }

    #[inline]
    pub unsafe fn segment_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().segment_string())
    }

    #[inline]
    pub unsafe fn self_reference_marker(&self) -> Handle_2<SelfReferenceMarker> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().self_reference_marker())
    }

    #[inline]
    pub unsafe fn semicolon_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().semicolon_string())
    }

    #[inline]
    pub unsafe fn sensitivity_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sensitivity_string())
    }

    #[inline]
    pub unsafe fn sentence_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sentence_string())
    }

    #[inline]
    pub unsafe fn sep_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sep_string())
    }

    #[inline]
    pub unsafe fn seq_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().seq_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn seq_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().seq_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn set_prototype_of_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().set_prototype_of_string())
    }

    #[inline]
    pub unsafe fn set_space_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().set_space_string())
    }

    #[inline]
    pub unsafe fn set_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().set_string_2())
    }

    #[inline]
    pub unsafe fn seven_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().seven_string())
    }

    #[inline]
    pub unsafe fn shadow_realm_scope_info(&self) -> Handle_2<ScopeInfo> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shadow_realm_scope_info())
    }

    #[inline]
    pub unsafe fn shared_external_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_external_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn shared_external_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_external_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn shared_function_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_function_info_map())
    }

    #[inline]
    pub unsafe fn shared_function_info_wrapper_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_function_info_wrapper_map())
    }

    #[inline]
    pub unsafe fn shared_seq_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_seq_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn shared_seq_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_seq_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn shared_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_string())
    }

    #[inline]
    pub unsafe fn shared_uncached_external_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_uncached_external_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn shared_uncached_external_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_uncached_external_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn short_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().short_string())
    }

    #[inline]
    pub unsafe fn sign_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sign_display_string())
    }

    #[inline]
    pub unsafe fn sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sign_string())
    }

    #[inline]
    pub unsafe fn simple_name_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().simple_name_dictionary_map())
    }

    #[inline]
    pub unsafe fn simple_number_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().simple_number_dictionary_map())
    }

    #[inline]
    pub unsafe fn single_quote_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().single_quote_string())
    }

    #[inline]
    pub unsafe fn six_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().six_string())
    }

    #[inline]
    pub unsafe fn size_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().size_string())
    }

    #[inline]
    pub unsafe fn slash_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().slash_string())
    }

    #[inline]
    pub unsafe fn sliced_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sliced_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn sliced_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sliced_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn sloppy_arguments_elements_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sloppy_arguments_elements_map())
    }

    #[inline]
    pub unsafe fn small_ordered_hash_map_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().small_ordered_hash_map_map())
    }

    #[inline]
    pub unsafe fn small_ordered_hash_set_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().small_ordered_hash_set_map())
    }

    #[inline]
    pub unsafe fn small_ordered_name_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().small_ordered_name_dictionary_map())
    }

    #[inline]
    pub unsafe fn smallest_unit_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().smallest_unit_string())
    }

    #[inline]
    pub unsafe fn smi_max_value_plus_one(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().smi_max_value_plus_one())
    }

    #[inline]
    pub unsafe fn smi_min_value(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().smi_min_value())
    }

    #[inline]
    pub unsafe fn sort_state_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sort_state_map())
    }

    #[inline]
    pub unsafe fn source_text_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().source_text_string())
    }

    #[inline]
    pub unsafe fn source_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().source_string())
    }

    #[inline]
    pub unsafe fn source_text_module_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().source_text_module_map())
    }

    #[inline]
    pub unsafe fn space_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().space_string())
    }

    #[inline]
    pub unsafe fn species_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().species_symbol())
    }

    #[inline]
    pub unsafe fn split_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().split_symbol())
    }

    #[inline]
    pub unsafe fn stack_trace_limit_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().stack_trace_limit_string())
    }

    #[inline]
    pub unsafe fn stack_frame_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().stack_frame_info_map())
    }

    #[inline]
    pub unsafe fn stack_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().stack_string())
    }

    #[inline]
    pub unsafe fn stack_trace_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().stack_trace_info_map())
    }

    #[inline]
    pub unsafe fn stale_register(&self) -> Handle_2<StaleRegister> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().stale_register())
    }

    #[inline]
    pub unsafe fn standard_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().standard_string())
    }

    #[inline]
    pub unsafe fn start_range_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().start_range_string())
    }

    #[inline]
    pub unsafe fn static_initializer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().static_initializer_string())
    }

    #[inline]
    pub unsafe fn sticky_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sticky_string())
    }

    #[inline]
    pub unsafe fn store_handler0_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().store_handler0_map())
    }

    #[inline]
    pub unsafe fn store_handler1_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().store_handler1_map())
    }

    #[inline]
    pub unsafe fn store_handler2_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().store_handler2_map())
    }

    #[inline]
    pub unsafe fn store_handler3_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().store_handler3_map())
    }

    #[inline]
    pub unsafe fn strict_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().strict_string())
    }

    #[inline]
    pub unsafe fn string_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().string_string_2())
    }

    #[inline]
    pub unsafe fn string_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().string_to_string())
    }

    #[inline]
    pub unsafe fn strip_if_integer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().strip_if_integer_string())
    }

    #[inline]
    pub unsafe fn style_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().style_string())
    }

    #[inline]
    pub unsafe fn suppressed_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().suppressed_string())
    }

    #[inline]
    pub unsafe fn swiss_name_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().swiss_name_dictionary_map())
    }

    #[inline]
    pub unsafe fn symbol_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_map())
    }

    #[inline]
    pub unsafe fn symbol_species_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_species_string_2())
    }

    #[inline]
    pub unsafe fn symbol_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_string_2())
    }

    #[inline]
    pub unsafe fn synthetic_module_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().synthetic_module_map())
    }

    #[inline]
    pub unsafe fn t_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().t_string_2())
    }

    #[inline]
    pub unsafe fn target_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().target_string())
    }

    #[inline]
    pub unsafe fn tdz_hole_value(&self) -> Handle_2<TdzHole> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().tdz_hole_value())
    }

    #[inline]
    pub unsafe fn template_literal_function_literal_id_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().template_literal_function_literal_id_symbol())
    }

    #[inline]
    pub unsafe fn template_literal_slot_id_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().template_literal_slot_id_symbol())
    }

    #[inline]
    pub unsafe fn template_object_description_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().template_object_description_map())
    }

    #[inline]
    pub unsafe fn term_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().term_string())
    }

    #[inline]
    pub unsafe fn termination_exception(&self) -> Handle_2<TerminationException> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().termination_exception())
    }

    #[inline]
    pub unsafe fn text_info_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().text_info_string())
    }

    #[inline]
    pub unsafe fn the_hole_value(&self) -> Handle_2<TheHole> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().the_hole_value())
    }

    #[inline]
    pub unsafe fn then_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().then_string())
    }

    #[inline]
    pub unsafe fn thin_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().thin_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn thin_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().thin_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn this_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().this_string())
    }

    #[inline]
    pub unsafe fn three_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().three_string())
    }

    #[inline]
    pub unsafe fn throw_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().throw_string())
    }

    #[inline]
    pub unsafe fn tilde_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().tilde_string())
    }

    #[inline]
    pub unsafe fn time_style_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().time_style_string())
    }

    #[inline]
    pub unsafe fn time_zone_id_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().time_zone_id_string())
    }

    #[inline]
    pub unsafe fn time_zone_name_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().time_zone_name_string())
    }

    #[inline]
    pub unsafe fn time_zone_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().time_zone_string())
    }

    #[inline]
    pub unsafe fn time_zones_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().time_zones_string())
    }

    #[inline]
    pub unsafe fn timed_out_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().timed_out_string())
    }

    #[inline]
    pub unsafe fn to_json_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().to_json_string())
    }

    #[inline]
    pub unsafe fn to_string_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().to_string_string())
    }

    #[inline]
    pub unsafe fn to_primitive_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().to_primitive_symbol())
    }

    #[inline]
    pub unsafe fn to_string_tag_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().to_string_tag_symbol())
    }

    #[inline]
    pub unsafe fn total_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().total_string())
    }

    #[inline]
    pub unsafe fn trailing_zero_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().trailing_zero_display_string())
    }

    #[inline]
    pub unsafe fn transition_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().transition_array_map())
    }

    #[inline]
    pub unsafe fn true_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().true_string())
    }

    #[inline]
    pub unsafe fn true_value(&self) -> Handle_2<True> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().true_value())
    }

    #[inline]
    pub unsafe fn trunc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().trunc_string())
    }

    #[inline]
    pub unsafe fn trusted_byte_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().trusted_byte_array_map())
    }

    #[inline]
    pub unsafe fn trusted_fixed_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().trusted_fixed_array_map())
    }

    #[inline]
    pub unsafe fn trusted_foreign_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().trusted_foreign_map())
    }

    #[inline]
    pub unsafe fn trusted_weak_fixed_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().trusted_weak_fixed_array_map())
    }

    #[inline]
    pub unsafe fn tuple2_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().tuple2_map())
    }

    #[inline]
    pub unsafe fn turbofan_bitset_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turbofan_bitset_type_map())
    }

    #[inline]
    pub unsafe fn turbofan_heap_constant_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turbofan_heap_constant_type_map())
    }

    #[inline]
    pub unsafe fn turbofan_other_number_constant_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turbofan_other_number_constant_type_map())
    }

    #[inline]
    pub unsafe fn turbofan_range_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turbofan_range_type_map())
    }

    #[inline]
    pub unsafe fn turbofan_union_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turbofan_union_type_map())
    }

    #[inline]
    pub unsafe fn turboshaft_float64range_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turboshaft_float64range_type_map())
    }

    #[inline]
    pub unsafe fn turboshaft_float64set_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turboshaft_float64set_type_map())
    }

    #[inline]
    pub unsafe fn turboshaft_word32range_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turboshaft_word32range_type_map())
    }

    #[inline]
    pub unsafe fn turboshaft_word32set_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turboshaft_word32set_type_map())
    }

    #[inline]
    pub unsafe fn turboshaft_word64range_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turboshaft_word64range_type_map())
    }

    #[inline]
    pub unsafe fn turboshaft_word64set_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turboshaft_word64set_type_map())
    }

    #[inline]
    pub unsafe fn two_digit_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().two_digit_string())
    }

    #[inline]
    pub unsafe fn two_pointer_filler_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().two_pointer_filler_map())
    }

    #[inline]
    pub unsafe fn two_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().two_string())
    }

    #[inline]
    pub unsafe fn type_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().type_string())
    }

    #[inline]
    pub unsafe fn u_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().u_string_2())
    }

    #[inline]
    pub unsafe fn uncached_external_internalized_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(
            self.isolate().roots_table().uncached_external_internalized_one_byte_string_map(),
        )
    }

    #[inline]
    pub unsafe fn uncached_external_internalized_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(
            self.isolate().roots_table().uncached_external_internalized_two_byte_string_map(),
        )
    }

    #[inline]
    pub unsafe fn uncached_external_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uncached_external_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn uncached_external_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uncached_external_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn uncompiled_data_with_preparse_data_and_job_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uncompiled_data_with_preparse_data_and_job_map())
    }

    #[inline]
    pub unsafe fn uncompiled_data_with_preparse_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uncompiled_data_with_preparse_data_map())
    }

    #[inline]
    pub unsafe fn uncompiled_data_without_preparse_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uncompiled_data_without_preparse_data_map())
    }

    #[inline]
    pub unsafe fn uncompiled_data_without_preparse_data_with_job_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(
            self.isolate().roots_table().uncompiled_data_without_preparse_data_with_job_map(),
        )
    }

    #[inline]
    pub unsafe fn undefined_context_cell(&self) -> Handle_2<ContextCell> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().undefined_context_cell())
    }

    #[inline]
    pub unsafe fn undefined_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().undefined_map())
    }

    #[inline]
    pub unsafe fn undefined_nan_value(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().undefined_nan_value())
    }

    #[inline]
    pub unsafe fn undefined_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().undefined_string())
    }

    #[inline]
    pub unsafe fn undefined_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().undefined_to_string())
    }

    #[inline]
    pub unsafe fn undefined_value(&self) -> Handle_2<Undefined> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().undefined_value())
    }

    #[inline]
    pub unsafe fn underscore_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().underscore_string())
    }

    #[inline]
    pub unsafe fn unicode_sets_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().unicode_sets_string())
    }

    #[inline]
    pub unsafe fn unicode_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().unicode_string())
    }

    #[inline]
    pub unsafe fn uninitialized_heap_number_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uninitialized_heap_number_map())
    }

    #[inline]
    pub unsafe fn uninitialized_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uninitialized_symbol())
    }

    #[inline]
    pub unsafe fn uninitialized_value(&self) -> Handle_2<UninitializedHole> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uninitialized_value())
    }

    #[inline]
    pub unsafe fn unit_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().unit_display_string())
    }

    #[inline]
    pub unsafe fn unit_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().unit_string())
    }

    #[inline]
    pub unsafe fn unknown_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().unknown_string())
    }

    #[inline]
    pub unsafe fn unscopables_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().unscopables_symbol())
    }

    #[inline]
    pub unsafe fn upper_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().upper_string())
    }

    #[inline]
    pub unsafe fn usage_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().usage_string())
    }

    #[inline]
    pub unsafe fn use_grouping_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().use_grouping_string())
    }

    #[inline]
    pub unsafe fn v_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().v_string_2())
    }

    #[inline]
    pub unsafe fn value_of_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().value_of_string())
    }

    #[inline]
    pub unsafe fn value_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().value_string())
    }

    #[inline]
    pub unsafe fn variants_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().variants_string())
    }

    #[inline]
    pub unsafe fn w_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().w_string_2())
    }

    #[inline]
    pub unsafe fn wasm_capi_function_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_capi_function_data_map())
    }

    #[inline]
    pub unsafe fn wasm_continuation_object_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_continuation_object_map())
    }

    #[inline]
    pub unsafe fn wasm_cross_instance_call_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_cross_instance_call_symbol())
    }

    #[inline]
    pub unsafe fn wasm_debug_proxy_cache_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_debug_proxy_cache_symbol())
    }

    #[inline]
    pub unsafe fn wasm_debug_proxy_names_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_debug_proxy_names_symbol())
    }

    #[inline]
    pub unsafe fn wasm_dispatch_table_for_imports_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_dispatch_table_for_imports_map())
    }

    #[inline]
    pub unsafe fn wasm_dispatch_table_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_dispatch_table_map())
    }

    #[inline]
    pub unsafe fn wasm_exception_tag_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_exception_tag_map())
    }

    #[inline]
    pub unsafe fn wasm_exception_tag_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_exception_tag_symbol())
    }

    #[inline]
    pub unsafe fn wasm_exception_values_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_exception_values_symbol())
    }

    #[inline]
    pub unsafe fn wasm_exported_function_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_exported_function_data_map())
    }

    #[inline]
    pub unsafe fn wasm_fast_api_call_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_fast_api_call_data_map())
    }

    #[inline]
    pub unsafe fn wasm_func_ref_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_func_ref_map())
    }

    #[inline]
    pub unsafe fn wasm_import_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_import_data_map())
    }

    #[inline]
    pub unsafe fn wasm_internal_function_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_internal_function_map())
    }

    #[inline]
    pub unsafe fn wasm_null(&self) -> Handle_2<WasmNull> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_null())
    }

    #[inline]
    pub unsafe fn wasm_null_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_null_map())
    }

    #[inline]
    pub unsafe fn wasm_resume_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_resume_data_map())
    }

    #[inline]
    pub unsafe fn wasm_stack_object_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_stack_object_map())
    }

    #[inline]
    pub unsafe fn wasm_string_view_iter_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_string_view_iter_map())
    }

    #[inline]
    pub unsafe fn wasm_suspender_object_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_suspender_object_map())
    }

    #[inline]
    pub unsafe fn wasm_trusted_instance_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_trusted_instance_data_map())
    }

    #[inline]
    pub unsafe fn wasm_type_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_type_info_map())
    }

    #[inline]
    pub unsafe fn wasm_uncatchable_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_uncatchable_symbol())
    }

    #[inline]
    pub unsafe fn weak_array_list_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weak_array_list_map())
    }

    #[inline]
    pub unsafe fn weak_cell_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weak_cell_map())
    }

    #[inline]
    pub unsafe fn weak_fixed_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weak_fixed_array_map())
    }

    #[inline]
    pub unsafe fn weak_homomorphic_fixed_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weak_homomorphic_fixed_array_map())
    }

    #[inline]
    pub unsafe fn week_info_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().week_info_string())
    }

    #[inline]
    pub unsafe fn week_of_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().week_of_year_string())
    }

    #[inline]
    pub unsafe fn week_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().week_string())
    }

    #[inline]
    pub unsafe fn weekday_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weekday_string())
    }

    #[inline]
    pub unsafe fn weekend_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weekend_string())
    }

    #[inline]
    pub unsafe fn weeks_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weeks_display_string())
    }

    #[inline]
    pub unsafe fn weeks_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weeks_string())
    }

    #[inline]
    pub unsafe fn with_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().with_string())
    }

    #[inline]
    pub unsafe fn word_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().word_string())
    }

    #[inline]
    pub unsafe fn writable_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().writable_string())
    }

    #[inline]
    pub unsafe fn written_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().written_string())
    }

    #[inline]
    pub unsafe fn x_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().x_string_2())
    }

    #[inline]
    pub unsafe fn y_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().y_string_2())
    }

    #[inline]
    pub unsafe fn year_month_from_fields_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().year_month_from_fields_string())
    }

    #[inline]
    pub unsafe fn year_name_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().year_name_string())
    }

    #[inline]
    pub unsafe fn year_of_week_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().year_of_week_string())
    }

    #[inline]
    pub unsafe fn year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().year_string())
    }

    #[inline]
    pub unsafe fn years_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().years_display_string())
    }

    #[inline]
    pub unsafe fn years_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().years_string())
    }

    #[inline]
    pub unsafe fn z_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().z_string_2())
    }

    #[inline]
    pub unsafe fn zero_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().zero_string())
    }

    #[inline]
    pub unsafe fn api_private_symbol_table(&self) -> Handle_2<RegisteredSymbolTable> {
        handle(self.isolate().heap_mut().api_private_symbol_table(), self.isolate())
    }

    #[inline]
    pub unsafe fn api_symbol_table(&self) -> Handle_2<RegisteredSymbolTable> {
        handle(self.isolate().heap_mut().api_symbol_table(), self.isolate())
    }

    #[inline]
    pub unsafe fn arguments_iterator_accessor(&self) -> Handle_2<AccessorInfo> {
        handle(self.isolate().heap_mut().arguments_iterator_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn array_buffer_detaching_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().array_buffer_detaching_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn array_buffer_mutable_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().array_buffer_mutable_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().array_from_async_array_like_on_fulfilled_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().array_from_async_array_like_on_rejected_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().array_from_async_iterable_on_fulfilled_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().array_from_async_iterable_on_rejected_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn array_iterator_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().array_iterator_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn array_length_accessor(&self) -> Handle_2<AccessorInfo> {
        handle(self.isolate().heap_mut().array_length_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn array_species_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().array_species_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().async_disposable_stack_on_fulfilled_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().async_disposable_stack_on_rejected_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().async_dispose_from_sync_dispose_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().async_from_sync_iterator_close_sync_and_rethrow_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().async_function_await_reject_closure_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().async_function_await_resolve_closure_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().async_generator_await_reject_closure_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().async_generator_await_resolve_closure_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().async_generator_return_closed_reject_closure_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().async_generator_return_closed_resolve_closure_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().async_generator_return_resolve_closure_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().async_generator_yield_with_await_resolve_closure_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        &self,
    ) -> Handle_2<SharedFunctionInfo> {
        handle(
            self.isolate().heap_mut().async_iterator_prototype_async_dispose_resolve_closure_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().async_iterator_value_unwrap_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn basic_block_profiling_data(&self) -> Handle_2<ArrayList> {
        handle(self.isolate().heap_mut().basic_block_profiling_data(), self.isolate())
    }

    #[inline]
    pub unsafe fn bound_function_length_accessor(&self) -> Handle_2<AccessorInfo> {
        handle(self.isolate().heap_mut().bound_function_length_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn bound_function_name_accessor(&self) -> Handle_2<AccessorInfo> {
        handle(self.isolate().heap_mut().bound_function_name_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn builtins_constants_table(&self) -> Handle_2<FixedArray> {
        handle(self.isolate().heap_mut().builtins_constants_table(), self.isolate())
    }

    #[inline]
    pub unsafe fn cached_bigint_divisor(&self) -> handles::Handle<Object> {
        handle(self.isolate().heap_mut().cached_bigint_divisor(), self.isolate())
    }

    #[inline]
    pub unsafe fn construct_stub_create_deopt_pc_offset(&self) -> handles::Handle<Smi> {
        handle(self.isolate().heap_mut().construct_stub_create_deopt_pc_offset(), self.isolate())
    }

    #[inline]
    pub unsafe fn construct_stub_invoke_deopt_pc_offset(&self) -> handles::Handle<Smi> {
        handle(self.isolate().heap_mut().construct_stub_invoke_deopt_pc_offset(), self.isolate())
    }

    #[inline]
    pub unsafe fn current_microtask(&self) -> Handle_2<HeapObject> {
        handle(self.isolate().heap_mut().current_microtask(), self.isolate())
    }

    #[inline]
    pub unsafe fn deopt_pc_offset_after_adapt_shadow_stack(&self) -> handles::Handle<Smi> {
        handle(self.isolate().heap_mut().deopt_pc_offset_after_adapt_shadow_stack(), self.isolate())
    }

    #[inline]
    pub unsafe fn detached_contexts(&self) -> Handle_2<WeakArrayList> {
        handle(self.isolate().heap_mut().detached_contexts(), self.isolate())
    }

    #[inline]
    pub unsafe fn double_string_cache(&self) -> Handle_2<DoubleStringCache> {
        handle(self.isolate().heap_mut().double_string_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn empty_protected_fixed_array(&self) -> Handle_2<ProtectedFixedArray> {
        handle(self.isolate().heap_mut().empty_protected_fixed_array(), self.isolate())
    }

    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array(&self) -> Handle_2<ProtectedWeakFixedArray> {
        handle(self.isolate().heap_mut().empty_protected_weak_fixed_array(), self.isolate())
    }

    #[inline]
    pub unsafe fn empty_script(&self) -> Handle_2<Script> {
        handle(self.isolate().heap_mut().empty_script(), self.isolate())
    }

    #[inline]
    pub unsafe fn empty_trusted_byte_array(&self) -> Handle_2<TrustedByteArray> {
        handle(self.isolate().heap_mut().empty_trusted_byte_array(), self.isolate())
    }

    #[inline]
    pub unsafe fn empty_trusted_fixed_array(&self) -> Handle_2<TrustedFixedArray> {
        handle(self.isolate().heap_mut().empty_trusted_fixed_array(), self.isolate())
    }

    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array(&self) -> Handle_2<TrustedWeakFixedArray> {
        handle(self.isolate().heap_mut().empty_trusted_weak_fixed_array(), self.isolate())
    }

    #[inline]
    pub unsafe fn empty_wasm_dispatch_table(&self) -> Handle_2<WasmDispatchTable> {
        handle(self.isolate().heap_mut().empty_wasm_dispatch_table(), self.isolate())
    }

    #[inline]
    pub unsafe fn error_stack_getter_fun_template(&self) -> Handle_2<FunctionTemplateInfo> {
        handle(self.isolate().heap_mut().error_stack_getter_fun_template(), self.isolate())
    }

    #[inline]
    pub unsafe fn error_stack_setter_fun_template(&self) -> Handle_2<FunctionTemplateInfo> {
        handle(self.isolate().heap_mut().error_stack_setter_fun_template(), self.isolate())
    }

    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools(&self) -> handles::Handle<Object> {
        handle(self.isolate().heap_mut().feedback_vectors_for_profiling_tools(), self.isolate())
    }

    #[inline]
    pub unsafe fn function_length_accessor(&self) -> Handle_2<AccessorInfo> {
        handle(self.isolate().heap_mut().function_length_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn function_name_accessor(&self) -> Handle_2<AccessorInfo> {
        handle(self.isolate().heap_mut().function_name_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(&self) -> Handle_2<AccessorInfo> {
        handle(self.isolate().heap_mut().function_prototype_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn functions_marked_for_disabled_eager_inlining(&self) -> handles::Handle<Object> {
        handle(self.isolate().heap_mut().functions_marked_for_disabled_eager_inlining(), self.isolate())
    }

    #[inline]
    pub unsafe fn functions_marked_for_manual_optimization(&self) -> handles::Handle<Object> {
        handle(self.isolate().heap_mut().functions_marked_for_manual_optimization(), self.isolate())
    }

    #[inline]
    pub unsafe fn interpreter_entry_return_pc_offset(&self) -> handles::Handle<Smi> {
        handle(self.isolate().heap_mut().interpreter_entry_return_pc_offset(), self.isolate())
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().is_concat_spreadable_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn js_to_wasm_wrappers(&self) -> Handle_2<ProtectedWeakFixedArray> {
        handle(self.isolate().heap_mut().js_to_wasm_wrappers(), self.isolate())
    }

    #[inline]
    pub unsafe fn last_debugging_id(&self) -> handles::Handle<Smi> {
        handle(self.isolate().heap_mut().last_debugging_id(), self.isolate())
    }

    #[inline]
    pub unsafe fn last_script_id(&self) -> handles::Handle<Smi> {
        handle(self.isolate().heap_mut().last_script_id(), self.isolate())
    }

    #[inline]
    pub unsafe fn last_stack_trace_id(&self) -> handles::Handle<Smi> {
        handle(self.isolate().heap_mut().last_stack_trace_id(), self.isolate())
    }

    #[inline]
    pub unsafe fn lazy_closure_accessor(&self) -> Handle_2<AccessorInfo> {
        handle(self.isolate().heap_mut().lazy_closure_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn locals_block_list_cache(&self) -> Handle_2<HeapObject> {
        handle(self.isolate().heap_mut().locals_block_list_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn map_iterator_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().map_iterator_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn materialized_objects(&self) -> Handle_2<FixedArray> {
        handle(self.isolate().heap_mut().materialized_objects(), self.isolate())
    }

    #[inline]
    pub unsafe fn mega_dom_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().mega_dom_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn message_listeners(&self) -> Handle_2<ArrayList> {
        handle(self.isolate().heap_mut().message_listeners(), self.isolate())
    }

    #[inline]
    pub unsafe fn module_namespace_property_accessor(&self) -> Handle_2<AccessorInfo> {
        handle(self.isolate().heap_mut().module_namespace_property_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn next_cached_bigint_divisor(&self) -> handles::Handle<Object> {
        handle(self.isolate().heap_mut().next_cached_bigint_divisor(), self.isolate())
    }

    #[inline]
    pub unsafe fn next_template_serial_number(&self) -> handles::Handle<Smi> {
        handle(self.isolate().heap_mut().next_template_serial_number(), self.isolate())
    }

    #[inline]
    pub unsafe fn no_date_time_configuration_change_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().no_date_time_configuration_change_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn no_elements_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().no_elements_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn no_profiling_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().no_profiling_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn no_undetectable_objects_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().no_undetectable_objects_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().number_string_not_regexp_like_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().promise_all_resolve_element_closure_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().promise_all_settled_reject_element_closure_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().promise_all_settled_resolve_element_closure_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().promise_any_reject_element_closure_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().promise_capability_default_reject_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().promise_capability_default_resolve_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().promise_catch_finally_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().promise_get_capabilities_executor_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_hook_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().promise_hook_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_resolve_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().promise_resolve_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_species_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().promise_species_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_then_finally_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().promise_then_finally_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_then_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().promise_then_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().promise_thrower_finally_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().promise_value_thunk_finally_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn proxy_revoke_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().proxy_revoke_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn public_symbol_table(&self) -> Handle_2<RegisteredSymbolTable> {
        handle(self.isolate().heap_mut().public_symbol_table(), self.isolate())
    }

    #[inline]
    pub unsafe fn regexp_match_global_atom_cache(&self) -> Handle_2<FixedArray> {
        handle(self.isolate().heap_mut().regexp_match_global_atom_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn regexp_multiple_cache(&self) -> Handle_2<FixedArray> {
        handle(self.isolate().heap_mut().regexp_multiple_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn regexp_species_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().regexp_species_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn regexp_split_cache(&self) -> Handle_2<FixedArray> {
        handle(self.isolate().heap_mut().regexp_split_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn script_list(&self) -> Handle_2<WeakArrayList> {
        handle(self.isolate().heap_mut().script_list(), self.isolate())
    }

    #[inline]
    pub unsafe fn serialized_global_proxy_sizes(&self) -> Handle_2<FixedArray> {
        handle(self.isolate().heap_mut().serialized_global_proxy_sizes(), self.isolate())
    }

    #[inline]
    pub unsafe fn serialized_objects(&self) -> Handle_2<HeapObject> {
        handle(self.isolate().heap_mut().serialized_objects(), self.isolate())
    }

    #[inline]
    pub unsafe fn set_iterator_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().set_iterator_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().shadow_realm_import_value_fulfilled_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn shared_wasm_memories(&self) -> Handle_2<WeakArrayList> {
        handle(self.isolate().heap_mut().shared_wasm_memories(), self.isolate())
    }

    #[inline]
    pub unsafe fn short_string_cache(&self) -> Handle_2<FixedArray> {
        handle(self.isolate().heap_mut().short_string_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn smi_string_cache(&self) -> Handle_2<SmiStringCache> {
        handle(self.isolate().heap_mut().smi_string_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().source_text_module_execute_async_module_fulfilled_sfi(), self.isolate())
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi(&self) -> Handle_2<SharedFunctionInfo> {
        handle(self.isolate().heap_mut().source_text_module_execute_async_module_rejected_sfi(), self.isolate())
    }

    #[inline]
    pub unsafe fn string_iterator_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().string_iterator_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn string_length_accessor(&self) -> Handle_2<AccessorInfo> {
        handle(self.isolate().heap_mut().string_length_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn string_length_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().string_length_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn string_split_cache(&self) -> Handle_2<FixedArray> {
        handle(self.isolate().heap_mut().string_split_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().string_wrapper_to_primitive_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn typed_array_species_protector(&self) -> Handle_2<PropertyCell> {
        handle(self.isolate().heap_mut().typed_array_species_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn value_unavailable_accessor(&self) -> Handle_2<AccessorInfo> {
        handle(self.isolate().heap_mut().value_unavailable_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn wasm_canonical_rtts(&self) -> Handle_2<WeakFixedArray> {
        handle(self.isolate().heap_mut().wasm_canonical_rtts(), self.isolate())
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts(&self) -> Handle_2<WeakFixedArray> {
        handle(self.isolate().heap_mut().wasm_shared_canonical_rtts(), self.isolate())
    }

    #[inline]
    pub unsafe fn weak_refs_keep_during_job(&self) -> Handle_2<HeapObject> {
        handle(self.isolate().heap_mut().weak_refs_keep_during_job(), self.isolate())
    }

    #[inline]
    pub unsafe fn wrapped_function_length_accessor(&self) -> Handle_2<AccessorInfo> {
        handle(self.isolate().heap_mut().wrapped_function_length_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn wrapped_function_name_accessor(&self) -> Handle_2<AccessorInfo> {
        handle(self.isolate().heap_mut().wrapped_function_name_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_access_check_info(
        &self,
        allocation: AllocationType,
    ) -> handles::DirectHandle<AccessCheckInfo> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<AccessCheckInfo>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<AccessCheckInfo>(), witness.p()).cast::<AccessCheckInfo>();
        result.construct(witness.p());
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_aliased_arguments_entry(
        &self,
        allocation: AllocationType,
        args: Ptr<i32>,
    ) -> handles::DirectHandle<AliasedArgumentsEntry> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<AliasedArgumentsEntry>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result =
            HeapObject::operator_new(size_of::<AliasedArgumentsEntry>(), witness.p()).cast::<AliasedArgumentsEntry>();
        result.construct(witness.p(), *unwrap_allocation_arg_2(args));
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_break_point(
        &self,
        allocation: AllocationType,
        args: Ptr<i32>,
        args_2: Ptr<handles::DirectHandle<String>>,
    ) -> handles::DirectHandle<BreakPoint> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<BreakPoint>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<BreakPoint>(), witness.p()).cast::<BreakPoint>();
        result.construct(witness.p(), *unwrap_allocation_arg_2(args), unwrap_allocation_arg(*args_2));
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_break_point_info(
        &self,
        allocation: AllocationType,
        args: Ptr<i32>,
    ) -> handles::DirectHandle<BreakPointInfo> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<BreakPointInfo>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<BreakPointInfo>(), witness.p()).cast::<BreakPointInfo>();
        result.construct(witness.p(), *unwrap_allocation_arg_2(args));
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_call_site_info(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<JSAny, handles::Handle<JSAny>>>,
        args_2: Ptr<DirectHandleSmiJSFunction>,
        args_3: Ptr<DirectHandleCode>,
        args_4: Ptr<i32>,
        args_5: Ptr<i32>,
    ) -> handles::DirectHandle<CallSiteInfo> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<CallSiteInfo>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<CallSiteInfo>(), witness.p()).cast::<CallSiteInfo>();
        result.construct(
            witness.p(),
            unwrap_allocation_arg(*args),
            TaggedUnion::from_tagged_union_3(unwrap_allocation_arg::<
                _,
                _,
                TaggedUnion<Union<Smi, JSFunction>, TaggedObject>,
            >(*args_2)),
            unwrap_allocation_arg(*args_3),
            *unwrap_allocation_arg_2(args_4),
            *unwrap_allocation_arg_2(args_5),
        );
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_callable_task(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<JSReceiver>>,
        args_2: Ptr<handles::DirectHandle<NativeContext>>,
        args_3: Ptr<handles::Handle<Object>>,
    ) -> handles::DirectHandle<CallableTask> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<CallableTask>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<CallableTask>(), witness.p()).cast::<CallableTask>();
        result.construct(
            witness.p(),
            unwrap_allocation_arg(*args),
            unwrap_allocation_arg(*args_2),
            unwrap_allocation_arg_object(*args_3),
        );
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_callback_task(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<Foreign>>,
        args_2: Ptr<handles::DirectHandle<Object, handles::Handle<Object>>>,
        args_3: Ptr<handles::Handle<Object>>,
    ) -> handles::DirectHandle<CallbackTask> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<CallbackTask>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<CallbackTask>(), witness.p()).cast::<CallbackTask>();
        result.construct(
            witness.p(),
            unwrap_allocation_arg(*args),
            unwrap_allocation_arg(*args_2),
            unwrap_allocation_arg_object(*args_3),
        );
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_cell_smi(
        &self,
        allocation: AllocationType,
        args: Ptr<TaggedSmi>,
    ) -> handles::DirectHandle<Cell> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<Cell>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<Cell>(), witness.p()).cast::<Cell>();
        result.construct_with_value(witness.p(), *unwrap_allocation_arg_2(args));
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_cell_factory(&self, allocation: AllocationType) -> handles::DirectHandle<Cell> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<Cell>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<Cell>(), witness.p()).cast::<Cell>();
        result.construct(witness.p());
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_debug_script_scope_info(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<ByteArray>>,
        args_2: Ptr<handles::DirectHandle<FixedArray>>,
    ) -> handles::DirectHandle<DebugScriptScopeInfo> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<DebugScriptScopeInfo>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result =
            HeapObject::operator_new(size_of::<DebugScriptScopeInfo>(), witness.p()).cast::<DebugScriptScopeInfo>();
        result.construct(witness.p(), unwrap_allocation_arg(*args), unwrap_allocation_arg(*args_2));
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_enum_cache(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<FixedArray>>,
        args_2: Ptr<handles::DirectHandle<FixedArray>>,
    ) -> handles::DirectHandle<EnumCache> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<EnumCache>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<EnumCache>(), witness.p()).cast::<EnumCache>();
        result.construct(witness.p(), unwrap_allocation_arg(*args), unwrap_allocation_arg(*args_2));
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_error_stack_data(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<UnionStringFixedArray, handles::Handle<UnionStringFixedArray>>>,
        args_2: Ptr<handles::DirectHandle<StackTraceInfo>>,
    ) -> handles::DirectHandle<ErrorStackData> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<ErrorStackData>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<ErrorStackData>(), witness.p()).cast::<ErrorStackData>();
        result.construct(
            witness.p(),
            TaggedUnion::from_tagged_union_3(unwrap_allocation_arg::<
                _,
                _,
                TaggedUnion<UnionStringFixedArray, TaggedObject>,
            >(*args)),
            unwrap_allocation_arg(*args_2),
        );
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_feedback_cell_closure_feedback_cell_array(
        &self,
        allocation: AllocationType,
        args: Ptr<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>,
        args_2: Ptr<handles::DirectHandle<ClosureFeedbackCellArray>>,
    ) -> handles::DirectHandle<FeedbackCell> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<FeedbackCell>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<FeedbackCell>(), witness.p()).cast::<FeedbackCell>();
        result.construct_with_value(witness.p(), *unwrap_allocation_arg_2(args), unwrap_allocation_arg(*args_2));
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_feedback_cell_factory(
        &self,
        allocation: AllocationType,
        args: Ptr<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>,
    ) -> handles::DirectHandle<FeedbackCell> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<FeedbackCell>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<FeedbackCell>(), witness.p()).cast::<FeedbackCell>();
        result.construct(witness.p(), *unwrap_allocation_arg_2(args));
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_for_in_enumerator_holder(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<Map>>,
        args_2: Ptr<handles::DirectHandle<FixedArray>>,
        args_3: Ptr<TaggedSmi>,
        args_4: Ptr<TaggedSmi>,
    ) -> handles::DirectHandle<ForInEnumeratorHolder> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<ForInEnumeratorHolder>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result =
            HeapObject::operator_new(size_of::<ForInEnumeratorHolder>(), witness.p()).cast::<ForInEnumeratorHolder>();
        result.construct(
            witness.p(),
            unwrap_allocation_arg(*args),
            unwrap_allocation_arg(*args_2),
            *unwrap_allocation_arg_2(args_3),
            *unwrap_allocation_arg_2(args_4),
        );
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_promise_capability(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<JSPromise>>,
        args_2: Ptr<handles::DirectHandle<JSFunction>>,
        args_3: Ptr<handles::DirectHandle<JSFunction>>,
    ) -> handles::DirectHandle<PromiseCapability> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<PromiseCapability>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<PromiseCapability>(), witness.p()).cast::<PromiseCapability>();
        result.construct(
            witness.p(),
            TaggedUnion::from_tagged(unwrap_allocation_arg::<_, _, Tagged<JSPromise>>(*args)),
            TaggedUnion::from_tagged(unwrap_allocation_arg::<_, _, Tagged<JSFunction>>(*args_2)),
            TaggedUnion::from_tagged(unwrap_allocation_arg::<_, _, Tagged<JSFunction>>(*args_3)),
        );
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_promise_resolve_thenable_job_task(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<JSPromise>>,
        args_2: Ptr<handles::DirectHandle<JSReceiver>>,
        args_3: Ptr<handles::DirectHandle<JSReceiver>>,
        args_4: Ptr<handles::DirectHandle<Context>>,
        args_5: Ptr<handles::Handle<Object>>,
    ) -> handles::DirectHandle<PromiseResolveThenableJobTask> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<PromiseResolveThenableJobTask>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<PromiseResolveThenableJobTask>(), witness.p())
            .cast::<PromiseResolveThenableJobTask>();
        result.construct(
            witness.p(),
            unwrap_allocation_arg(*args),
            unwrap_allocation_arg(*args_2),
            unwrap_allocation_arg(*args_3),
            unwrap_allocation_arg(*args_4),
            unwrap_allocation_arg_object(*args_5),
        );
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_property_descriptor_object(
        &self,
        allocation: AllocationType,
    ) -> handles::DirectHandle<PropertyDescriptorObject> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<PropertyDescriptorObject>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<PropertyDescriptorObject>(), witness.p())
            .cast::<PropertyDescriptorObject>();
        result.construct(witness.p());
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_prototype_info(
        &self,
        allocation: AllocationType,
    ) -> handles::DirectHandle<PrototypeInfo> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<PrototypeInfo>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<PrototypeInfo>(), witness.p()).cast::<PrototypeInfo>();
        result.construct(witness.p());
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_prototype_shared_closure_info(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<ObjectBoilerplateDescription>>,
        args_2: Ptr<handles::DirectHandle<ClosureFeedbackCellArray>>,
        args_3: Ptr<handles::DirectHandle<Context>>,
    ) -> handles::DirectHandle<PrototypeSharedClosureInfo> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<PrototypeSharedClosureInfo>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<PrototypeSharedClosureInfo>(), witness.p())
            .cast::<PrototypeSharedClosureInfo>();
        result.construct(
            witness.p(),
            unwrap_allocation_arg(*args),
            unwrap_allocation_arg(*args_2),
            unwrap_allocation_arg(*args_3),
        );
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_script_script(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<Script>>,
        args_2: Ptr<handles::DirectHandle<String>>,
        args_3: Ptr<i32>,
    ) -> handles::DirectHandle<Script> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<Script>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<Script>(), witness.p()).cast::<Script>();
        result.construct_with_old_script(
            witness.p(),
            unwrap_allocation_arg(*args),
            unwrap_allocation_arg(*args_2),
            *unwrap_allocation_arg_2(args_3),
        );
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_stack_frame_info(
        &self,
        allocation: AllocationType,
        args: Ptr<DirectHandleSharedFunctionInfo>,
        args_2: Ptr<i32>,
        args_3: Ptr<handles::DirectHandle<String>>,
        args_4: Ptr<bool>,
    ) -> handles::DirectHandle<StackFrameInfo> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<StackFrameInfo>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<StackFrameInfo>(), witness.p()).cast::<StackFrameInfo>();
        result.construct(
            witness.p(),
            unwrap_allocation_arg(*args),
            *unwrap_allocation_arg_2(args_2),
            unwrap_allocation_arg(*args_3),
            *unwrap_allocation_arg_2(args_4),
        );
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_stack_trace_info(
        &self,
        allocation: AllocationType,
        args: Ptr<i32>,
        args_2: Ptr<handles::DirectHandle<FixedArray>>,
    ) -> handles::DirectHandle<StackTraceInfo> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<StackTraceInfo>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<StackTraceInfo>(), witness.p()).cast::<StackTraceInfo>();
        result.construct(witness.p(), *unwrap_allocation_arg_2(args), unwrap_allocation_arg(*args_2));
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_tuple2_relaxed_store_tag(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<Object, handles::Handle<Object>>>,
        args_2: Ptr<handles::DirectHandle<Object, handles::Handle<Object>>>,
        args_3: Ptr<RelaxedStoreTag>,
    ) -> handles::DirectHandle<Tuple2> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<Tuple2>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<Tuple2>(), witness.p()).cast::<Tuple2>();
        result.construct_with_tag(
            witness.p(),
            unwrap_allocation_arg(*args),
            unwrap_allocation_arg(*args_2),
            *unwrap_allocation_arg_2(args_3),
        );
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_tuple2_factory(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<Object, handles::Handle<Object>>>,
        args_2: Ptr<handles::DirectHandle<Object, handles::Handle<Object>>>,
    ) -> handles::DirectHandle<Tuple2> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<Tuple2>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<Tuple2>(), witness.p()).cast::<Tuple2>();
        result.construct(witness.p(), unwrap_allocation_arg(*args), unwrap_allocation_arg(*args_2));
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_wasm_exception_tag(
        &self,
        allocation: AllocationType,
        args: Ptr<i32>,
    ) -> handles::DirectHandle<WasmExceptionTag> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<WasmExceptionTag>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<WasmExceptionTag>(), witness.p()).cast::<WasmExceptionTag>();
        result.construct(witness.p(), *unwrap_allocation_arg_2(args));
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_wasm_func_ref(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<WasmInternalFunction>>,
        args_2: Ptr<handles::DirectHandle<Map>>,
    ) -> handles::DirectHandle<WasmFuncRef> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<WasmFuncRef>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result = HeapObject::operator_new(size_of::<WasmFuncRef>(), witness.p()).cast::<WasmFuncRef>();
        result.construct(witness.p(), unwrap_allocation_arg(*args), unwrap_allocation_arg(*args_2));
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn make_with_allocation_wasm_internal_function(
        &self,
        allocation: AllocationType,
        args: Ptr<Ptr<isolate::Isolate>>,
        args_2: Ptr<DirectHandleWasmTrustedInstanceData>,
        args_3: Ptr<i32>,
        args_4: Ptr<WasmCodePointer>,
        args_5: Ptr<Ptr<CanonicalSig>>,
    ) -> handles::DirectHandle<WasmInternalFunction> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<WasmInternalFunction>() as i32, allocation, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let result =
            HeapObject::operator_new(size_of::<WasmInternalFunction>(), witness.p()).cast::<WasmInternalFunction>();
        result.construct(
            witness.p(),
            *unwrap_allocation_arg_2(args),
            unwrap_allocation_arg(*args_2),
            *unwrap_allocation_arg_2(args_3),
            *unwrap_allocation_arg_2(args_4),
            *unwrap_allocation_arg_2(args_5),
        );
        direct_handle_ptr(result, self.isolate())
    }

    #[inline]
    pub unsafe fn new_uninitialized_heap_number(&self) -> Handle_2<UninitializedHeapNumber> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<UninitializedHeapNumber>() as i32, AllocationType::Young, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let p = HeapObject::operator_new(size_of::<UninitializedHeapNumber>(), witness.p())
            .cast::<UninitializedHeapNumber>();
        p.construct(witness.p());
        handle_ptr(p, self.isolate())
    }

    /// Numbers (e.g. literals) are allocated in old space by the parser.
    /// The return value may be a smi or a heap number.
    #[inline]
    pub unsafe fn new_number_old(&self, value: f64) -> handles::Handle<Number> {
        // Materialize as a SMI if possible.
        let mut int_value: i32 = 0;
        if double_to_smi_integer(value, int_value.p()) {
            return handles::Handle::from_handle_smi(handle(Smi::from_int(int_value), self.isolate()));
        }
        handles::Handle::from_handle(self.new_heap_number_old(value))
    }

    #[inline]
    pub unsafe fn new_number_young(&self, value: f64) -> handles::Handle<Number> {
        // Materialize as a SMI if possible.
        let mut int_value: i32 = 0;
        if double_to_smi_integer(value, int_value.p()) {
            return handles::Handle::from_handle_smi(handle(Smi::from_int(int_value), self.isolate()));
        }
        handles::Handle::from_handle(self.new_heap_number_young(value))
    }

    #[inline]
    pub unsafe fn new_number_from_int(&self, value: i32) -> handles::Handle<Number> {
        if Smi::is_valid(value) {
            return handles::Handle::from_handle_smi(handle(Smi::from_int(value), self.isolate()));
        }
        // Bypass new_number to avoid various redundant checks.
        handles::Handle::from_handle(self.new_heap_number_young(fast_i2_d(value)))
    }

    #[inline]
    pub unsafe fn new_number_from_uint_old(&self, value: u32) -> handles::Handle<Number> {
        let int32v = value as i32;
        if int32v >= 0 && Smi::is_valid(int32v) {
            return handles::Handle::from_handle_smi(handle(Smi::from_int(int32v), self.isolate()));
        }
        handles::Handle::from_handle(self.new_heap_number_old(fast_ui2_d(value)))
    }

    #[inline]
    pub unsafe fn new_number_from_uint_young(&self, value: u32) -> handles::Handle<Number> {
        let int32v = value as i32;
        if int32v >= 0 && Smi::is_valid(int32v) {
            return handles::Handle::from_handle_smi(handle(Smi::from_int(int32v), self.isolate()));
        }
        handles::Handle::from_handle(self.new_heap_number_young(fast_ui2_d(value)))
    }

    #[inline]
    pub unsafe fn new_number_from_size(&self, value: usize) -> handles::DirectHandle<Number, handles::Handle<Number>> {
        // We can't use Smi::is_valid() here because that operates on a signed
        // intptr_t, and casting from size_t could create a bogus sign bit.
        if value <= Smi::MAX_VALUE as usize {
            return handles::DirectHandle::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_intptr(value as isize),
                self.isolate(),
            ));
        }
        handles::DirectHandle::from_handle_heap_number(self.new_heap_number_young(value as f64))
    }

    #[inline]
    pub unsafe fn new_number_from_int64(&self, value: isize) -> handles::DirectHandle<Number, handles::Handle<Number>> {
        if value <= i32::MAX as isize && value >= i32::MIN as isize && Smi::is_valid(value as i32) {
            return handles::DirectHandle::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(value as i32),
                self.isolate(),
            ));
        }
        handles::DirectHandle::from_handle_heap_number(self.new_heap_number_young(value as f64))
    }

    #[inline]
    pub unsafe fn new_heap_number_old(&self, value: f64) -> Handle_2<HeapNumber> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<HeapNumber>() as i32, AllocationType::Old, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        rt::scoped!(
            OptionalSharedObjectConditionalSafePublishGuard,
            publish_guard = OptionalSharedObjectConditionalSafePublishGuard::new()
        );
        let p = HeapObject::operator_new(size_of::<HeapNumber>(), witness.p()).cast::<HeapNumber>();
        p.construct(witness.p(), value);
        handle_ptr(p, self.isolate())
    }

    #[inline]
    pub unsafe fn new_heap_number_shared_old(&self, value: f64) -> Handle_2<HeapNumber> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<HeapNumber>() as i32, AllocationType::SharedOld, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        rt::scoped!(
            OptionalSharedObjectConditionalSafePublishGuard,
            publish_guard = OptionalSharedObjectConditionalSafePublishGuard::new()
        );
        publish_guard.emplace(Ptr::to(&mut witness.object()), Ptr::to(&mut AllocationType::SharedOld));
        let p = HeapObject::operator_new(size_of::<HeapNumber>(), witness.p()).cast::<HeapNumber>();
        p.construct(witness.p(), value);
        handle_ptr(p, self.isolate())
    }

    #[inline]
    pub unsafe fn new_heap_number_young(&self, value: f64) -> Handle_2<HeapNumber> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<HeapNumber>() as i32, AllocationType::Young, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        rt::scoped!(
            OptionalSharedObjectConditionalSafePublishGuard,
            publish_guard = OptionalSharedObjectConditionalSafePublishGuard::new()
        );
        let p = HeapObject::operator_new(size_of::<HeapNumber>(), witness.p()).cast::<HeapNumber>();
        p.construct(witness.p(), value);
        handle_ptr(p, self.isolate())
    }

    /// Create an empty AccessorPair in old space.
    pub unsafe fn new_accessor_pair(&self) -> Handle_2<AccessorPair> {
        indirect_handle_with_isolate(
            self.make_2::<AccessorPair, { AllocationType::Old as u8 }, isolate::Isolate>(),
            self.isolate(),
        )
    }

    pub unsafe fn new_code(&self, options: Ptr<NewCodeOptions>) -> Handle_2<Code> {
        let wrapper = self.new_code_wrapper::<isolate::Isolate>();
        let map = Tagged::from_tagged_read_only(self.read_only_roots().code_map());
        let size = map.instance_size();
        let code = trusted_cast::<Code, HeapObject, _, Tagged<Code>>(self.allocate_raw_with_immortal_map(
            size,
            AllocationType::Trusted,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        ));
        // Allocates the Code object's self-indirect pointer in the Trusted Pointer
        // Table (TPT) in an unpublished state. Due to the split initialization of
        // Code and InstructionStream, publication is deferred to
        // InstructionStream::finalize() (if a stream exists) once cross-object
        // invariants (such as instruction_start) are established.
        code.init_dont_publish(self.isolate());
        code.initialize_flags(options.kind, options.is_context_specialized, options.is_turbofanned);
        code.set_builtin_id(options.builtin);
        code.set_instruction_size(options.instruction_size);
        code.set_metadata_size(options.metadata_size);
        code.set_inlined_bytecode_size(options.inlined_bytecode_size);
        code.set_osr_offset(options.osr_offset);
        rt::check!(
            !options.deoptimization_data.is_null() || options.osr_offset.is_none(),
            v8_fatal,
            c"options.deoptimization_data.is_null() implies options.osr_offset.IsNone()"
        );
        code.set_handler_table_offset(options.handler_table_offset);
        code.set_constant_pool_offset(options.constant_pool_offset);
        code.set_code_comments_offset(options.code_comments_offset);
        code.set_jump_table_info_offset(options.jump_table_info_offset);
        code.set_unwinding_info_offset(options.unwinding_info_offset);
        code.set_parameter_count(options.parameter_count);
        code.set_js_dispatch_handle(NULL_JS_DISPATCH_HANDLE);
        // Set bytecode/interpreter data or deoptimization data.
        if code_kind_uses_bytecode_or_interpreter_data(options.kind) {
            // DCHECK(options.deoptimization_data.is_null());
            let data = options.bytecode_or_interpreter_data.to_handle_checked_2().deref_2();
            // DCHECK(is_bytecode_array(data) || is_interpreter_data(data));
            code.set_bytecode_or_interpreter_data(data, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else if code_kind_uses_deoptimization_data(options.kind) {
            // DCHECK(options.bytecode_or_interpreter_data.is_null());
            code.set_deoptimization_data(
                options.deoptimization_data.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            // DCHECK(options.deoptimization_data.is_null());
            // DCHECK(options.bytecode_or_interpreter_data.is_null());
            code.clear_deoptimization_data_and_interpreter_data();
        }
        // Set bytecode offset table or source position table.
        if code_kind_uses_bytecode_offset_table(options.kind) {
            // DCHECK(options.source_position_table.is_null());
            code.set_bytecode_offset_table(
                options.bytecode_offset_table.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else if code_kind_may_lack_source_position_table(options.kind) {
            // DCHECK(options.bytecode_offset_table.is_null());
            let mut table = Handle_2::<TrustedByteArray>::new();
            if options.source_position_table.to_handle(table.p()) {
                code.set_source_position_table(table.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            } else {
                code.clear_source_position_table_and_bytecode_offset_table();
            }
        } else {
            // DCHECK(options.bytecode_offset_table.is_null());
            code.set_source_position_table(
                options.source_position_table.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // Set instruction stream and entrypoint.
        let mut istream = Handle_2::<InstructionStream>::new();
        if options.instruction_stream.to_handle(istream.p()) {
            // DCHECK_EQ(options.instruction_start, NULL_ADDRESS);
            // This avoids setting the instruction stream start which would publish the
            // object. See `InstructionStream::finalize()` for the actual finalization
            // sequence.
            code.set_raw_instruction_stream(
                TaggedObject::from_tagged_impl(istream.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            code.set_instruction_start(IsolateForSandbox::from_isolate(self.isolate()), NULL_ADDRESS);
        } else {
            // DCHECK_NE(options.instruction_start, NULL_ADDRESS);
            code.set_raw_instruction_stream(
                TaggedObject::from_tagged_impl(Smi::zero().base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            code.set_instruction_start_for_off_heap_builtin(
                IsolateForSandbox::from_isolate(self.isolate()),
                options.instruction_start,
            );
            code.publish(self.isolate());
            wrapper.set_code(code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        code.set_wrapper(wrapper.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        code.clear_padding();
        handle(code, self.isolate())
    }

    /// Allocates a fixed array initialized with undefined values.
    pub unsafe fn new_fixed_array(
        &self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_2<FixedArray> {
        FixedArray::make_isolate(self.isolate(), length, allocation, hint)
    }

    /// Allocates a trusted fixed array in trusted space, initialized with zeros.
    pub unsafe fn new_trusted_fixed_array(
        &self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_2<TrustedFixedArray> {
        // DCHECK(allocation == AllocationType::Trusted || allocation == AllocationType::SharedTrusted);
        // TODO(saelo): Move this check to TrustedFixedArray::New once we have a RO
        // trusted space.
        if length == 0 {
            return self.empty_trusted_fixed_array();
        }
        TrustedFixedArray::make(self.isolate(), length, allocation)
    }

    /// Allocates a protected fixed array in trusted space, initialized with zeros.
    pub unsafe fn new_protected_fixed_array(&self, length: u32) -> Handle_2<ProtectedFixedArray> {
        if length == 0 {
            return self.empty_protected_fixed_array();
        }
        ProtectedFixedArray::make(self.isolate(), length)
    }

    /// Allocate a new fixed array with non-existing entries (the hole).
    pub unsafe fn new_fixed_array_with_holes(&self, length: u32, allocation: AllocationType) -> Handle_2<FixedArray> {
        if length == 0 {
            return self.impl_().empty_fixed_array();
        }
        self.new_fixed_array_with_filler::<isolate::Isolate>(
            handles::DirectHandle::from_handle(self.fixed_array_map()),
            length,
            handles::DirectHandle::from_handle_the_hole(self.the_hole_value()),
            allocation,
        )
    }

    /// Allocate a new uninitialized fixed double array.
    /// The function returns a pre-allocated empty fixed array for length = 0,
    /// so the return type must be the general fixed array class.
    pub unsafe fn new_fixed_double_array(&self, length: u32, allocation: AllocationType) -> Handle_2<FixedArrayBase> {
        FixedDoubleArray::make_isolate(self.isolate(), length, allocation)
    }

    /// Allocates a fixed array which may contain in-place weak references. The
    /// array is initialized with undefined values
    /// The function returns a pre-allocated empty weak fixed array for length = 0.
    pub unsafe fn new_weak_fixed_array(&self, length: u32, allocation: AllocationType) -> Handle_2<WeakFixedArray> {
        WeakFixedArray::make_isolate(self.isolate(), length, allocation, MaybeDirectHandle::new())
    }

    /// The function returns a pre-allocated empty byte array for length = 0.
    pub unsafe fn new_byte_array(
        &self,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_2<ByteArray> {
        ByteArray::make_isolate(self.isolate(), length, allocation, alignment)
    }

    /// Allocates a trusted byte array in trusted space, initialized with zeros.
    pub unsafe fn new_trusted_byte_array(
        &self,
        length: u32,
        allocation_type: AllocationType,
    ) -> Handle_2<TrustedByteArray> {
        if length == 0 {
            return self.empty_trusted_byte_array();
        }
        TrustedByteArray::make(self.isolate(), length, allocation_type)
    }

    pub unsafe fn new_deoptimization_literal_array(
        &self,
        length: u32,
    ) -> handles::DirectHandle<DeoptimizationLiteralArray> {
        handles::DirectHandle::from_handle(trusted_cast::<
            DeoptimizationLiteralArray,
            TrustedWeakFixedArray,
            _,
            Handle_2<DeoptimizationLiteralArray>,
        >(self.new_trusted_weak_fixed_array::<isolate::Isolate>(length)))
    }

    pub unsafe fn new_script(
        &self,
        source: DirectHandleString,
        script_event_type: ScriptEventType,
    ) -> Handle_2<Script> {
        self.new_script_with_id(source, self.isolate().get_next_script_id(), script_event_type)
    }

    pub unsafe fn new_script_with_id(
        &self,
        mut source: DirectHandleString,
        mut script_id: i32,
        script_event_type: ScriptEventType,
    ) -> Handle_2<Script> {
        // DCHECK(IsString(*source) || IsUndefined(*source));
        // Create and initialize script object.
        let script = indirect_handle_with_isolate(
            self.make::<Script, { AllocationType::Old as u8 }, Ptr<DirectHandleString>, _, _, i32, isolate::Isolate>(
                source.p(),
                script_id.p(),
            ),
            self.isolate(),
        );
        self.impl_().process_new_script(handles::DirectHandle::from_handle(script), script_event_type);
        script
    }

    /// Create a copy of a given SharedFunctionInfo for use as a placeholder in
    /// off-thread compilation
    pub unsafe fn clone_shared_function_info(
        &self,
        mut other: handles::DirectHandle<SharedFunctionInfo>,
    ) -> Handle_2<SharedFunctionInfo> {
        indirect_handle_with_isolate(self.make::<SharedFunctionInfo, { AllocationType::Old as u8 }, Ptr<handles::DirectHandle<SharedFunctionInfo>>, _, _, isolate::Isolate, ()>(other.p(), Ptr::to(&mut self.isolate())), self.isolate())
    }

    pub unsafe fn new_regexp_data_wrapper(&self) -> handles::DirectHandle<RegExpDataWrapper> {
        self.make_2::<RegExpDataWrapper, { AllocationType::Old as u8 }, isolate::Isolate>()
    }

    pub unsafe fn new_raw_string_with_map_seq_one_byte_string(
        &self,
        length: u32,
        map: Tagged<Map>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle<SeqOneByteString> {
        // DCHECK(SeqStringT::IsCompatibleMap(map, read_only_roots()));
        // DCHECK_IMPLIES(!StringShape(map).is_shared(), RefineAllocationTypeForInPlaceInternalizableString(allocation,
        //     map) == allocation);
        if length > String::MAX_LENGTH {
            throw_new_error!(self.isolate(), new_invalid_string_length_error());
        }
        // DCHECK_GT(length, 0);  // Use Factory::empty_string() instead.
        let size = SeqOneByteString::size_for(length as i32);
        // DCHECK_GE(ObjectTraits<SeqStringT>::MAX_SIZE, size);
        let string = cast::<SeqOneByteString, HeapObject, _, Tagged<SeqOneByteString>>(
            self.allocate_raw_with_immortal_map(size, allocation, map, AllocationAlignment::TaggedAligned, hint),
        );
        string.clear_padding_destructively(length);
        string.set_length(length);
        string.set_raw_hash_field(Name::EMPTY_HASH_FIELD as u32);
        // DCHECK_EQ(size, string->Size());
        MaybeHandle::from_handle(handle::<_, Handle_2<SeqOneByteString>>(string, self.isolate()))
    }

    pub unsafe fn new_raw_string_with_map_seq_two_byte_string(
        &self,
        length: u32,
        map: Tagged<Map>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle<SeqTwoByteString> {
        // DCHECK(SeqStringT::IsCompatibleMap(map, read_only_roots()));
        // DCHECK_IMPLIES(!StringShape(map).is_shared(), RefineAllocationTypeForInPlaceInternalizableString(allocation,
        //     map) == allocation);
        if length > String::MAX_LENGTH {
            throw_new_error!(self.isolate(), new_invalid_string_length_error());
        }
        // DCHECK_GT(length, 0);  // Use Factory::empty_string() instead.
        let size = SeqTwoByteString::size_for(length as i32);
        // DCHECK_GE(ObjectTraits<SeqStringT>::MAX_SIZE, size);
        let string = cast::<SeqTwoByteString, HeapObject, _, Tagged<SeqTwoByteString>>(
            self.allocate_raw_with_immortal_map(size, allocation, map, AllocationAlignment::TaggedAligned, hint),
        );
        string.clear_padding_destructively(length);
        string.set_length(length);
        string.set_raw_hash_field(Name::EMPTY_HASH_FIELD as u32);
        // DCHECK_EQ(size, string->Size());
        MaybeHandle::from_handle(handle::<_, Handle_2<SeqTwoByteString>>(string, self.isolate()))
    }

    /// Create a new cons string object which consists of a pair of strings.
    pub unsafe fn new_cons_string_left_direct_handle(
        &self,
        mut left: handles::DirectHandle<String>,
        mut right: handles::DirectHandle<String>,
        allocation: AllocationType,
    ) -> MaybeDirectHandle<String> {
        // We check if the string is thin using an acquire load. This guarantees that
        // if it is thin, reading actual() is safe. The string might still
        // concurrently turn thin right after we've checked, but that's fine - we'll
        // just put ThinStrings into a ConsString, which is slightly inefficient, but
        // nothing will go wrong.
        if is_thin_string_heap_object_with_acquire_load_tag(left.deref().base, ACQUIRE_LOAD) {
            left = <handles::DirectHandle<String>>::with_object(
                <Tagged<String>>::from_tagged(cast::<ThinString, String, _, Tagged<ThinString>>(left.deref()).actual()),
                self.isolate(),
            );
        }
        if is_thin_string_heap_object_with_acquire_load_tag(right.deref().base, ACQUIRE_LOAD) {
            right = <handles::DirectHandle<String>>::with_object(
                <Tagged<String>>::from_tagged(
                    cast::<ThinString, String, _, Tagged<ThinString>>(right.deref()).actual(),
                ),
                self.isolate(),
            );
        }
        let left_length = left.length();
        if left_length == 0 {
            return MaybeDirectHandle::from_direct_handle(right);
        }
        let right_length = right.length();
        if right_length == 0 {
            return MaybeDirectHandle::from_direct_handle(left);
        }
        let length = left_length.wrapping_add(right_length);
        if length == 2 {
            let c1 = left.get_with_isolate(0, self.isolate());
            let c2 = right.get_with_isolate(0, self.isolate());
            return MaybeDirectHandle::from_handle::<String, _>(self.make_or_find_two_character_string(c1, c2));
        }
        // Make sure that an out of memory exception is thrown if the length
        // of the new cons string is too large.
        if length > String::MAX_LENGTH || length < 0 {
            throw_new_error_2!(self.isolate(), new_invalid_string_length_error());
        }
        let left_is_one_byte = left.is_one_byte_representation();
        let right_is_one_byte = right.is_one_byte_representation();
        let is_one_byte = left_is_one_byte && right_is_one_byte;
        // If the resulting string is small make a flat string.
        if length < ConsString::MIN_LENGTH {
            // Note that neither of the two inputs can be a slice because:
            // DCHECK(left->is_flat());
            // DCHECK(right->is_flat());
            // This branch doesn't handle ThinStrings correctly. But Maglev or Turbofan
            // background compilation will never end up here, because they only call
            // into this function with sufficiently long strings (see static_assert in
            // ConcatenateStrings).
            // DCHECK(!is_thin_string(*left));
            // DCHECK(!is_thin_string(*right));
            if is_one_byte {
                let result = <handles::DirectHandle<SeqOneByteString>>::from_handle(
                    self.new_raw_one_byte_string(length, allocation, AllocationHint::new()).to_handle_checked(),
                );
                let no_gc = DisallowGarbageCollection::new();
                rt::scoped!(
                    SharedStringAccessGuardIfNeeded,
                    access_guard = SharedStringAccessGuardIfNeeded::with_isolate(self.isolate())
                );
                let dest = result.get_chars_with_access_guard(no_gc, access_guard.p());
                // Copy left part.
                let src = left.get_direct_string_chars::<u8>(no_gc.p(), access_guard.p());
                copy_chars_u8_u8(dest.raw(), src.raw(), left_length as usize);
                // Copy right part.
                let src = right.get_direct_string_chars::<u8>(no_gc.p(), access_guard.p());
                copy_chars_u8_u8(dest.offset(left_length as isize).raw(), src.raw(), right_length as usize);
                return MaybeDirectHandle::from_direct_handle_seq_one_byte_string(result);
            }
            let result = <handles::DirectHandle<SeqTwoByteString>>::from_handle(
                self.new_raw_two_byte_string(length, allocation, AllocationHint::new()).to_handle_checked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            rt::scoped!(
                SharedStringAccessGuardIfNeeded,
                access_guard = SharedStringAccessGuardIfNeeded::with_isolate(self.isolate())
            );
            let sink = result.get_chars_with_access_guard(no_gc, access_guard.p());
            String::write_to_flat_with_access_guard(left.deref(), sink, 0, left.length(), access_guard.p());
            String::write_to_flat_with_access_guard(
                right.deref(),
                sink.offset(left.length() as isize),
                0,
                right.length(),
                access_guard.p(),
            );
            return MaybeDirectHandle::from_direct_handle_seq_two_byte_string(result);
        }
        MaybeDirectHandle::from_handle::<String, _>(self.new_cons_string_string_2::<isolate::Isolate>(
            left,
            right,
            length as i32,
            is_one_byte,
            allocation,
        ))
    }

    pub unsafe fn new_cons_string_left_handle(
        &self,
        mut left: Handle_2<String>,
        mut right: Handle_2<String>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        // We check if the string is thin using an acquire load. This guarantees that
        // if it is thin, reading actual() is safe. The string might still
        // concurrently turn thin right after we've checked, but that's fine - we'll
        // just put ThinStrings into a ConsString, which is slightly inefficient, but
        // nothing will go wrong.
        if is_thin_string_heap_object_with_acquire_load_tag(left.deref().base, ACQUIRE_LOAD) {
            left = Handle_2::with_object(
                <Tagged<String>>::from_tagged(cast::<ThinString, String, _, Tagged<ThinString>>(left.deref()).actual()),
                self.isolate(),
            );
        }
        if is_thin_string_heap_object_with_acquire_load_tag(right.deref().base, ACQUIRE_LOAD) {
            right = Handle_2::with_object(
                <Tagged<String>>::from_tagged(
                    cast::<ThinString, String, _, Tagged<ThinString>>(right.deref()).actual(),
                ),
                self.isolate(),
            );
        }
        let left_length = left.length();
        if left_length == 0 {
            return MaybeHandle::from_handle(right);
        }
        let right_length = right.length();
        if right_length == 0 {
            return MaybeHandle::from_handle(left);
        }
        let length = left_length.wrapping_add(right_length);
        if length == 2 {
            let c1 = left.get_with_isolate(0, self.isolate());
            let c2 = right.get_with_isolate(0, self.isolate());
            return MaybeHandle::from_handle(self.make_or_find_two_character_string(c1, c2));
        }
        // Make sure that an out of memory exception is thrown if the length
        // of the new cons string is too large.
        if length > String::MAX_LENGTH || length < 0 {
            throw_new_error!(self.isolate(), new_invalid_string_length_error());
        }
        let left_is_one_byte = left.is_one_byte_representation();
        let right_is_one_byte = right.is_one_byte_representation();
        let is_one_byte = left_is_one_byte && right_is_one_byte;
        // If the resulting string is small make a flat string.
        if length < ConsString::MIN_LENGTH {
            // Note that neither of the two inputs can be a slice because:
            // DCHECK(left->is_flat());
            // DCHECK(right->is_flat());
            // This branch doesn't handle ThinStrings correctly. But Maglev or Turbofan
            // background compilation will never end up here, because they only call
            // into this function with sufficiently long strings (see static_assert in
            // ConcatenateStrings).
            // DCHECK(!is_thin_string(*left));
            // DCHECK(!is_thin_string(*right));
            if is_one_byte {
                let result =
                    self.new_raw_one_byte_string(length, allocation, AllocationHint::new()).to_handle_checked();
                let no_gc = DisallowGarbageCollection::new();
                rt::scoped!(
                    SharedStringAccessGuardIfNeeded,
                    access_guard = SharedStringAccessGuardIfNeeded::with_isolate(self.isolate())
                );
                let dest = result.get_chars_with_access_guard(no_gc, access_guard.p());
                // Copy left part.
                let src = left.get_direct_string_chars::<u8>(no_gc.p(), access_guard.p());
                copy_chars_u8_u8(dest.raw(), src.raw(), left_length as usize);
                // Copy right part.
                let src = right.get_direct_string_chars::<u8>(no_gc.p(), access_guard.p());
                copy_chars_u8_u8(dest.offset(left_length as isize).raw(), src.raw(), right_length as usize);
                return MaybeHandle::from_handle(result);
            }
            let result = self.new_raw_two_byte_string(length, allocation, AllocationHint::new()).to_handle_checked();
            let no_gc = DisallowGarbageCollection::new();
            rt::scoped!(
                SharedStringAccessGuardIfNeeded,
                access_guard = SharedStringAccessGuardIfNeeded::with_isolate(self.isolate())
            );
            let sink = result.get_chars_with_access_guard(no_gc, access_guard.p());
            String::write_to_flat_with_access_guard(left.deref(), sink, 0, left.length(), access_guard.p());
            String::write_to_flat_with_access_guard(
                right.deref(),
                sink.offset(left.length() as isize),
                0,
                right.length(),
                access_guard.p(),
            );
            return MaybeHandle::from_handle(result);
        }
        MaybeHandle::from_handle(self.new_cons_string_string_2::<isolate::Isolate>(
            handles::DirectHandle::from_handle(left),
            handles::DirectHandle::from_handle(right),
            length as i32,
            is_one_byte,
            allocation,
        ))
    }

    /// Creates a single character string where the character has given code.
    /// A cache is used for Latin1 codes.
    pub unsafe fn lookup_single_character_string_from_code(&self, code: u16) -> Handle_2<String> {
        if code as i32 <= String::MAX_ONE_BYTE_CHAR_CODE {
            return cast::<String, Object, _, _>(
                self.isolate().root_handle(RootsTable::single_character_string_index(code as i32)),
            );
        }
        let mut buffer: [u16; 1] = [code];
        Handle_2::from_handle(self.internalize_string_u16(Vector::with_data(buffer.p().cast(), 1)))
    }

    pub unsafe fn new_string_from_one_byte(
        &self,
        string: Vector<u8>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        // DCHECK_NE(allocation, AllocationType::ReadOnly);
        let length = string.size();
        if length == 0 {
            return MaybeHandle::from_handle(self.empty_string());
        }
        if length == 1 {
            return MaybeHandle::from_handle(self.lookup_single_character_string_from_code(*string.index(0) as u16));
        }
        if length > String::MAX_LENGTH as usize {
            throw_new_error!(self.isolate(), new_invalid_string_length_error());
        }
        let length_uint32 = length as u32;
        let mut result = Handle_2::<SeqOneByteString>::new();
        assign_return_on_exception_3!(
            result.p(),
            self.new_raw_one_byte_string(length_uint32, allocation, AllocationHint::new())
        );
        let no_gc = DisallowGarbageCollection::new();
        // Copy the characters into the new object.
        // SharedStringAccessGuardIfNeeded is not_needed because {result} is freshly
        // allocated and hasn't escaped the factory yet, so it can't be concurrently
        // accessed.
        {
            let object =
                cast::<SeqOneByteString, SeqOneByteString, _, Tagged<SeqOneByteString>>(result.deref()).arrow();
            rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
            copy_chars_u8_u8(object.get_chars_with_access_guard(no_gc, t).raw(), string.begin().raw(), length);
        }
        MaybeHandle::from_handle(result)
    }

    pub unsafe fn double_to_string(&self, value: f64, canonicalize: bool, mode: NumberCacheMode) -> Handle_2<String> {
        if canonicalize {
            // Try to canonicalize doubles.
            let mut smi_value: i32 = 0;
            if double_to_smi_integer(value, smi_value.p()) {
                return self.smi_to_string(Smi::from_int(smi_value), mode);
            }
        }
        // LocalFactory does not have access to number string cache, only
        // main thread Factory does (since it's a mutable root).
        let mut entry = InternalIndex::not_found();
        let mut value_bits: usize = 0;
        if !matches!(mode, NumberCacheMode::Ignore) {
            value_bits = bit_cast::<usize, _>(value.p());
            entry = DoubleStringCache::get_entry_for_isolate(self.isolate(), value_bits);
        }
        if matches!(mode, NumberCacheMode::Both) {
            let cached = DoubleStringCache::get(self.isolate(), entry, value_bits);
            if !is_undefined_object(cached.deref_object()) {
                return cast::<String, Object, _, _>(cached);
            }
        }
        let result: Handle_2<String> = if value == 0.0 {
            Handle_2::<String>::from_handle(self.zero_string())
        } else if isnan_f64(value) {
            Handle_2::<String>::from_handle(self.nan_string())
        } else {
            rt::local!(arr, [i8; NUMBER_TO_STRING_BUFFER_SIZE as usize]);
            let buffer = Vector::<i8>::with_data(arr.cast(), rt::len(arr));
            let string = double_to_string_view(value, buffer);
            string_view_to_string(self.p(), string, mode)
        };
        if !matches!(mode, NumberCacheMode::Ignore) {
            DoubleStringCache::set(self.isolate(), entry, value_bits, handles::DirectHandle::from_handle(result));
        }
        result
    }

    #[inline]
    pub unsafe fn smi_to_string(&self, number: TaggedSmi, mode: NumberCacheMode) -> Handle_2<String> {
        // LINT.IfChange(CheckPreallocatedNumberStrings)
        // DCHECK_EQ(PREALLOCATED_NUMBER_STRING_TABLE_SIZE, preallocated_number_string_table()->ulength().value());
        let index = number.value();
        if (index as u32) < PREALLOCATED_NUMBER_STRING_TABLE_SIZE {
            return handle(
                cast::<String, Object, _, Tagged<String>>(self.preallocated_number_string_table().get(index as u32)),
                self.isolate(),
            );
        }
        // LINT.ThenChange(/src/codegen/code-stub-assembler.cc:CheckPreallocatedNumberStrings)

        // LocalFactory does not have access to the number_string_cache, only
        // main thread Factory does (since it's a mutable root).
        let mut entry = InternalIndex::not_found();
        if !matches!(mode, NumberCacheMode::Ignore) {
            entry = SmiStringCache::get_entry_for_isolate(self.isolate(), number);
        }
        if matches!(mode, NumberCacheMode::Both) {
            let cached = SmiStringCache::get(self.isolate(), entry, number);
            if !is_undefined_object(cached.deref_object()) {
                return cast::<String, Object, _, _>(cached);
            }
        }
        let result: Handle_2<String> = {
            rt::local!(arr, [i8; NUMBER_TO_STRING_BUFFER_SIZE as usize]);
            let buffer = Vector::<i8>::with_data(arr.cast(), rt::len(arr));
            let string = int_to_string_view(number.value(), buffer);
            string_view_to_string(self.p(), string, mode)
        };
        if !matches!(mode, NumberCacheMode::Ignore) {
            SmiStringCache::set(self.isolate(), entry, number, handles::DirectHandle::from_handle(result));
        }
        // Compute the hash here (rather than letting the caller take care of it) so
        // that the "cache hit" case above doesn't have to bother with it.
        let raw = result.deref();
        if raw.raw_hash_field() == Name::EMPTY_HASH_FIELD as u32 && number.value() >= 0 {
            let raw_hash_field = StringHasher::make_array_index_hash_with_seed(
                number.value() as u32,
                raw.length(),
                HashSeed::from_read_only_roots(self.read_only_roots()),
            );
            raw.set_raw_hash_field(raw_hash_field);
        }
        result
    }

    pub unsafe fn new_shared_function_info(&self, allocation: AllocationType) -> Handle_2<SharedFunctionInfo> {
        indirect_handle_with_isolate(
            self.make_with_allocation_shared_function_info_u32::<isolate::Isolate>(
                allocation,
                Ptr::to(&mut self.isolate().get_and_inc_next_unique_sfi_id()),
            ),
            self.isolate(),
        )
    }

    pub unsafe fn allocate_raw_one_byte_internalized_string(
        &self,
        length: i32,
        raw_hash_field: u32,
    ) -> Handle_2<SeqOneByteString> {
        let _cmp = cmp_ge_impl_u32(String::MAX_LENGTH, length);
        rt::check!(_cmp, v8_fatal, c"String::kMaxLength >= length");
        // The canonical empty_string is the only zero-length string we allow.
        // DCHECK_IMPLIES(length == 0, !impl()->empty_string_root_is_initialized());
        let map = Tagged::from_tagged_read_only(self.read_only_roots().internalized_one_byte_string_map());
        let size = SeqOneByteString::size_for(length);
        // TODO(jgruber): Can we promote these in ReadOnlyPromotion instead? There
        // must've been a reason we didn't do so initially, but it may no longer
        // apply.
        let can_alloc_in_ro_space =
            self.impl_().can_allocate_in_read_only_space() && size <= MAX_REGULAR_HEAP_OBJECT_SIZE;
        let allocation = self.refine_allocation_type_for_in_place_internalizable_string(
            if can_alloc_in_ro_space { AllocationType::ReadOnly } else { AllocationType::Old },
            map,
        );
        let result = self.allocate_raw_with_immortal_map(
            size,
            allocation,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let answer = cast::<SeqOneByteString, HeapObject, _, Tagged<SeqOneByteString>>(result);
        answer.clear_padding_destructively(length as u32);
        answer.set_length(length as u32);
        answer.set_raw_hash_field(raw_hash_field);
        // DCHECK_EQ(size, answer->Size());
        handle(answer, self.isolate())
    }

    pub unsafe fn allocate_raw_two_byte_internalized_string(
        &self,
        length: i32,
        raw_hash_field: u32,
    ) -> Handle_2<SeqTwoByteString> {
        let _cmp = cmp_ge_impl_u32(String::MAX_LENGTH, length);
        rt::check!(_cmp, v8_fatal, c"String::kMaxLength >= length");
        // DCHECK_NE(0, length);  // Use Heap::empty_string() instead.
        let map = Tagged::from_tagged_read_only(self.read_only_roots().internalized_two_byte_string_map());
        let size = SeqTwoByteString::size_for(length);
        // TODO(jgruber): Can we promote these in ReadOnlyPromotion instead? There
        // must've been a reason we didn't do so initially, but it may no longer
        // apply.
        let can_alloc_in_ro_space =
            self.impl_().can_allocate_in_read_only_space() && size <= MAX_REGULAR_HEAP_OBJECT_SIZE;
        let answer =
            cast::<SeqTwoByteString, HeapObject, _, Tagged<SeqTwoByteString>>(self.allocate_raw_with_immortal_map(
                size,
                self.refine_allocation_type_for_in_place_internalizable_string(
                    if can_alloc_in_ro_space { AllocationType::ReadOnly } else { AllocationType::Old },
                    map,
                ),
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ));
        answer.clear_padding_destructively(length as u32);
        answer.set_length(length as u32);
        answer.set_raw_hash_field(raw_hash_field);
        // DCHECK_EQ(size, answer->Size());
        handle(answer, self.isolate())
    }

    /// Allocate memory for an uninitialized array (e.g., a FixedArray or similar).
    pub unsafe fn allocate_raw_array(
        &self,
        size: i32,
        allocation: AllocationType,
        hint: AllocationHint,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject {
        let result = self.allocate_raw(size, allocation, alignment, hint);
        if size > self.isolate().heap_mut().as_heap().max_regular_heap_object_size(allocation)
            && V8_FLAGS.use_marking_progress_bar.to_value()
        {
            LargePage::from_heap_object(self.isolate().get_main_thread_isolate_unsafe(), result)
                .marking_progress_tracker()
                .enable(size as usize);
        }
        result
    }

    pub unsafe fn allocate_raw_with_immortal_map(
        &self,
        size: i32,
        allocation: AllocationType,
        map: Tagged<Map>,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        // TODO(delphick): Potentially you could also pass an immortal immovable Map
        // from OLD_SPACE here, like external_map or message_object_map, but currently
        // no one does so this check is sufficient.
        // DCHECK(ReadOnlyHeap::Contains(map));
        let result = self.allocate_raw(size, allocation, alignment, hint);
        result.set_map_after_allocation(self.isolate(), map, WriteBarrierMode::SKIP_WRITE_BARRIER);
        result
    }

    pub unsafe fn allocate_raw(
        &self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        self.impl_().allocate_raw(size, allocation, alignment, hint)
    }

    pub unsafe fn refine_allocation_type_for_in_place_internalizable_string(
        &self,
        mut allocation: AllocationType,
        string_map: Tagged<Map>,
    ) -> AllocationType {
        if FlagValues::SINGLE_GENERATION.to_value() && matches!(allocation, AllocationType::Young) {
            allocation = AllocationType::Old;
        }
        if !matches!(allocation, AllocationType::Old) {
            return allocation;
        }
        self.impl_().allocation_type_for_in_place_internalizable_string()
    }

    pub unsafe fn new_js_dispatch_handle(
        &self,
        mut parameter_count: u16,
        mut code: handles::DirectHandle<Code>,
        mut space: Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>>,
    ) -> JSDispatchHandle {
        let jdt = self.isolate().js_dispatch_table();
        let mut result = jdt.try_allocate_and_initialize_entry(space, parameter_count, code.deref());
        if result.to_bool() {
            return *result.deref_mut_2();
        }
        let allocate_callback = NewJSDispatchHandleClosure::<Factory> {
            result: result.p(),
            jdt,
            space: space.p(),
            parameter_count: parameter_count.p(),
            code: code.p(),
            _of: PhantomData,
        };
        // Dispatch entries are only freed on major GCs.
        let type_ = AllocationType::Old;
        let allocator = self.isolate().heap_mut().allocator();
        allocator.retry_custom_allocate_or_fail(
            FunctionRef::new(allocate_callback.p()),
            type_,
            GarbageCollectionReason::AllocationFailure,
        );
        *result.deref_mut_2()
    }
}

/// Must be large enough to fit any double, int, or size_t.
pub const NUMBER_TO_STRING_BUFFER_SIZE: i32 = 32;

impl FactoryBase<LocalFactory> {
    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<LocalIsolate> { self.impl_().isolate() }

    #[inline]
    pub unsafe fn read_only_roots(&self) -> roots::ReadOnlyRoots { self.impl_().read_only_roots() }

    #[inline]
    pub unsafe fn a_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().a_string())
    }

    #[inline]
    pub unsafe fn aggregate_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().aggregate_error_string())
    }

    #[inline]
    pub unsafe fn arguments_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().arguments_string())
    }

    #[inline]
    pub unsafe fn array_buffer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().array_buffer_string())
    }

    #[inline]
    pub unsafe fn array_iterator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().array_iterator_string())
    }

    #[inline]
    pub unsafe fn array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().array_string())
    }

    #[inline]
    pub unsafe fn b_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().b_string())
    }

    #[inline]
    pub unsafe fn bigint64_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bigint64_array_string())
    }

    #[inline]
    pub unsafe fn bigint_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bigint_string())
    }

    #[inline]
    pub unsafe fn big_uint64_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().big_uint64_array_string())
    }

    #[inline]
    pub unsafe fn boolean_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().boolean_string())
    }

    #[inline]
    pub unsafe fn c_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().c_string())
    }

    #[inline]
    pub unsafe fn compile_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().compile_error_string())
    }

    #[inline]
    pub unsafe fn d_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().d_string())
    }

    #[inline]
    pub unsafe fn date_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().date_string())
    }

    #[inline]
    pub unsafe fn deferred_module_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().deferred_module_string())
    }

    #[inline]
    pub unsafe fn e_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().e_string())
    }

    #[inline]
    pub unsafe fn error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_string())
    }

    #[inline]
    pub unsafe fn eval_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().eval_error_string())
    }

    #[inline]
    pub unsafe fn f_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().f_string())
    }

    #[inline]
    pub unsafe fn finalization_registry_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().finalization_registry_string())
    }

    #[inline]
    pub unsafe fn float16_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().float16_array_string())
    }

    #[inline]
    pub unsafe fn float32_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().float32_array_string())
    }

    #[inline]
    pub unsafe fn float64_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().float64_array_string())
    }

    #[inline]
    pub unsafe fn function_prototype_apply_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_prototype_apply_string())
    }

    #[inline]
    pub unsafe fn function_prototype_call_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_prototype_call_string())
    }

    #[inline]
    pub unsafe fn function_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_string())
    }

    #[inline]
    pub unsafe fn g_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().g_string())
    }

    #[inline]
    pub unsafe fn generator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().generator_string())
    }

    #[inline]
    pub unsafe fn h_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().h_string())
    }

    #[inline]
    pub unsafe fn i_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().i_string())
    }

    #[inline]
    pub unsafe fn infinity_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().infinity_string())
    }

    #[inline]
    pub unsafe fn int16_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().int16_array_string())
    }

    #[inline]
    pub unsafe fn int32_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().int32_array_string())
    }

    #[inline]
    pub unsafe fn int8_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().int8_array_string())
    }

    #[inline]
    pub unsafe fn invalid_date_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().invalid_date_string())
    }

    #[inline]
    pub unsafe fn iterator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iterator_string())
    }

    #[inline]
    pub unsafe fn j_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().j_string())
    }

    #[inline]
    pub unsafe fn k_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().k_string())
    }

    #[inline]
    pub unsafe fn l_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().l_string())
    }

    #[inline]
    pub unsafe fn link_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().link_error_string())
    }

    #[inline]
    pub unsafe fn m_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().m_string())
    }

    #[inline]
    pub unsafe fn map_iterator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().map_iterator_string())
    }

    #[inline]
    pub unsafe fn map_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().map_string())
    }

    #[inline]
    pub unsafe fn module_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().module_string())
    }

    #[inline]
    pub unsafe fn nfc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nfc_string())
    }

    #[inline]
    pub unsafe fn nfd_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nfd_string())
    }

    #[inline]
    pub unsafe fn nfkc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nfkc_string())
    }

    #[inline]
    pub unsafe fn nfkd_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nfkd_string())
    }

    #[inline]
    pub unsafe fn n_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().n_string())
    }

    #[inline]
    pub unsafe fn nan_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nan_string())
    }

    #[inline]
    pub unsafe fn number_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().number_string())
    }

    #[inline]
    pub unsafe fn o_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().o_string())
    }

    #[inline]
    pub unsafe fn object_prototype_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().object_prototype_string())
    }

    #[inline]
    pub unsafe fn object_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().object_string())
    }

    #[inline]
    pub unsafe fn p_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().p_string())
    }

    #[inline]
    pub unsafe fn promise_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_string())
    }

    #[inline]
    pub unsafe fn proxy_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().proxy_string())
    }

    #[inline]
    pub unsafe fn q_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().q_string())
    }

    #[inline]
    pub unsafe fn r_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().r_string())
    }

    #[inline]
    pub unsafe fn range_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().range_error_string())
    }

    #[inline]
    pub unsafe fn reference_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().reference_error_string())
    }

    #[inline]
    pub unsafe fn reflect_get_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().reflect_get_string())
    }

    #[inline]
    pub unsafe fn reflect_has_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().reflect_has_string())
    }

    #[inline]
    pub unsafe fn regexp_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_string())
    }

    #[inline]
    pub unsafe fn resizable_array_buffer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().resizable_array_buffer_string())
    }

    #[inline]
    pub unsafe fn runtime_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().runtime_error_string())
    }

    #[inline]
    pub unsafe fn s_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().s_string())
    }

    #[inline]
    pub unsafe fn script_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().script_string())
    }

    #[inline]
    pub unsafe fn segment_iterator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().segment_iterator_string())
    }

    #[inline]
    pub unsafe fn segments_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().segments_string())
    }

    #[inline]
    pub unsafe fn set_iterator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().set_iterator_string())
    }

    #[inline]
    pub unsafe fn set_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().set_string())
    }

    #[inline]
    pub unsafe fn shadow_realm_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shadow_realm_string())
    }

    #[inline]
    pub unsafe fn shared_array_buffer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_array_buffer_string())
    }

    #[inline]
    pub unsafe fn string_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().string_string())
    }

    #[inline]
    pub unsafe fn suppressed_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().suppressed_error_string())
    }

    #[inline]
    pub unsafe fn suspend_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().suspend_error_string())
    }

    #[inline]
    pub unsafe fn symbol_iterator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_iterator_string())
    }

    #[inline]
    pub unsafe fn symbol_match_all_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_match_all_string())
    }

    #[inline]
    pub unsafe fn symbol_replace_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_replace_string())
    }

    #[inline]
    pub unsafe fn symbol_species_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_species_string())
    }

    #[inline]
    pub unsafe fn symbol_split_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_split_string())
    }

    #[inline]
    pub unsafe fn symbol_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_string())
    }

    #[inline]
    pub unsafe fn syntax_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().syntax_error_string())
    }

    #[inline]
    pub unsafe fn t_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().t_string())
    }

    #[inline]
    pub unsafe fn type_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().type_error_string())
    }

    #[inline]
    pub unsafe fn typed_array_length_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().typed_array_length_string())
    }

    #[inline]
    pub unsafe fn uri_error_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uri_error_string())
    }

    #[inline]
    pub unsafe fn utc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().utc_string())
    }

    #[inline]
    pub unsafe fn u_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().u_string())
    }

    #[inline]
    pub unsafe fn uint16_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uint16_array_string())
    }

    #[inline]
    pub unsafe fn uint32_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uint32_array_string())
    }

    #[inline]
    pub unsafe fn uint8_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uint8_array_string())
    }

    #[inline]
    pub unsafe fn uint8_clamped_array_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uint8_clamped_array_string())
    }

    #[inline]
    pub unsafe fn v_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().v_string())
    }

    #[inline]
    pub unsafe fn w_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().w_string())
    }

    #[inline]
    pub unsafe fn weak_map_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weak_map_string())
    }

    #[inline]
    pub unsafe fn weak_ref_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weak_ref_string())
    }

    #[inline]
    pub unsafe fn weak_set_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weak_set_string())
    }

    #[inline]
    pub unsafe fn web_assembly_exception_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().web_assembly_exception_string())
    }

    #[inline]
    pub unsafe fn web_assembly_module_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().web_assembly_module_string())
    }

    #[inline]
    pub unsafe fn x_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().x_string())
    }

    #[inline]
    pub unsafe fn y_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().y_string())
    }

    #[inline]
    pub unsafe fn z_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().z_string())
    }

    #[inline]
    pub unsafe fn a_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().a_string_2())
    }

    #[inline]
    pub unsafe fn access_check_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().access_check_info_map())
    }

    #[inline]
    pub unsafe fn accessor_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().accessor_info_map())
    }

    #[inline]
    pub unsafe fn accessor_pair_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().accessor_pair_map())
    }

    #[inline]
    pub unsafe fn accounting_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().accounting_string())
    }

    #[inline]
    pub unsafe fn add_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().add_string())
    }

    #[inline]
    pub unsafe fn adopt_text_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().adopt_text_string())
    }

    #[inline]
    pub unsafe fn aliased_arguments_entry_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().aliased_arguments_entry_map())
    }

    #[inline]
    pub unsafe fn allocation_site_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().allocation_site_map())
    }

    #[inline]
    pub unsafe fn alphabet_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().alphabet_string())
    }

    #[inline]
    pub unsafe fn always_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().always_string())
    }

    #[inline]
    pub unsafe fn ampersand_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ampersand_string())
    }

    #[inline]
    pub unsafe fn anonymous_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().anonymous_string())
    }

    #[inline]
    pub unsafe fn apply_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().apply_string())
    }

    #[inline]
    pub unsafe fn approximately_sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().approximately_sign_string())
    }

    #[inline]
    pub unsafe fn arguments_marker(&self) -> Handle_2<ArgumentsMarker> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().arguments_marker())
    }

    #[inline]
    pub unsafe fn arguments_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().arguments_string_2())
    }

    #[inline]
    pub unsafe fn arguments_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().arguments_to_string())
    }

    #[inline]
    pub unsafe fn array_boilerplate_description_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().array_boilerplate_description_map())
    }

    #[inline]
    pub unsafe fn array_buffer_wasm_memory_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().array_buffer_wasm_memory_symbol())
    }

    #[inline]
    pub unsafe fn array_list_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().array_list_map())
    }

    #[inline]
    pub unsafe fn array_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().array_to_string())
    }

    #[inline]
    pub unsafe fn as_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().as_string())
    }

    #[inline]
    pub unsafe fn ascii_ack_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_ack_string())
    }

    #[inline]
    pub unsafe fn ascii_bel_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_bel_string())
    }

    #[inline]
    pub unsafe fn ascii_bs_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_bs_string())
    }

    #[inline]
    pub unsafe fn ascii_can_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_can_string())
    }

    #[inline]
    pub unsafe fn ascii_cr_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_cr_string())
    }

    #[inline]
    pub unsafe fn ascii_dc1_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_dc1_string())
    }

    #[inline]
    pub unsafe fn ascii_dc2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_dc2_string())
    }

    #[inline]
    pub unsafe fn ascii_dc3_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_dc3_string())
    }

    #[inline]
    pub unsafe fn ascii_dc4_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_dc4_string())
    }

    #[inline]
    pub unsafe fn ascii_del_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_del_string())
    }

    #[inline]
    pub unsafe fn ascii_dle_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_dle_string())
    }

    #[inline]
    pub unsafe fn ascii_em_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_em_string())
    }

    #[inline]
    pub unsafe fn ascii_enq_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_enq_string())
    }

    #[inline]
    pub unsafe fn ascii_eot_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_eot_string())
    }

    #[inline]
    pub unsafe fn ascii_esc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_esc_string())
    }

    #[inline]
    pub unsafe fn ascii_etb_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_etb_string())
    }

    #[inline]
    pub unsafe fn ascii_etx_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_etx_string())
    }

    #[inline]
    pub unsafe fn ascii_ff_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_ff_string())
    }

    #[inline]
    pub unsafe fn ascii_fs_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_fs_string())
    }

    #[inline]
    pub unsafe fn ascii_gs_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_gs_string())
    }

    #[inline]
    pub unsafe fn ascii_ht_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_ht_string())
    }

    #[inline]
    pub unsafe fn ascii_lf_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_lf_string())
    }

    #[inline]
    pub unsafe fn ascii_nak_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_nak_string())
    }

    #[inline]
    pub unsafe fn ascii_nul_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_nul_string())
    }

    #[inline]
    pub unsafe fn ascii_rs_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_rs_string())
    }

    #[inline]
    pub unsafe fn ascii_si_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_si_string())
    }

    #[inline]
    pub unsafe fn ascii_so_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_so_string())
    }

    #[inline]
    pub unsafe fn ascii_soh_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_soh_string())
    }

    #[inline]
    pub unsafe fn ascii_stx_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_stx_string())
    }

    #[inline]
    pub unsafe fn ascii_sub_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_sub_string())
    }

    #[inline]
    pub unsafe fn ascii_syn_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_syn_string())
    }

    #[inline]
    pub unsafe fn ascii_us_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_us_string())
    }

    #[inline]
    pub unsafe fn ascii_vt_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ascii_vt_string())
    }

    #[inline]
    pub unsafe fn assert_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().assert_string())
    }

    #[inline]
    pub unsafe fn asterisk_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().asterisk_string())
    }

    #[inline]
    pub unsafe fn async_dispose_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().async_dispose_symbol())
    }

    #[inline]
    pub unsafe fn async_generator_request_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().async_generator_request_map())
    }

    #[inline]
    pub unsafe fn async_iterator_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().async_iterator_symbol())
    }

    #[inline]
    pub unsafe fn async_resume_task_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().async_resume_task_map())
    }

    #[inline]
    pub unsafe fn async_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().async_string())
    }

    #[inline]
    pub unsafe fn at_sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().at_sign_string())
    }

    #[inline]
    pub unsafe fn atom_regexp_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().atom_regexp_data_map())
    }

    #[inline]
    pub unsafe fn auto_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().auto_string())
    }

    #[inline]
    pub unsafe fn b_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().b_string_2())
    }

    #[inline]
    pub unsafe fn backslash_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().backslash_string())
    }

    #[inline]
    pub unsafe fn backtick_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().backtick_string())
    }

    #[inline]
    pub unsafe fn base_name_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().base_name_string())
    }

    #[inline]
    pub unsafe fn basic_block_counters_marker(&self) -> Handle_2<BasicBlockCountersMarker> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().basic_block_counters_marker())
    }

    #[inline]
    pub unsafe fn bigint_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bigint_map())
    }

    #[inline]
    pub unsafe fn bigint_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bigint_string_2())
    }

    #[inline]
    pub unsafe fn bind_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bind_string())
    }

    #[inline]
    pub unsafe fn blank_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().blank_string())
    }

    #[inline]
    pub unsafe fn boolean_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().boolean_map())
    }

    #[inline]
    pub unsafe fn boolean_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().boolean_string_2())
    }

    #[inline]
    pub unsafe fn boolean_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().boolean_to_string())
    }

    #[inline]
    pub unsafe fn bound__string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bound__string())
    }

    #[inline]
    pub unsafe fn break_type_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().break_type_string())
    }

    #[inline]
    pub unsafe fn break_point_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().break_point_info_map())
    }

    #[inline]
    pub unsafe fn break_point_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().break_point_map())
    }

    #[inline]
    pub unsafe fn buffer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().buffer_string())
    }

    #[inline]
    pub unsafe fn byte_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().byte_array_map())
    }

    #[inline]
    pub unsafe fn byte_length_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().byte_length_string())
    }

    #[inline]
    pub unsafe fn byte_offset_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().byte_offset_string())
    }

    #[inline]
    pub unsafe fn bytecode_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bytecode_array_map())
    }

    #[inline]
    pub unsafe fn bytecode_wrapper_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().bytecode_wrapper_map())
    }

    #[inline]
    pub unsafe fn c_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().c_string_2())
    }

    #[inline]
    pub unsafe fn calendar_id_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().calendar_id_string())
    }

    #[inline]
    pub unsafe fn calendar_name_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().calendar_name_string())
    }

    #[inline]
    pub unsafe fn calendar_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().calendar_string())
    }

    #[inline]
    pub unsafe fn calendars_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().calendars_string())
    }

    #[inline]
    pub unsafe fn call_site_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().call_site_info_map())
    }

    #[inline]
    pub unsafe fn call_site_info_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().call_site_info_symbol())
    }

    #[inline]
    pub unsafe fn callable_task_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().callable_task_map())
    }

    #[inline]
    pub unsafe fn callback_task_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().callback_task_map())
    }

    #[inline]
    pub unsafe fn callee_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().callee_string())
    }

    #[inline]
    pub unsafe fn caller_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().caller_string())
    }

    #[inline]
    pub unsafe fn cardinal_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().cardinal_string())
    }

    #[inline]
    pub unsafe fn caret_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().caret_string())
    }

    #[inline]
    pub unsafe fn case_first_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().case_first_string())
    }

    #[inline]
    pub unsafe fn cause_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().cause_string())
    }

    #[inline]
    pub unsafe fn ceil_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ceil_string())
    }

    #[inline]
    pub unsafe fn cell_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().cell_map())
    }

    #[inline]
    pub unsafe fn character_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().character_string())
    }

    #[inline]
    pub unsafe fn class_boilerplate_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().class_boilerplate_map())
    }

    #[inline]
    pub unsafe fn class_fields_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().class_fields_symbol())
    }

    #[inline]
    pub unsafe fn class_positions_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().class_positions_map())
    }

    #[inline]
    pub unsafe fn class_positions_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().class_positions_symbol())
    }

    #[inline]
    pub unsafe fn close_brace_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().close_brace_string())
    }

    #[inline]
    pub unsafe fn close_bracket_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().close_bracket_string())
    }

    #[inline]
    pub unsafe fn close_parenthesis_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().close_parenthesis_string())
    }

    #[inline]
    pub unsafe fn closure_feedback_cell_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().closure_feedback_cell_array_map())
    }

    #[inline]
    pub unsafe fn code_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().code_map())
    }

    #[inline]
    pub unsafe fn code_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().code_string())
    }

    #[inline]
    pub unsafe fn code_wrapper_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().code_wrapper_map())
    }

    #[inline]
    pub unsafe fn collation_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().collation_string())
    }

    #[inline]
    pub unsafe fn collations_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().collations_string())
    }

    #[inline]
    pub unsafe fn colon_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().colon_string())
    }

    #[inline]
    pub unsafe fn column_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().column_string())
    }

    #[inline]
    pub unsafe fn comma_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().comma_string())
    }

    #[inline]
    pub unsafe fn compact_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().compact_display_string())
    }

    #[inline]
    pub unsafe fn compact_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().compact_string())
    }

    #[inline]
    pub unsafe fn compare_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().compare_string())
    }

    #[inline]
    pub unsafe fn computed_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().computed_string())
    }

    #[inline]
    pub unsafe fn configurable_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().configurable_string())
    }

    #[inline]
    pub unsafe fn conjunction_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().conjunction_string())
    }

    #[inline]
    pub unsafe fn cons_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().cons_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn cons_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().cons_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn console_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().console_string())
    }

    #[inline]
    pub unsafe fn constrain_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().constrain_string())
    }

    #[inline]
    pub unsafe fn construct_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().construct_string())
    }

    #[inline]
    pub unsafe fn constructor_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().constructor_string())
    }

    #[inline]
    pub unsafe fn context_cell_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().context_cell_map())
    }

    #[inline]
    pub unsafe fn coverage_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().coverage_info_map())
    }

    #[inline]
    pub unsafe fn cpp_gc_managed_base_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().cpp_gc_managed_base_map())
    }

    #[inline]
    pub unsafe fn cpp_heap_external_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().cpp_heap_external_map())
    }

    #[inline]
    pub unsafe fn currency_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().currency_display_string())
    }

    #[inline]
    pub unsafe fn currency_sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().currency_sign_string())
    }

    #[inline]
    pub unsafe fn currency_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().currency_string())
    }

    #[inline]
    pub unsafe fn current_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().current_string())
    }

    #[inline]
    pub unsafe fn d_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().d_string_2())
    }

    #[inline]
    pub unsafe fn date_add_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().date_add_string())
    }

    #[inline]
    pub unsafe fn date_from_fields_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().date_from_fields_string())
    }

    #[inline]
    pub unsafe fn date_style_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().date_style_string())
    }

    #[inline]
    pub unsafe fn date_time_field_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().date_time_field_string())
    }

    #[inline]
    pub unsafe fn date_until_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().date_until_string())
    }

    #[inline]
    pub unsafe fn date_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().date_to_string())
    }

    #[inline]
    pub unsafe fn day_of_week_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().day_of_week_string())
    }

    #[inline]
    pub unsafe fn day_of_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().day_of_year_string())
    }

    #[inline]
    pub unsafe fn day_period_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().day_period_string())
    }

    #[inline]
    pub unsafe fn day_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().day_string())
    }

    #[inline]
    pub unsafe fn days_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().days_display_string())
    }

    #[inline]
    pub unsafe fn days_in_month_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().days_in_month_string())
    }

    #[inline]
    pub unsafe fn days_in_week_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().days_in_week_string())
    }

    #[inline]
    pub unsafe fn days_in_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().days_in_year_string())
    }

    #[inline]
    pub unsafe fn days_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().days_string())
    }

    #[inline]
    pub unsafe fn debug_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().debug_info_map())
    }

    #[inline]
    pub unsafe fn debug_script_scope_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().debug_script_scope_info_map())
    }

    #[inline]
    pub unsafe fn decimal_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().decimal_string())
    }

    #[inline]
    pub unsafe fn default_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().default_string())
    }

    #[inline]
    pub unsafe fn defer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().defer_string())
    }

    #[inline]
    pub unsafe fn define_property_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().define_property_string())
    }

    #[inline]
    pub unsafe fn delete_property_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().delete_property_string())
    }

    #[inline]
    pub unsafe fn descriptor_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().descriptor_array_map())
    }

    #[inline]
    pub unsafe fn detached_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().detached_string())
    }

    #[inline]
    pub unsafe fn detached_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().detached_symbol())
    }

    #[inline]
    pub unsafe fn dialect_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dialect_string())
    }

    #[inline]
    pub unsafe fn dictionary_template_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dictionary_template_info_map())
    }

    #[inline]
    pub unsafe fn digital_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().digital_string())
    }

    #[inline]
    pub unsafe fn direction_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().direction_string())
    }

    #[inline]
    pub unsafe fn disambiguation_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().disambiguation_string())
    }

    #[inline]
    pub unsafe fn disjunction_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().disjunction_string())
    }

    #[inline]
    pub unsafe fn dispose_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dispose_symbol())
    }

    #[inline]
    pub unsafe fn disposed_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().disposed_string())
    }

    #[inline]
    pub unsafe fn dollar_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dollar_string())
    }

    #[inline]
    pub unsafe fn done_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().done_string())
    }

    #[inline]
    pub unsafe fn dot_all_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_all_string())
    }

    #[inline]
    pub unsafe fn dot_brand_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_brand_string())
    }

    #[inline]
    pub unsafe fn dot_catch_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_catch_string())
    }

    #[inline]
    pub unsafe fn dot_default_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_default_string())
    }

    #[inline]
    pub unsafe fn dot_for_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_for_string())
    }

    #[inline]
    pub unsafe fn dot_generator_object_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_generator_object_string())
    }

    #[inline]
    pub unsafe fn dot_home_object_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_home_object_string())
    }

    #[inline]
    pub unsafe fn dot_new_target_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_new_target_string())
    }

    #[inline]
    pub unsafe fn dot_repl_result_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_repl_result_string())
    }

    #[inline]
    pub unsafe fn dot_result_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_result_string())
    }

    #[inline]
    pub unsafe fn dot_static_home_object_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_static_home_object_string())
    }

    #[inline]
    pub unsafe fn dot_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_string())
    }

    #[inline]
    pub unsafe fn dot_switch_tag_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_switch_tag_string())
    }

    #[inline]
    pub unsafe fn dot_this_function_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().dot_this_function_string())
    }

    #[inline]
    pub unsafe fn double_quotes_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().double_quotes_string())
    }

    #[inline]
    pub unsafe fn double_string_cache_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().double_string_cache_map())
    }

    #[inline]
    pub unsafe fn e_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().e_string_2())
    }

    #[inline]
    pub unsafe fn eight_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().eight_string())
    }

    #[inline]
    pub unsafe fn element_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().element_string())
    }

    #[inline]
    pub unsafe fn elements_transition_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().elements_transition_symbol())
    }

    #[inline]
    pub unsafe fn embedder_data_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().embedder_data_array_map())
    }

    #[inline]
    pub unsafe fn empty_array_boilerplate_description(&self) -> Handle_2<ArrayBoilerplateDescription> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_array_boilerplate_description())
    }

    #[inline]
    pub unsafe fn empty_array_list(&self) -> Handle_2<ArrayList> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_array_list())
    }

    #[inline]
    pub unsafe fn empty_byte_array(&self) -> Handle_2<ByteArray> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_byte_array())
    }

    #[inline]
    pub unsafe fn empty_closure_feedback_cell_array(&self) -> Handle_2<ClosureFeedbackCellArray> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_closure_feedback_cell_array())
    }

    #[inline]
    pub unsafe fn empty_descriptor_array(&self) -> Handle_2<DescriptorArray> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_descriptor_array())
    }

    #[inline]
    pub unsafe fn empty_enum_cache(&self) -> Handle_2<EnumCache> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_enum_cache())
    }

    #[inline]
    pub unsafe fn empty_feedback_metadata(&self) -> Handle_2<FeedbackMetadata> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_feedback_metadata())
    }

    #[inline]
    pub unsafe fn empty_fixed_array(&self) -> Handle_2<FixedArray> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_fixed_array())
    }

    #[inline]
    pub unsafe fn empty_function_scope_info(&self) -> Handle_2<ScopeInfo> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_function_scope_info())
    }

    #[inline]
    pub unsafe fn empty_object_boilerplate_description(&self) -> Handle_2<ObjectBoilerplateDescription> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_object_boilerplate_description())
    }

    #[inline]
    pub unsafe fn empty_ordered_hash_map(&self) -> Handle_2<OrderedHashMap> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_ordered_hash_map())
    }

    #[inline]
    pub unsafe fn empty_ordered_hash_set(&self) -> Handle_2<OrderedHashSet> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_ordered_hash_set())
    }

    #[inline]
    pub unsafe fn empty_ordered_property_dictionary(&self) -> Handle_2<OrderedNameDictionary> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_ordered_property_dictionary())
    }

    #[inline]
    pub unsafe fn empty_property_array(&self) -> Handle_2<PropertyArray> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_property_array())
    }

    #[inline]
    pub unsafe fn empty_property_dictionary(&self) -> Handle_2<NameDictionary> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_property_dictionary())
    }

    #[inline]
    pub unsafe fn empty_scope_info(&self) -> Handle_2<ScopeInfo> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_scope_info())
    }

    #[inline]
    pub unsafe fn empty_slow_element_dictionary(&self) -> Handle_2<NumberDictionary> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_slow_element_dictionary())
    }

    #[inline]
    pub unsafe fn empty_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_string())
    }

    #[inline]
    pub unsafe fn empty_swiss_property_dictionary(&self) -> Handle_2<SwissNameDictionary> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_swiss_property_dictionary())
    }

    #[inline]
    pub unsafe fn empty_symbol_table(&self) -> Handle_2<RegisteredSymbolTable> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_symbol_table())
    }

    #[inline]
    pub unsafe fn empty_weak_array_list(&self) -> Handle_2<WeakArrayList> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_weak_array_list())
    }

    #[inline]
    pub unsafe fn empty_weak_fixed_array(&self) -> Handle_2<WeakFixedArray> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().empty_weak_fixed_array())
    }

    #[inline]
    pub unsafe fn end_range_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().end_range_string())
    }

    #[inline]
    pub unsafe fn engineering_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().engineering_string())
    }

    #[inline]
    pub unsafe fn enum_cache_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().enum_cache_map())
    }

    #[inline]
    pub unsafe fn enumerable_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().enumerable_string())
    }

    #[inline]
    pub unsafe fn ephemeron_hash_table_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ephemeron_hash_table_map())
    }

    #[inline]
    pub unsafe fn epoch_milliseconds_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().epoch_milliseconds_string())
    }

    #[inline]
    pub unsafe fn epoch_nanoseconds_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().epoch_nanoseconds_string())
    }

    #[inline]
    pub unsafe fn equals_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().equals_string())
    }

    #[inline]
    pub unsafe fn era_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().era_year_string())
    }

    #[inline]
    pub unsafe fn era_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().era_string())
    }

    #[inline]
    pub unsafe fn error_end_pos_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_end_pos_symbol())
    }

    #[inline]
    pub unsafe fn error_message_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_message_symbol())
    }

    #[inline]
    pub unsafe fn error_script_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_script_symbol())
    }

    #[inline]
    pub unsafe fn error_stack_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_stack_data_map())
    }

    #[inline]
    pub unsafe fn error_stack_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_stack_symbol())
    }

    #[inline]
    pub unsafe fn error_start_pos_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_start_pos_symbol())
    }

    #[inline]
    pub unsafe fn error_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_string_2())
    }

    #[inline]
    pub unsafe fn error_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().error_to_string())
    }

    #[inline]
    pub unsafe fn errors_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().errors_string())
    }

    #[inline]
    pub unsafe fn eval_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().eval_string())
    }

    #[inline]
    pub unsafe fn except_zero_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().except_zero_string())
    }

    #[inline]
    pub unsafe fn exception(&self) -> Handle_2<ExceptionHole> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().exception())
    }

    #[inline]
    pub unsafe fn exception_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().exception_string())
    }

    #[inline]
    pub unsafe fn exclamation_mark_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().exclamation_mark_string())
    }

    #[inline]
    pub unsafe fn exec_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().exec_string())
    }

    #[inline]
    pub unsafe fn expand_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().expand_string())
    }

    #[inline]
    pub unsafe fn exponent_integer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().exponent_integer_string())
    }

    #[inline]
    pub unsafe fn exponent_minus_sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().exponent_minus_sign_string())
    }

    #[inline]
    pub unsafe fn exponent_separator_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().exponent_separator_string())
    }

    #[inline]
    pub unsafe fn external_internalized_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().external_internalized_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn external_internalized_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().external_internalized_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn external_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().external_map())
    }

    #[inline]
    pub unsafe fn external_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().external_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn external_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().external_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn f_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().f_string_2())
    }

    #[inline]
    pub unsafe fn fallback_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fallback_string())
    }

    #[inline]
    pub unsafe fn false_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().false_string())
    }

    #[inline]
    pub unsafe fn false_value(&self) -> Handle_2<False> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().false_value())
    }

    #[inline]
    pub unsafe fn feedback_metadata_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().feedback_metadata_map())
    }

    #[inline]
    pub unsafe fn feedback_vector_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().feedback_vector_map())
    }

    #[inline]
    pub unsafe fn fields_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fields_string())
    }

    #[inline]
    pub unsafe fn first_day_of_week_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().first_day_of_week_string())
    }

    #[inline]
    pub unsafe fn first_day_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().first_day_string())
    }

    #[inline]
    pub unsafe fn first_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().first_string())
    }

    #[inline]
    pub unsafe fn five_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().five_string())
    }

    #[inline]
    pub unsafe fn fixed_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fixed_array_map())
    }

    #[inline]
    pub unsafe fn fixed_cow_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fixed_cow_array_map())
    }

    #[inline]
    pub unsafe fn fixed_double_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fixed_double_array_map())
    }

    #[inline]
    pub unsafe fn flags_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().flags_string())
    }

    #[inline]
    pub unsafe fn floor_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().floor_string())
    }

    #[inline]
    pub unsafe fn for_in_enumerator_holder_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().for_in_enumerator_holder_map())
    }

    #[inline]
    pub unsafe fn foreign_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().foreign_map())
    }

    #[inline]
    pub unsafe fn format_matcher_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().format_matcher_string())
    }

    #[inline]
    pub unsafe fn format_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().format_string())
    }

    #[inline]
    pub unsafe fn four_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().four_string())
    }

    #[inline]
    pub unsafe fn fraction_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fraction_string())
    }

    #[inline]
    pub unsafe fn fractional_digits_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fractional_digits_string())
    }

    #[inline]
    pub unsafe fn fractional_second_digits_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fractional_second_digits_string())
    }

    #[inline]
    pub unsafe fn fractional_second_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().fractional_second_string())
    }

    #[inline]
    pub unsafe fn free_space_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().free_space_map())
    }

    #[inline]
    pub unsafe fn from_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().from_string())
    }

    #[inline]
    pub unsafe fn frozen_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().frozen_symbol())
    }

    #[inline]
    pub unsafe fn full_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().full_string())
    }

    #[inline]
    pub unsafe fn function_native_code_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_native_code_string())
    }

    #[inline]
    pub unsafe fn function_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_string_2())
    }

    #[inline]
    pub unsafe fn function_template_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_template_info_map())
    }

    #[inline]
    pub unsafe fn function_template_rare_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_template_rare_data_map())
    }

    #[inline]
    pub unsafe fn function_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().function_to_string())
    }

    #[inline]
    pub unsafe fn g_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().g_string_2())
    }

    #[inline]
    pub unsafe fn get_offset_nanoseconds_for_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().get_offset_nanoseconds_for_string())
    }

    #[inline]
    pub unsafe fn get_own_property_descriptor_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().get_own_property_descriptor_string())
    }

    #[inline]
    pub unsafe fn get_possible_instants_for_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().get_possible_instants_for_string())
    }

    #[inline]
    pub unsafe fn get_prototype_of_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().get_prototype_of_string())
    }

    #[inline]
    pub unsafe fn get_time_zone_transition_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().get_time_zone_transition_string())
    }

    #[inline]
    pub unsafe fn get_space_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().get_space_string())
    }

    #[inline]
    pub unsafe fn get_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().get_string())
    }

    #[inline]
    pub unsafe fn global_this_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().global_this_string())
    }

    #[inline]
    pub unsafe fn global_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().global_dictionary_map())
    }

    #[inline]
    pub unsafe fn global_property_cell_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().global_property_cell_map())
    }

    #[inline]
    pub unsafe fn global_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().global_string())
    }

    #[inline]
    pub unsafe fn global_this_binding_scope_info(&self) -> Handle_2<ScopeInfo> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().global_this_binding_scope_info())
    }

    #[inline]
    pub unsafe fn granularity_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().granularity_string())
    }

    #[inline]
    pub unsafe fn grapheme_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().grapheme_string())
    }

    #[inline]
    pub unsafe fn greater_than_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().greater_than_string())
    }

    #[inline]
    pub unsafe fn group_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().group_string())
    }

    #[inline]
    pub unsafe fn groups_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().groups_string())
    }

    #[inline]
    pub unsafe fn growable_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().growable_string())
    }

    #[inline]
    pub unsafe fn h11_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().h11_string())
    }

    #[inline]
    pub unsafe fn h12_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().h12_string())
    }

    #[inline]
    pub unsafe fn h23_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().h23_string())
    }

    #[inline]
    pub unsafe fn h24_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().h24_string())
    }

    #[inline]
    pub unsafe fn h_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().h_string_2())
    }

    #[inline]
    pub unsafe fn half_ceil_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().half_ceil_string())
    }

    #[inline]
    pub unsafe fn half_even_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().half_even_string())
    }

    #[inline]
    pub unsafe fn half_expand_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().half_expand_string())
    }

    #[inline]
    pub unsafe fn half_floor_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().half_floor_string())
    }

    #[inline]
    pub unsafe fn half_trunc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().half_trunc_string())
    }

    #[inline]
    pub unsafe fn has_indices_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().has_indices_string())
    }

    #[inline]
    pub unsafe fn has_instance_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().has_instance_symbol())
    }

    #[inline]
    pub unsafe fn has_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().has_string())
    }

    #[inline]
    pub unsafe fn hash_seed(&self) -> Handle_2<HashSeedWrapper> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hash_seed())
    }

    #[inline]
    pub unsafe fn hash_seed_wrapper_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hash_seed_wrapper_map())
    }

    #[inline]
    pub unsafe fn hash_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hash_string())
    }

    #[inline]
    pub unsafe fn hash_table_hole_value(&self) -> Handle_2<HashTableHole> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hash_table_hole_value())
    }

    #[inline]
    pub unsafe fn hash_table_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hash_table_map())
    }

    #[inline]
    pub unsafe fn heap_number_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().heap_number_map())
    }

    #[inline]
    pub unsafe fn hole_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hole_map())
    }

    #[inline]
    pub unsafe fn hole_nan_value(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hole_nan_value())
    }

    #[inline]
    pub unsafe fn hour12_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hour12_string())
    }

    #[inline]
    pub unsafe fn hour_cycle_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hour_cycle_string())
    }

    #[inline]
    pub unsafe fn hour_cycles_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hour_cycles_string())
    }

    #[inline]
    pub unsafe fn hour_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hour_string())
    }

    #[inline]
    pub unsafe fn hours_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hours_display_string())
    }

    #[inline]
    pub unsafe fn hours_in_day_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hours_in_day_string())
    }

    #[inline]
    pub unsafe fn hours_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().hours_string())
    }

    #[inline]
    pub unsafe fn i_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().i_string_2())
    }

    #[inline]
    pub unsafe fn id_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().id_string())
    }

    #[inline]
    pub unsafe fn ideo_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ideo_string())
    }

    #[inline]
    pub unsafe fn ignore_case_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ignore_case_string())
    }

    #[inline]
    pub unsafe fn ignore_punctuation_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ignore_punctuation_string())
    }

    #[inline]
    pub unsafe fn illegal_access_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().illegal_access_string())
    }

    #[inline]
    pub unsafe fn illegal_argument_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().illegal_argument_string())
    }

    #[inline]
    pub unsafe fn immutable_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().immutable_string())
    }

    #[inline]
    pub unsafe fn in_leap_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().in_leap_year_string())
    }

    #[inline]
    pub unsafe fn index_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().index_string())
    }

    #[inline]
    pub unsafe fn indices_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().indices_string())
    }

    #[inline]
    pub unsafe fn infinity_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().infinity_string_2())
    }

    #[inline]
    pub unsafe fn infinity_value(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().infinity_value())
    }

    #[inline]
    pub unsafe fn input_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().input_string())
    }

    #[inline]
    pub unsafe fn instance_members_initializer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().instance_members_initializer_string())
    }

    #[inline]
    pub unsafe fn instruction_stream_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().instruction_stream_map())
    }

    #[inline]
    pub unsafe fn integer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().integer_string())
    }

    #[inline]
    pub unsafe fn interceptor_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().interceptor_info_map())
    }

    #[inline]
    pub unsafe fn internalized_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().internalized_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn internalized_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().internalized_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn interpreter_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().interpreter_data_map())
    }

    #[inline]
    pub unsafe fn interpreter_trampoline_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().interpreter_trampoline_symbol())
    }

    #[inline]
    pub unsafe fn intl_fallback_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().intl_fallback_symbol())
    }

    #[inline]
    pub unsafe fn invalid_prototype_validity_cell(&self) -> Handle_2<Cell> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().invalid_prototype_validity_cell())
    }

    #[inline]
    pub unsafe fn ir_regexp_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ir_regexp_data_map())
    }

    #[inline]
    pub unsafe fn is_extensible_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().is_extensible_string())
    }

    #[inline]
    pub unsafe fn is_word_like_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().is_word_like_string())
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().is_concat_spreadable_symbol())
    }

    #[inline]
    pub unsafe fn iso8601_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso8601_string())
    }

    #[inline]
    pub unsafe fn iso_day_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_day_string())
    }

    #[inline]
    pub unsafe fn iso_hour_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_hour_string())
    }

    #[inline]
    pub unsafe fn iso_microsecond_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_microsecond_string())
    }

    #[inline]
    pub unsafe fn iso_millisecond_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_millisecond_string())
    }

    #[inline]
    pub unsafe fn iso_minute_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_minute_string())
    }

    #[inline]
    pub unsafe fn iso_month_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_month_string())
    }

    #[inline]
    pub unsafe fn iso_nanosecond_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_nanosecond_string())
    }

    #[inline]
    pub unsafe fn iso_second_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_second_string())
    }

    #[inline]
    pub unsafe fn iso_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iso_year_string())
    }

    #[inline]
    pub unsafe fn iterator_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().iterator_symbol())
    }

    #[inline]
    pub unsafe fn j_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().j_string_2())
    }

    #[inline]
    pub unsafe fn js_memory_estimate_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().js_memory_estimate_string())
    }

    #[inline]
    pub unsafe fn js_memory_range_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().js_memory_range_string())
    }

    #[inline]
    pub unsafe fn k_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().k_string_2())
    }

    #[inline]
    pub unsafe fn kana_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().kana_string())
    }

    #[inline]
    pub unsafe fn keys_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().keys_string())
    }

    #[inline]
    pub unsafe fn l_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().l_string_2())
    }

    #[inline]
    pub unsafe fn language_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().language_display_string())
    }

    #[inline]
    pub unsafe fn language_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().language_string())
    }

    #[inline]
    pub unsafe fn largest_unit_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().largest_unit_string())
    }

    #[inline]
    pub unsafe fn last_index_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().last_index_string())
    }

    #[inline]
    pub unsafe fn last_chunk_handling_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().last_chunk_handling_string())
    }

    #[inline]
    pub unsafe fn latin1_80_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_80_string())
    }

    #[inline]
    pub unsafe fn latin1_81_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_81_string())
    }

    #[inline]
    pub unsafe fn latin1_82_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_82_string())
    }

    #[inline]
    pub unsafe fn latin1_83_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_83_string())
    }

    #[inline]
    pub unsafe fn latin1_84_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_84_string())
    }

    #[inline]
    pub unsafe fn latin1_85_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_85_string())
    }

    #[inline]
    pub unsafe fn latin1_86_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_86_string())
    }

    #[inline]
    pub unsafe fn latin1_87_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_87_string())
    }

    #[inline]
    pub unsafe fn latin1_88_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_88_string())
    }

    #[inline]
    pub unsafe fn latin1_89_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_89_string())
    }

    #[inline]
    pub unsafe fn latin1_8a_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_8a_string())
    }

    #[inline]
    pub unsafe fn latin1_8b_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_8b_string())
    }

    #[inline]
    pub unsafe fn latin1_8c_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_8c_string())
    }

    #[inline]
    pub unsafe fn latin1_8d_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_8d_string())
    }

    #[inline]
    pub unsafe fn latin1_8e_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_8e_string())
    }

    #[inline]
    pub unsafe fn latin1_8f_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_8f_string())
    }

    #[inline]
    pub unsafe fn latin1_90_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_90_string())
    }

    #[inline]
    pub unsafe fn latin1_91_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_91_string())
    }

    #[inline]
    pub unsafe fn latin1_92_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_92_string())
    }

    #[inline]
    pub unsafe fn latin1_93_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_93_string())
    }

    #[inline]
    pub unsafe fn latin1_94_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_94_string())
    }

    #[inline]
    pub unsafe fn latin1_95_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_95_string())
    }

    #[inline]
    pub unsafe fn latin1_96_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_96_string())
    }

    #[inline]
    pub unsafe fn latin1_97_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_97_string())
    }

    #[inline]
    pub unsafe fn latin1_98_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_98_string())
    }

    #[inline]
    pub unsafe fn latin1_99_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_99_string())
    }

    #[inline]
    pub unsafe fn latin1_9a_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_9a_string())
    }

    #[inline]
    pub unsafe fn latin1_9b_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_9b_string())
    }

    #[inline]
    pub unsafe fn latin1_9c_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_9c_string())
    }

    #[inline]
    pub unsafe fn latin1_9d_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_9d_string())
    }

    #[inline]
    pub unsafe fn latin1_9e_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_9e_string())
    }

    #[inline]
    pub unsafe fn latin1_9f_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_9f_string())
    }

    #[inline]
    pub unsafe fn latin1_a0_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a0_string())
    }

    #[inline]
    pub unsafe fn latin1_a1_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a1_string())
    }

    #[inline]
    pub unsafe fn latin1_a2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a2_string())
    }

    #[inline]
    pub unsafe fn latin1_a3_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a3_string())
    }

    #[inline]
    pub unsafe fn latin1_a4_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a4_string())
    }

    #[inline]
    pub unsafe fn latin1_a5_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a5_string())
    }

    #[inline]
    pub unsafe fn latin1_a6_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a6_string())
    }

    #[inline]
    pub unsafe fn latin1_a7_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a7_string())
    }

    #[inline]
    pub unsafe fn latin1_a8_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a8_string())
    }

    #[inline]
    pub unsafe fn latin1_a9_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_a9_string())
    }

    #[inline]
    pub unsafe fn latin1_aa_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_aa_string())
    }

    #[inline]
    pub unsafe fn latin1_ab_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ab_string())
    }

    #[inline]
    pub unsafe fn latin1_ac_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ac_string())
    }

    #[inline]
    pub unsafe fn latin1_ad_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ad_string())
    }

    #[inline]
    pub unsafe fn latin1_ae_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ae_string())
    }

    #[inline]
    pub unsafe fn latin1_af_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_af_string())
    }

    #[inline]
    pub unsafe fn latin1_b0_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b0_string())
    }

    #[inline]
    pub unsafe fn latin1_b1_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b1_string())
    }

    #[inline]
    pub unsafe fn latin1_b2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b2_string())
    }

    #[inline]
    pub unsafe fn latin1_b3_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b3_string())
    }

    #[inline]
    pub unsafe fn latin1_b4_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b4_string())
    }

    #[inline]
    pub unsafe fn latin1_b5_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b5_string())
    }

    #[inline]
    pub unsafe fn latin1_b6_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b6_string())
    }

    #[inline]
    pub unsafe fn latin1_b7_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b7_string())
    }

    #[inline]
    pub unsafe fn latin1_b8_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b8_string())
    }

    #[inline]
    pub unsafe fn latin1_b9_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_b9_string())
    }

    #[inline]
    pub unsafe fn latin1_ba_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ba_string())
    }

    #[inline]
    pub unsafe fn latin1_bb_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_bb_string())
    }

    #[inline]
    pub unsafe fn latin1_bc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_bc_string())
    }

    #[inline]
    pub unsafe fn latin1_bd_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_bd_string())
    }

    #[inline]
    pub unsafe fn latin1_be_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_be_string())
    }

    #[inline]
    pub unsafe fn latin1_bf_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_bf_string())
    }

    #[inline]
    pub unsafe fn latin1_c0_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c0_string())
    }

    #[inline]
    pub unsafe fn latin1_c1_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c1_string())
    }

    #[inline]
    pub unsafe fn latin1_c2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c2_string())
    }

    #[inline]
    pub unsafe fn latin1_c3_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c3_string())
    }

    #[inline]
    pub unsafe fn latin1_c4_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c4_string())
    }

    #[inline]
    pub unsafe fn latin1_c5_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c5_string())
    }

    #[inline]
    pub unsafe fn latin1_c6_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c6_string())
    }

    #[inline]
    pub unsafe fn latin1_c7_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c7_string())
    }

    #[inline]
    pub unsafe fn latin1_c8_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c8_string())
    }

    #[inline]
    pub unsafe fn latin1_c9_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_c9_string())
    }

    #[inline]
    pub unsafe fn latin1_ca_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ca_string())
    }

    #[inline]
    pub unsafe fn latin1_cb_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_cb_string())
    }

    #[inline]
    pub unsafe fn latin1_cc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_cc_string())
    }

    #[inline]
    pub unsafe fn latin1_cd_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_cd_string())
    }

    #[inline]
    pub unsafe fn latin1_ce_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ce_string())
    }

    #[inline]
    pub unsafe fn latin1_cf_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_cf_string())
    }

    #[inline]
    pub unsafe fn latin1_d0_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d0_string())
    }

    #[inline]
    pub unsafe fn latin1_d1_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d1_string())
    }

    #[inline]
    pub unsafe fn latin1_d2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d2_string())
    }

    #[inline]
    pub unsafe fn latin1_d3_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d3_string())
    }

    #[inline]
    pub unsafe fn latin1_d4_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d4_string())
    }

    #[inline]
    pub unsafe fn latin1_d5_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d5_string())
    }

    #[inline]
    pub unsafe fn latin1_d6_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d6_string())
    }

    #[inline]
    pub unsafe fn latin1_d7_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d7_string())
    }

    #[inline]
    pub unsafe fn latin1_d8_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d8_string())
    }

    #[inline]
    pub unsafe fn latin1_d9_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_d9_string())
    }

    #[inline]
    pub unsafe fn latin1_da_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_da_string())
    }

    #[inline]
    pub unsafe fn latin1_db_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_db_string())
    }

    #[inline]
    pub unsafe fn latin1_dc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_dc_string())
    }

    #[inline]
    pub unsafe fn latin1_dd_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_dd_string())
    }

    #[inline]
    pub unsafe fn latin1_de_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_de_string())
    }

    #[inline]
    pub unsafe fn latin1_df_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_df_string())
    }

    #[inline]
    pub unsafe fn latin1_e0_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e0_string())
    }

    #[inline]
    pub unsafe fn latin1_e1_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e1_string())
    }

    #[inline]
    pub unsafe fn latin1_e2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e2_string())
    }

    #[inline]
    pub unsafe fn latin1_e3_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e3_string())
    }

    #[inline]
    pub unsafe fn latin1_e4_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e4_string())
    }

    #[inline]
    pub unsafe fn latin1_e5_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e5_string())
    }

    #[inline]
    pub unsafe fn latin1_e6_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e6_string())
    }

    #[inline]
    pub unsafe fn latin1_e7_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e7_string())
    }

    #[inline]
    pub unsafe fn latin1_e8_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e8_string())
    }

    #[inline]
    pub unsafe fn latin1_e9_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_e9_string())
    }

    #[inline]
    pub unsafe fn latin1_ea_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ea_string())
    }

    #[inline]
    pub unsafe fn latin1_eb_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_eb_string())
    }

    #[inline]
    pub unsafe fn latin1_ec_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ec_string())
    }

    #[inline]
    pub unsafe fn latin1_ed_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ed_string())
    }

    #[inline]
    pub unsafe fn latin1_ee_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ee_string())
    }

    #[inline]
    pub unsafe fn latin1_ef_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ef_string())
    }

    #[inline]
    pub unsafe fn latin1_f0_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f0_string())
    }

    #[inline]
    pub unsafe fn latin1_f1_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f1_string())
    }

    #[inline]
    pub unsafe fn latin1_f2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f2_string())
    }

    #[inline]
    pub unsafe fn latin1_f3_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f3_string())
    }

    #[inline]
    pub unsafe fn latin1_f4_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f4_string())
    }

    #[inline]
    pub unsafe fn latin1_f5_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f5_string())
    }

    #[inline]
    pub unsafe fn latin1_f6_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f6_string())
    }

    #[inline]
    pub unsafe fn latin1_f7_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f7_string())
    }

    #[inline]
    pub unsafe fn latin1_f8_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f8_string())
    }

    #[inline]
    pub unsafe fn latin1_f9_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_f9_string())
    }

    #[inline]
    pub unsafe fn latin1_fa_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_fa_string())
    }

    #[inline]
    pub unsafe fn latin1_fb_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_fb_string())
    }

    #[inline]
    pub unsafe fn latin1_fc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_fc_string())
    }

    #[inline]
    pub unsafe fn latin1_fd_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_fd_string())
    }

    #[inline]
    pub unsafe fn latin1_fe_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_fe_string())
    }

    #[inline]
    pub unsafe fn latin1_ff_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().latin1_ff_string())
    }

    #[inline]
    pub unsafe fn length_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().length_string())
    }

    #[inline]
    pub unsafe fn less_precision_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().less_precision_string())
    }

    #[inline]
    pub unsafe fn less_than_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().less_than_string())
    }

    #[inline]
    pub unsafe fn let_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().let_string())
    }

    #[inline]
    pub unsafe fn letter_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().letter_string())
    }

    #[inline]
    pub unsafe fn line_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().line_string())
    }

    #[inline]
    pub unsafe fn linear_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().linear_string())
    }

    #[inline]
    pub unsafe fn list_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().list_string())
    }

    #[inline]
    pub unsafe fn literal_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().literal_string())
    }

    #[inline]
    pub unsafe fn load_handler1_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().load_handler1_map())
    }

    #[inline]
    pub unsafe fn load_handler2_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().load_handler2_map())
    }

    #[inline]
    pub unsafe fn load_handler3_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().load_handler3_map())
    }

    #[inline]
    pub unsafe fn load_handler4_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().load_handler4_map())
    }

    #[inline]
    pub unsafe fn load_handler5_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().load_handler5_map())
    }

    #[inline]
    pub unsafe fn locale_matcher_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().locale_matcher_string())
    }

    #[inline]
    pub unsafe fn locale_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().locale_string())
    }

    #[inline]
    pub unsafe fn long_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().long_string())
    }

    #[inline]
    pub unsafe fn loose_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().loose_string())
    }

    #[inline]
    pub unsafe fn lower_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().lower_string())
    }

    #[inline]
    pub unsafe fn ltr_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ltr_string())
    }

    #[inline]
    pub unsafe fn m_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().m_string_2())
    }

    #[inline]
    pub unsafe fn many_closures_cell(&self) -> Handle_2<FeedbackCell> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().many_closures_cell())
    }

    #[inline]
    pub unsafe fn many_closures_cell_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().many_closures_cell_map())
    }

    #[inline]
    pub unsafe fn match_all_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().match_all_symbol())
    }

    #[inline]
    pub unsafe fn match_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().match_symbol())
    }

    #[inline]
    pub unsafe fn max_byte_length_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().max_byte_length_string())
    }

    #[inline]
    pub unsafe fn max_safe_integer(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().max_safe_integer())
    }

    #[inline]
    pub unsafe fn max_uint_32(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().max_uint_32())
    }

    #[inline]
    pub unsafe fn maximum_fraction_digits_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().maximum_fraction_digits_string())
    }

    #[inline]
    pub unsafe fn maximum_significant_digits_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().maximum_significant_digits_string())
    }

    #[inline]
    pub unsafe fn medium_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().medium_string())
    }

    #[inline]
    pub unsafe fn mega_dom_handler_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().mega_dom_handler_map())
    }

    #[inline]
    pub unsafe fn mega_dom_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().mega_dom_symbol())
    }

    #[inline]
    pub unsafe fn megamorphic_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().megamorphic_symbol())
    }

    #[inline]
    pub unsafe fn merge_fields_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().merge_fields_string())
    }

    #[inline]
    pub unsafe fn message_object_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().message_object_map())
    }

    #[inline]
    pub unsafe fn message_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().message_string())
    }

    #[inline]
    pub unsafe fn meta_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().meta_map())
    }

    #[inline]
    pub unsafe fn meta_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().meta_string())
    }

    #[inline]
    pub unsafe fn microsecond_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().microsecond_string())
    }

    #[inline]
    pub unsafe fn microseconds_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().microseconds_display_string())
    }

    #[inline]
    pub unsafe fn microseconds_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().microseconds_string())
    }

    #[inline]
    pub unsafe fn millisecond_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().millisecond_string())
    }

    #[inline]
    pub unsafe fn milliseconds_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().milliseconds_display_string())
    }

    #[inline]
    pub unsafe fn milliseconds_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().milliseconds_string())
    }

    #[inline]
    pub unsafe fn min2_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().min2_string())
    }

    #[inline]
    pub unsafe fn minimal_days_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minimal_days_string())
    }

    #[inline]
    pub unsafe fn minimum_fraction_digits_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minimum_fraction_digits_string())
    }

    #[inline]
    pub unsafe fn minimum_integer_digits_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minimum_integer_digits_string())
    }

    #[inline]
    pub unsafe fn minimum_significant_digits_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minimum_significant_digits_string())
    }

    #[inline]
    pub unsafe fn minus_sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minus_sign_string())
    }

    #[inline]
    pub unsafe fn minus_0(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minus_0())
    }

    #[inline]
    pub unsafe fn minus_infinity_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minus_infinity_string())
    }

    #[inline]
    pub unsafe fn minus_infinity_value(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minus_infinity_value())
    }

    #[inline]
    pub unsafe fn minus_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minus_string())
    }

    #[inline]
    pub unsafe fn minus_zero_value(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minus_zero_value())
    }

    #[inline]
    pub unsafe fn minute_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minute_string())
    }

    #[inline]
    pub unsafe fn minutes_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minutes_display_string())
    }

    #[inline]
    pub unsafe fn minutes_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().minutes_string())
    }

    #[inline]
    pub unsafe fn module_info_entry_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().module_info_entry_map())
    }

    #[inline]
    pub unsafe fn module_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().module_info_map())
    }

    #[inline]
    pub unsafe fn module_request_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().module_request_map())
    }

    #[inline]
    pub unsafe fn month_code_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().month_code_string())
    }

    #[inline]
    pub unsafe fn month_day_from_fields_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().month_day_from_fields_string())
    }

    #[inline]
    pub unsafe fn month_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().month_string())
    }

    #[inline]
    pub unsafe fn months_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().months_display_string())
    }

    #[inline]
    pub unsafe fn months_in_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().months_in_year_string())
    }

    #[inline]
    pub unsafe fn months_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().months_string())
    }

    #[inline]
    pub unsafe fn more_precision_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().more_precision_string())
    }

    #[inline]
    pub unsafe fn multiline_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().multiline_string())
    }

    #[inline]
    pub unsafe fn n_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().n_string_2())
    }

    #[inline]
    pub unsafe fn name_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().name_dictionary_map())
    }

    #[inline]
    pub unsafe fn name_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().name_string())
    }

    #[inline]
    pub unsafe fn name_to_index_hash_table_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().name_to_index_hash_table_map())
    }

    #[inline]
    pub unsafe fn nan_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nan_string_2())
    }

    #[inline]
    pub unsafe fn nan_value(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nan_value())
    }

    #[inline]
    pub unsafe fn nanosecond_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nanosecond_string())
    }

    #[inline]
    pub unsafe fn nanoseconds_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nanoseconds_display_string())
    }

    #[inline]
    pub unsafe fn nanoseconds_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nanoseconds_string())
    }

    #[inline]
    pub unsafe fn narrow_symbol_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().narrow_symbol_string())
    }

    #[inline]
    pub unsafe fn narrow_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().narrow_string())
    }

    #[inline]
    pub unsafe fn native_context_index_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().native_context_index_symbol())
    }

    #[inline]
    pub unsafe fn native_scope_info(&self) -> Handle_2<ScopeInfo> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().native_scope_info())
    }

    #[inline]
    pub unsafe fn native_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().native_string())
    }

    #[inline]
    pub unsafe fn negative_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().negative_string())
    }

    #[inline]
    pub unsafe fn never_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().never_string())
    }

    #[inline]
    pub unsafe fn next_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().next_string())
    }

    #[inline]
    pub unsafe fn nine_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nine_string())
    }

    #[inline]
    pub unsafe fn no_closures_cell_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().no_closures_cell_map())
    }

    #[inline]
    pub unsafe fn none_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().none_string())
    }

    #[inline]
    pub unsafe fn nonextensible_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().nonextensible_symbol())
    }

    #[inline]
    pub unsafe fn noop_indexed_interceptor_info(&self) -> Handle_2<InterceptorInfo> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().noop_indexed_interceptor_info())
    }

    #[inline]
    pub unsafe fn noop_named_interceptor_info(&self) -> Handle_2<InterceptorInfo> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().noop_named_interceptor_info())
    }

    #[inline]
    pub unsafe fn normal_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().normal_string())
    }

    #[inline]
    pub unsafe fn not_equal_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().not_equal_string())
    }

    #[inline]
    pub unsafe fn not_mapped_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().not_mapped_symbol())
    }

    #[inline]
    pub unsafe fn notation_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().notation_string())
    }

    #[inline]
    pub unsafe fn null_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().null_map())
    }

    #[inline]
    pub unsafe fn null_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().null_string())
    }

    #[inline]
    pub unsafe fn null_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().null_to_string())
    }

    #[inline]
    pub unsafe fn null_value(&self) -> Handle_2<Null> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().null_value())
    }

    #[inline]
    pub unsafe fn number_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().number_dictionary_map())
    }

    #[inline]
    pub unsafe fn number_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().number_string_2())
    }

    #[inline]
    pub unsafe fn number_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().number_to_string())
    }

    #[inline]
    pub unsafe fn numbering_system_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().numbering_system_string())
    }

    #[inline]
    pub unsafe fn numbering_systems_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().numbering_systems_string())
    }

    #[inline]
    pub unsafe fn numeric_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().numeric_string())
    }

    #[inline]
    pub unsafe fn o_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().o_string_2())
    }

    #[inline]
    pub unsafe fn object_boilerplate_description_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().object_boilerplate_description_map())
    }

    #[inline]
    pub unsafe fn object_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().object_string_2())
    }

    #[inline]
    pub unsafe fn object_template_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().object_template_info_map())
    }

    #[inline]
    pub unsafe fn object_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().object_to_string())
    }

    #[inline]
    pub unsafe fn offset_nanoseconds_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().offset_nanoseconds_string())
    }

    #[inline]
    pub unsafe fn offset_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().offset_string())
    }

    #[inline]
    pub unsafe fn ok_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ok_string())
    }

    #[inline]
    pub unsafe fn on_heap_basic_block_profiler_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().on_heap_basic_block_profiler_data_map())
    }

    #[inline]
    pub unsafe fn one_closure_cell_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().one_closure_cell_map())
    }

    #[inline]
    pub unsafe fn one_pointer_filler_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().one_pointer_filler_map())
    }

    #[inline]
    pub unsafe fn one_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().one_string())
    }

    #[inline]
    pub unsafe fn open_brace_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().open_brace_string())
    }

    #[inline]
    pub unsafe fn open_bracket_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().open_bracket_string())
    }

    #[inline]
    pub unsafe fn open_parenthesis_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().open_parenthesis_string())
    }

    #[inline]
    pub unsafe fn optimized_out(&self) -> Handle_2<OptimizedOut> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().optimized_out())
    }

    #[inline]
    pub unsafe fn ordered_hash_map_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ordered_hash_map_map())
    }

    #[inline]
    pub unsafe fn ordered_hash_set_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ordered_hash_set_map())
    }

    #[inline]
    pub unsafe fn ordered_name_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ordered_name_dictionary_map())
    }

    #[inline]
    pub unsafe fn ordinal_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().ordinal_string())
    }

    #[inline]
    pub unsafe fn other_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().other_string())
    }

    #[inline]
    pub unsafe fn overflow_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().overflow_string())
    }

    #[inline]
    pub unsafe fn own_keys_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().own_keys_string())
    }

    #[inline]
    pub unsafe fn p_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().p_string_2())
    }

    #[inline]
    pub unsafe fn percent_sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().percent_sign_string())
    }

    #[inline]
    pub unsafe fn percent_sign_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().percent_sign_string_2())
    }

    #[inline]
    pub unsafe fn percent_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().percent_string())
    }

    #[inline]
    pub unsafe fn pipe_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().pipe_string())
    }

    #[inline]
    pub unsafe fn plain_date_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().plain_date_string())
    }

    #[inline]
    pub unsafe fn plain_time_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().plain_time_string())
    }

    #[inline]
    pub unsafe fn plus_sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().plus_sign_string())
    }

    #[inline]
    pub unsafe fn plus_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().plus_string())
    }

    #[inline]
    pub unsafe fn position_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().position_string())
    }

    #[inline]
    pub unsafe fn preallocated_number_string_table(&self) -> Handle_2<FixedArray> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().preallocated_number_string_table())
    }

    #[inline]
    pub unsafe fn preparse_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().preparse_data_map())
    }

    #[inline]
    pub unsafe fn prevent_extensions_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().prevent_extensions_string())
    }

    #[inline]
    pub unsafe fn private_constructor_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().private_constructor_string())
    }

    #[inline]
    pub unsafe fn promise_awaited_by_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_awaited_by_symbol())
    }

    #[inline]
    pub unsafe fn promise_capability_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_capability_map())
    }

    #[inline]
    pub unsafe fn promise_debug_message_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_debug_message_symbol())
    }

    #[inline]
    pub unsafe fn promise_forwarding_handler_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_forwarding_handler_symbol())
    }

    #[inline]
    pub unsafe fn promise_fulfill_reaction_job_task_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_fulfill_reaction_job_task_map())
    }

    #[inline]
    pub unsafe fn promise_handled_by_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_handled_by_symbol())
    }

    #[inline]
    pub unsafe fn promise_hole_value(&self) -> Handle_2<PromiseHole> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_hole_value())
    }

    #[inline]
    pub unsafe fn promise_reaction_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_reaction_map())
    }

    #[inline]
    pub unsafe fn promise_reject_reaction_job_task_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_reject_reaction_job_task_map())
    }

    #[inline]
    pub unsafe fn promise_resolve_thenable_job_task_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_resolve_thenable_job_task_map())
    }

    #[inline]
    pub unsafe fn promise_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().promise_string_2())
    }

    #[inline]
    pub unsafe fn property_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().property_array_map())
    }

    #[inline]
    pub unsafe fn property_cell_hole_value(&self) -> Handle_2<PropertyCellHole> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().property_cell_hole_value())
    }

    #[inline]
    pub unsafe fn property_descriptor_object_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().property_descriptor_object_map())
    }

    #[inline]
    pub unsafe fn protected_fixed_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().protected_fixed_array_map())
    }

    #[inline]
    pub unsafe fn protected_weak_fixed_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().protected_weak_fixed_array_map())
    }

    #[inline]
    pub unsafe fn proto_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().proto_string())
    }

    #[inline]
    pub unsafe fn prototype_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().prototype_info_map())
    }

    #[inline]
    pub unsafe fn prototype_shared_closure_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().prototype_shared_closure_info_map())
    }

    #[inline]
    pub unsafe fn prototype_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().prototype_string())
    }

    #[inline]
    pub unsafe fn proxy_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().proxy_string_2())
    }

    #[inline]
    pub unsafe fn q_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().q_string_2())
    }

    #[inline]
    pub unsafe fn quarter_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().quarter_string())
    }

    #[inline]
    pub unsafe fn query_colon_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().query_colon_string())
    }

    #[inline]
    pub unsafe fn question_mark_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().question_mark_string())
    }

    #[inline]
    pub unsafe fn r_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().r_string_2())
    }

    #[inline]
    pub unsafe fn raw_json_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().raw_json_string())
    }

    #[inline]
    pub unsafe fn raw_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().raw_string())
    }

    #[inline]
    pub unsafe fn read_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().read_string())
    }

    #[inline]
    pub unsafe fn regexp_boilerplate_description_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_boilerplate_description_map())
    }

    #[inline]
    pub unsafe fn regexp_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_data_map())
    }

    #[inline]
    pub unsafe fn regexp_data_wrapper_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_data_wrapper_map())
    }

    #[inline]
    pub unsafe fn regexp_match_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_match_info_map())
    }

    #[inline]
    pub unsafe fn regexp_result_regexp_input_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_result_regexp_input_symbol())
    }

    #[inline]
    pub unsafe fn regexp_result_regexp_last_index_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_result_regexp_last_index_symbol())
    }

    #[inline]
    pub unsafe fn regexp_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().regexp_to_string())
    }

    #[inline]
    pub unsafe fn region_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().region_string())
    }

    #[inline]
    pub unsafe fn registered_symbol_table_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().registered_symbol_table_map())
    }

    #[inline]
    pub unsafe fn reject_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().reject_string())
    }

    #[inline]
    pub unsafe fn related_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().related_year_string())
    }

    #[inline]
    pub unsafe fn relative_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().relative_to_string())
    }

    #[inline]
    pub unsafe fn replace_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().replace_symbol())
    }

    #[inline]
    pub unsafe fn resizable_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().resizable_string())
    }

    #[inline]
    pub unsafe fn resolve_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().resolve_string())
    }

    #[inline]
    pub unsafe fn return_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().return_string())
    }

    #[inline]
    pub unsafe fn revoke_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().revoke_string())
    }

    #[inline]
    pub unsafe fn rounding_increment_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().rounding_increment_string())
    }

    #[inline]
    pub unsafe fn rounding_mode_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().rounding_mode_string())
    }

    #[inline]
    pub unsafe fn rounding_priority_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().rounding_priority_string())
    }

    #[inline]
    pub unsafe fn rtl_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().rtl_string())
    }

    #[inline]
    pub unsafe fn s_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().s_string_2())
    }

    #[inline]
    pub unsafe fn scientific_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().scientific_string())
    }

    #[inline]
    pub unsafe fn scope_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().scope_info_map())
    }

    #[inline]
    pub unsafe fn script_context_table_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().script_context_table_map())
    }

    #[inline]
    pub unsafe fn script_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().script_map())
    }

    #[inline]
    pub unsafe fn script_or_module_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().script_or_module_map())
    }

    #[inline]
    pub unsafe fn script_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().script_string_2())
    }

    #[inline]
    pub unsafe fn sealed_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sealed_symbol())
    }

    #[inline]
    pub unsafe fn search_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().search_symbol())
    }

    #[inline]
    pub unsafe fn second_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().second_string())
    }

    #[inline]
    pub unsafe fn seconds_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().seconds_display_string())
    }

    #[inline]
    pub unsafe fn seconds_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().seconds_string())
    }

    #[inline]
    pub unsafe fn segment_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().segment_string())
    }

    #[inline]
    pub unsafe fn self_reference_marker(&self) -> Handle_2<SelfReferenceMarker> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().self_reference_marker())
    }

    #[inline]
    pub unsafe fn semicolon_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().semicolon_string())
    }

    #[inline]
    pub unsafe fn sensitivity_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sensitivity_string())
    }

    #[inline]
    pub unsafe fn sentence_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sentence_string())
    }

    #[inline]
    pub unsafe fn sep_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sep_string())
    }

    #[inline]
    pub unsafe fn seq_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().seq_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn seq_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().seq_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn set_prototype_of_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().set_prototype_of_string())
    }

    #[inline]
    pub unsafe fn set_space_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().set_space_string())
    }

    #[inline]
    pub unsafe fn set_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().set_string_2())
    }

    #[inline]
    pub unsafe fn seven_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().seven_string())
    }

    #[inline]
    pub unsafe fn shadow_realm_scope_info(&self) -> Handle_2<ScopeInfo> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shadow_realm_scope_info())
    }

    #[inline]
    pub unsafe fn shared_external_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_external_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn shared_external_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_external_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn shared_function_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_function_info_map())
    }

    #[inline]
    pub unsafe fn shared_function_info_wrapper_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_function_info_wrapper_map())
    }

    #[inline]
    pub unsafe fn shared_seq_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_seq_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn shared_seq_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_seq_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn shared_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_string())
    }

    #[inline]
    pub unsafe fn shared_uncached_external_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_uncached_external_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn shared_uncached_external_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().shared_uncached_external_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn short_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().short_string())
    }

    #[inline]
    pub unsafe fn sign_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sign_display_string())
    }

    #[inline]
    pub unsafe fn sign_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sign_string())
    }

    #[inline]
    pub unsafe fn simple_name_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().simple_name_dictionary_map())
    }

    #[inline]
    pub unsafe fn simple_number_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().simple_number_dictionary_map())
    }

    #[inline]
    pub unsafe fn single_quote_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().single_quote_string())
    }

    #[inline]
    pub unsafe fn six_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().six_string())
    }

    #[inline]
    pub unsafe fn size_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().size_string())
    }

    #[inline]
    pub unsafe fn slash_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().slash_string())
    }

    #[inline]
    pub unsafe fn sliced_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sliced_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn sliced_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sliced_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn sloppy_arguments_elements_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sloppy_arguments_elements_map())
    }

    #[inline]
    pub unsafe fn small_ordered_hash_map_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().small_ordered_hash_map_map())
    }

    #[inline]
    pub unsafe fn small_ordered_hash_set_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().small_ordered_hash_set_map())
    }

    #[inline]
    pub unsafe fn small_ordered_name_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().small_ordered_name_dictionary_map())
    }

    #[inline]
    pub unsafe fn smallest_unit_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().smallest_unit_string())
    }

    #[inline]
    pub unsafe fn smi_max_value_plus_one(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().smi_max_value_plus_one())
    }

    #[inline]
    pub unsafe fn smi_min_value(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().smi_min_value())
    }

    #[inline]
    pub unsafe fn sort_state_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sort_state_map())
    }

    #[inline]
    pub unsafe fn source_text_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().source_text_string())
    }

    #[inline]
    pub unsafe fn source_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().source_string())
    }

    #[inline]
    pub unsafe fn source_text_module_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().source_text_module_map())
    }

    #[inline]
    pub unsafe fn space_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().space_string())
    }

    #[inline]
    pub unsafe fn species_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().species_symbol())
    }

    #[inline]
    pub unsafe fn split_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().split_symbol())
    }

    #[inline]
    pub unsafe fn stack_trace_limit_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().stack_trace_limit_string())
    }

    #[inline]
    pub unsafe fn stack_frame_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().stack_frame_info_map())
    }

    #[inline]
    pub unsafe fn stack_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().stack_string())
    }

    #[inline]
    pub unsafe fn stack_trace_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().stack_trace_info_map())
    }

    #[inline]
    pub unsafe fn stale_register(&self) -> Handle_2<StaleRegister> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().stale_register())
    }

    #[inline]
    pub unsafe fn standard_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().standard_string())
    }

    #[inline]
    pub unsafe fn start_range_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().start_range_string())
    }

    #[inline]
    pub unsafe fn static_initializer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().static_initializer_string())
    }

    #[inline]
    pub unsafe fn sticky_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().sticky_string())
    }

    #[inline]
    pub unsafe fn store_handler0_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().store_handler0_map())
    }

    #[inline]
    pub unsafe fn store_handler1_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().store_handler1_map())
    }

    #[inline]
    pub unsafe fn store_handler2_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().store_handler2_map())
    }

    #[inline]
    pub unsafe fn store_handler3_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().store_handler3_map())
    }

    #[inline]
    pub unsafe fn strict_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().strict_string())
    }

    #[inline]
    pub unsafe fn string_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().string_string_2())
    }

    #[inline]
    pub unsafe fn string_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().string_to_string())
    }

    #[inline]
    pub unsafe fn strip_if_integer_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().strip_if_integer_string())
    }

    #[inline]
    pub unsafe fn style_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().style_string())
    }

    #[inline]
    pub unsafe fn suppressed_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().suppressed_string())
    }

    #[inline]
    pub unsafe fn swiss_name_dictionary_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().swiss_name_dictionary_map())
    }

    #[inline]
    pub unsafe fn symbol_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_map())
    }

    #[inline]
    pub unsafe fn symbol_species_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_species_string_2())
    }

    #[inline]
    pub unsafe fn symbol_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().symbol_string_2())
    }

    #[inline]
    pub unsafe fn synthetic_module_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().synthetic_module_map())
    }

    #[inline]
    pub unsafe fn t_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().t_string_2())
    }

    #[inline]
    pub unsafe fn target_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().target_string())
    }

    #[inline]
    pub unsafe fn tdz_hole_value(&self) -> Handle_2<TdzHole> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().tdz_hole_value())
    }

    #[inline]
    pub unsafe fn template_literal_function_literal_id_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().template_literal_function_literal_id_symbol())
    }

    #[inline]
    pub unsafe fn template_literal_slot_id_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().template_literal_slot_id_symbol())
    }

    #[inline]
    pub unsafe fn template_object_description_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().template_object_description_map())
    }

    #[inline]
    pub unsafe fn term_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().term_string())
    }

    #[inline]
    pub unsafe fn termination_exception(&self) -> Handle_2<TerminationException> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().termination_exception())
    }

    #[inline]
    pub unsafe fn text_info_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().text_info_string())
    }

    #[inline]
    pub unsafe fn the_hole_value(&self) -> Handle_2<TheHole> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().the_hole_value())
    }

    #[inline]
    pub unsafe fn then_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().then_string())
    }

    #[inline]
    pub unsafe fn thin_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().thin_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn thin_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().thin_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn this_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().this_string())
    }

    #[inline]
    pub unsafe fn three_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().three_string())
    }

    #[inline]
    pub unsafe fn throw_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().throw_string())
    }

    #[inline]
    pub unsafe fn tilde_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().tilde_string())
    }

    #[inline]
    pub unsafe fn time_style_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().time_style_string())
    }

    #[inline]
    pub unsafe fn time_zone_id_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().time_zone_id_string())
    }

    #[inline]
    pub unsafe fn time_zone_name_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().time_zone_name_string())
    }

    #[inline]
    pub unsafe fn time_zone_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().time_zone_string())
    }

    #[inline]
    pub unsafe fn time_zones_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().time_zones_string())
    }

    #[inline]
    pub unsafe fn timed_out_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().timed_out_string())
    }

    #[inline]
    pub unsafe fn to_json_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().to_json_string())
    }

    #[inline]
    pub unsafe fn to_string_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().to_string_string())
    }

    #[inline]
    pub unsafe fn to_primitive_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().to_primitive_symbol())
    }

    #[inline]
    pub unsafe fn to_string_tag_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().to_string_tag_symbol())
    }

    #[inline]
    pub unsafe fn total_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().total_string())
    }

    #[inline]
    pub unsafe fn trailing_zero_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().trailing_zero_display_string())
    }

    #[inline]
    pub unsafe fn transition_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().transition_array_map())
    }

    #[inline]
    pub unsafe fn true_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().true_string())
    }

    #[inline]
    pub unsafe fn true_value(&self) -> Handle_2<True> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().true_value())
    }

    #[inline]
    pub unsafe fn trunc_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().trunc_string())
    }

    #[inline]
    pub unsafe fn trusted_byte_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().trusted_byte_array_map())
    }

    #[inline]
    pub unsafe fn trusted_fixed_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().trusted_fixed_array_map())
    }

    #[inline]
    pub unsafe fn trusted_foreign_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().trusted_foreign_map())
    }

    #[inline]
    pub unsafe fn trusted_weak_fixed_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().trusted_weak_fixed_array_map())
    }

    #[inline]
    pub unsafe fn tuple2_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().tuple2_map())
    }

    #[inline]
    pub unsafe fn turbofan_bitset_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turbofan_bitset_type_map())
    }

    #[inline]
    pub unsafe fn turbofan_heap_constant_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turbofan_heap_constant_type_map())
    }

    #[inline]
    pub unsafe fn turbofan_other_number_constant_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turbofan_other_number_constant_type_map())
    }

    #[inline]
    pub unsafe fn turbofan_range_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turbofan_range_type_map())
    }

    #[inline]
    pub unsafe fn turbofan_union_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turbofan_union_type_map())
    }

    #[inline]
    pub unsafe fn turboshaft_float64range_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turboshaft_float64range_type_map())
    }

    #[inline]
    pub unsafe fn turboshaft_float64set_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turboshaft_float64set_type_map())
    }

    #[inline]
    pub unsafe fn turboshaft_word32range_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turboshaft_word32range_type_map())
    }

    #[inline]
    pub unsafe fn turboshaft_word32set_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turboshaft_word32set_type_map())
    }

    #[inline]
    pub unsafe fn turboshaft_word64range_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turboshaft_word64range_type_map())
    }

    #[inline]
    pub unsafe fn turboshaft_word64set_type_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().turboshaft_word64set_type_map())
    }

    #[inline]
    pub unsafe fn two_digit_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().two_digit_string())
    }

    #[inline]
    pub unsafe fn two_pointer_filler_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().two_pointer_filler_map())
    }

    #[inline]
    pub unsafe fn two_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().two_string())
    }

    #[inline]
    pub unsafe fn type_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().type_string())
    }

    #[inline]
    pub unsafe fn u_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().u_string_2())
    }

    #[inline]
    pub unsafe fn uncached_external_internalized_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(
            self.isolate().roots_table().uncached_external_internalized_one_byte_string_map(),
        )
    }

    #[inline]
    pub unsafe fn uncached_external_internalized_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(
            self.isolate().roots_table().uncached_external_internalized_two_byte_string_map(),
        )
    }

    #[inline]
    pub unsafe fn uncached_external_one_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uncached_external_one_byte_string_map())
    }

    #[inline]
    pub unsafe fn uncached_external_two_byte_string_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uncached_external_two_byte_string_map())
    }

    #[inline]
    pub unsafe fn uncompiled_data_with_preparse_data_and_job_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uncompiled_data_with_preparse_data_and_job_map())
    }

    #[inline]
    pub unsafe fn uncompiled_data_with_preparse_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uncompiled_data_with_preparse_data_map())
    }

    #[inline]
    pub unsafe fn uncompiled_data_without_preparse_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uncompiled_data_without_preparse_data_map())
    }

    #[inline]
    pub unsafe fn uncompiled_data_without_preparse_data_with_job_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(
            self.isolate().roots_table().uncompiled_data_without_preparse_data_with_job_map(),
        )
    }

    #[inline]
    pub unsafe fn undefined_context_cell(&self) -> Handle_2<ContextCell> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().undefined_context_cell())
    }

    #[inline]
    pub unsafe fn undefined_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().undefined_map())
    }

    #[inline]
    pub unsafe fn undefined_nan_value(&self) -> Handle_2<HeapNumber> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().undefined_nan_value())
    }

    #[inline]
    pub unsafe fn undefined_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().undefined_string())
    }

    #[inline]
    pub unsafe fn undefined_to_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().undefined_to_string())
    }

    #[inline]
    pub unsafe fn undefined_value(&self) -> Handle_2<Undefined> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().undefined_value())
    }

    #[inline]
    pub unsafe fn underscore_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().underscore_string())
    }

    #[inline]
    pub unsafe fn unicode_sets_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().unicode_sets_string())
    }

    #[inline]
    pub unsafe fn unicode_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().unicode_string())
    }

    #[inline]
    pub unsafe fn uninitialized_heap_number_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uninitialized_heap_number_map())
    }

    #[inline]
    pub unsafe fn uninitialized_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uninitialized_symbol())
    }

    #[inline]
    pub unsafe fn uninitialized_value(&self) -> Handle_2<UninitializedHole> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().uninitialized_value())
    }

    #[inline]
    pub unsafe fn unit_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().unit_display_string())
    }

    #[inline]
    pub unsafe fn unit_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().unit_string())
    }

    #[inline]
    pub unsafe fn unknown_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().unknown_string())
    }

    #[inline]
    pub unsafe fn unscopables_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().unscopables_symbol())
    }

    #[inline]
    pub unsafe fn upper_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().upper_string())
    }

    #[inline]
    pub unsafe fn usage_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().usage_string())
    }

    #[inline]
    pub unsafe fn use_grouping_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().use_grouping_string())
    }

    #[inline]
    pub unsafe fn v_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().v_string_2())
    }

    #[inline]
    pub unsafe fn value_of_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().value_of_string())
    }

    #[inline]
    pub unsafe fn value_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().value_string())
    }

    #[inline]
    pub unsafe fn variants_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().variants_string())
    }

    #[inline]
    pub unsafe fn w_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().w_string_2())
    }

    #[inline]
    pub unsafe fn wasm_capi_function_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_capi_function_data_map())
    }

    #[inline]
    pub unsafe fn wasm_continuation_object_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_continuation_object_map())
    }

    #[inline]
    pub unsafe fn wasm_cross_instance_call_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_cross_instance_call_symbol())
    }

    #[inline]
    pub unsafe fn wasm_debug_proxy_cache_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_debug_proxy_cache_symbol())
    }

    #[inline]
    pub unsafe fn wasm_debug_proxy_names_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_debug_proxy_names_symbol())
    }

    #[inline]
    pub unsafe fn wasm_dispatch_table_for_imports_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_dispatch_table_for_imports_map())
    }

    #[inline]
    pub unsafe fn wasm_dispatch_table_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_dispatch_table_map())
    }

    #[inline]
    pub unsafe fn wasm_exception_tag_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_exception_tag_map())
    }

    #[inline]
    pub unsafe fn wasm_exception_tag_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_exception_tag_symbol())
    }

    #[inline]
    pub unsafe fn wasm_exception_values_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_exception_values_symbol())
    }

    #[inline]
    pub unsafe fn wasm_exported_function_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_exported_function_data_map())
    }

    #[inline]
    pub unsafe fn wasm_fast_api_call_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_fast_api_call_data_map())
    }

    #[inline]
    pub unsafe fn wasm_func_ref_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_func_ref_map())
    }

    #[inline]
    pub unsafe fn wasm_import_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_import_data_map())
    }

    #[inline]
    pub unsafe fn wasm_internal_function_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_internal_function_map())
    }

    #[inline]
    pub unsafe fn wasm_null(&self) -> Handle_2<WasmNull> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_null())
    }

    #[inline]
    pub unsafe fn wasm_null_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_null_map())
    }

    #[inline]
    pub unsafe fn wasm_resume_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_resume_data_map())
    }

    #[inline]
    pub unsafe fn wasm_stack_object_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_stack_object_map())
    }

    #[inline]
    pub unsafe fn wasm_string_view_iter_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_string_view_iter_map())
    }

    #[inline]
    pub unsafe fn wasm_suspender_object_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_suspender_object_map())
    }

    #[inline]
    pub unsafe fn wasm_trusted_instance_data_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_trusted_instance_data_map())
    }

    #[inline]
    pub unsafe fn wasm_type_info_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_type_info_map())
    }

    #[inline]
    pub unsafe fn wasm_uncatchable_symbol(&self) -> Handle_2<Symbol> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().wasm_uncatchable_symbol())
    }

    #[inline]
    pub unsafe fn weak_array_list_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weak_array_list_map())
    }

    #[inline]
    pub unsafe fn weak_cell_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weak_cell_map())
    }

    #[inline]
    pub unsafe fn weak_fixed_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weak_fixed_array_map())
    }

    #[inline]
    pub unsafe fn weak_homomorphic_fixed_array_map(&self) -> Handle_2<Map> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weak_homomorphic_fixed_array_map())
    }

    #[inline]
    pub unsafe fn week_info_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().week_info_string())
    }

    #[inline]
    pub unsafe fn week_of_year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().week_of_year_string())
    }

    #[inline]
    pub unsafe fn week_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().week_string())
    }

    #[inline]
    pub unsafe fn weekday_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weekday_string())
    }

    #[inline]
    pub unsafe fn weekend_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weekend_string())
    }

    #[inline]
    pub unsafe fn weeks_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weeks_display_string())
    }

    #[inline]
    pub unsafe fn weeks_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().weeks_string())
    }

    #[inline]
    pub unsafe fn with_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().with_string())
    }

    #[inline]
    pub unsafe fn word_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().word_string())
    }

    #[inline]
    pub unsafe fn writable_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().writable_string())
    }

    #[inline]
    pub unsafe fn written_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().written_string())
    }

    #[inline]
    pub unsafe fn x_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().x_string_2())
    }

    #[inline]
    pub unsafe fn y_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().y_string_2())
    }

    #[inline]
    pub unsafe fn year_month_from_fields_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().year_month_from_fields_string())
    }

    #[inline]
    pub unsafe fn year_name_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().year_name_string())
    }

    #[inline]
    pub unsafe fn year_of_week_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().year_of_week_string())
    }

    #[inline]
    pub unsafe fn year_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().year_string())
    }

    #[inline]
    pub unsafe fn years_display_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().years_display_string())
    }

    #[inline]
    pub unsafe fn years_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().years_string())
    }

    #[inline]
    pub unsafe fn z_string_2(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().z_string_2())
    }

    #[inline]
    pub unsafe fn zero_string(&self) -> Handle_2<InternalizedString> {
        Handle_2::from_handle_read_only(self.isolate().roots_table().zero_string())
    }

    #[inline]
    pub unsafe fn api_private_symbol_table(&self) -> Handle_2<RegisteredSymbolTable> {
        handle_local_isolate(self.isolate().heap_mut().api_private_symbol_table(), self.isolate())
    }

    #[inline]
    pub unsafe fn api_symbol_table(&self) -> Handle_2<RegisteredSymbolTable> {
        handle_local_isolate(self.isolate().heap_mut().api_symbol_table(), self.isolate())
    }

    #[inline]
    pub unsafe fn arguments_iterator_accessor(&self) -> Handle_2<AccessorInfo> {
        handle_local_isolate(self.isolate().heap_mut().arguments_iterator_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn array_buffer_detaching_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().array_buffer_detaching_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn array_buffer_mutable_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().array_buffer_mutable_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().array_from_async_array_like_on_fulfilled_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().array_from_async_array_like_on_rejected_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().array_from_async_iterable_on_fulfilled_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().array_from_async_iterable_on_rejected_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn array_iterator_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().array_iterator_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn array_length_accessor(&self) -> Handle_2<AccessorInfo> {
        handle_local_isolate(self.isolate().heap_mut().array_length_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn array_species_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().array_species_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().async_disposable_stack_on_fulfilled_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().async_disposable_stack_on_rejected_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().async_dispose_from_sync_dispose_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().async_from_sync_iterator_close_sync_and_rethrow_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().async_function_await_reject_closure_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().async_function_await_resolve_closure_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().async_generator_await_reject_closure_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().async_generator_await_resolve_closure_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().async_generator_return_closed_reject_closure_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().async_generator_return_closed_resolve_closure_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().async_generator_return_resolve_closure_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().async_generator_yield_with_await_resolve_closure_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        &self,
    ) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().async_iterator_prototype_async_dispose_resolve_closure_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().async_iterator_value_unwrap_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn basic_block_profiling_data(&self) -> Handle_2<ArrayList> {
        handle_local_isolate(self.isolate().heap_mut().basic_block_profiling_data(), self.isolate())
    }

    #[inline]
    pub unsafe fn bound_function_length_accessor(&self) -> Handle_2<AccessorInfo> {
        handle_local_isolate(self.isolate().heap_mut().bound_function_length_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn bound_function_name_accessor(&self) -> Handle_2<AccessorInfo> {
        handle_local_isolate(self.isolate().heap_mut().bound_function_name_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn builtins_constants_table(&self) -> Handle_2<FixedArray> {
        handle_local_isolate(self.isolate().heap_mut().builtins_constants_table(), self.isolate())
    }

    #[inline]
    pub unsafe fn cached_bigint_divisor(&self) -> handles::Handle<Object> {
        handle_local_isolate(self.isolate().heap_mut().cached_bigint_divisor(), self.isolate())
    }

    #[inline]
    pub unsafe fn construct_stub_create_deopt_pc_offset(&self) -> handles::Handle<Smi> {
        handle_local_isolate(self.isolate().heap_mut().construct_stub_create_deopt_pc_offset(), self.isolate())
    }

    #[inline]
    pub unsafe fn construct_stub_invoke_deopt_pc_offset(&self) -> handles::Handle<Smi> {
        handle_local_isolate(self.isolate().heap_mut().construct_stub_invoke_deopt_pc_offset(), self.isolate())
    }

    #[inline]
    pub unsafe fn current_microtask(&self) -> Handle_2<HeapObject> {
        handle_local_isolate(self.isolate().heap_mut().current_microtask(), self.isolate())
    }

    #[inline]
    pub unsafe fn deopt_pc_offset_after_adapt_shadow_stack(&self) -> handles::Handle<Smi> {
        handle_local_isolate(self.isolate().heap_mut().deopt_pc_offset_after_adapt_shadow_stack(), self.isolate())
    }

    #[inline]
    pub unsafe fn detached_contexts(&self) -> Handle_2<WeakArrayList> {
        handle_local_isolate(self.isolate().heap_mut().detached_contexts(), self.isolate())
    }

    #[inline]
    pub unsafe fn double_string_cache(&self) -> Handle_2<DoubleStringCache> {
        handle_local_isolate(self.isolate().heap_mut().double_string_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn empty_protected_fixed_array(&self) -> Handle_2<ProtectedFixedArray> {
        handle_local_isolate(self.isolate().heap_mut().empty_protected_fixed_array(), self.isolate())
    }

    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array(&self) -> Handle_2<ProtectedWeakFixedArray> {
        handle_local_isolate(self.isolate().heap_mut().empty_protected_weak_fixed_array(), self.isolate())
    }

    #[inline]
    pub unsafe fn empty_script(&self) -> Handle_2<Script> {
        handle_local_isolate(self.isolate().heap_mut().empty_script(), self.isolate())
    }

    #[inline]
    pub unsafe fn empty_trusted_byte_array(&self) -> Handle_2<TrustedByteArray> {
        handle_local_isolate(self.isolate().heap_mut().empty_trusted_byte_array(), self.isolate())
    }

    #[inline]
    pub unsafe fn empty_trusted_fixed_array(&self) -> Handle_2<TrustedFixedArray> {
        handle_local_isolate(self.isolate().heap_mut().empty_trusted_fixed_array(), self.isolate())
    }

    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array(&self) -> Handle_2<TrustedWeakFixedArray> {
        handle_local_isolate(self.isolate().heap_mut().empty_trusted_weak_fixed_array(), self.isolate())
    }

    #[inline]
    pub unsafe fn empty_wasm_dispatch_table(&self) -> Handle_2<WasmDispatchTable> {
        handle_local_isolate(self.isolate().heap_mut().empty_wasm_dispatch_table(), self.isolate())
    }

    #[inline]
    pub unsafe fn error_stack_getter_fun_template(&self) -> Handle_2<FunctionTemplateInfo> {
        handle_local_isolate(self.isolate().heap_mut().error_stack_getter_fun_template(), self.isolate())
    }

    #[inline]
    pub unsafe fn error_stack_setter_fun_template(&self) -> Handle_2<FunctionTemplateInfo> {
        handle_local_isolate(self.isolate().heap_mut().error_stack_setter_fun_template(), self.isolate())
    }

    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools(&self) -> handles::Handle<Object> {
        handle_local_isolate(self.isolate().heap_mut().feedback_vectors_for_profiling_tools(), self.isolate())
    }

    #[inline]
    pub unsafe fn function_length_accessor(&self) -> Handle_2<AccessorInfo> {
        handle_local_isolate(self.isolate().heap_mut().function_length_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn function_name_accessor(&self) -> Handle_2<AccessorInfo> {
        handle_local_isolate(self.isolate().heap_mut().function_name_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(&self) -> Handle_2<AccessorInfo> {
        handle_local_isolate(self.isolate().heap_mut().function_prototype_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn functions_marked_for_disabled_eager_inlining(&self) -> handles::Handle<Object> {
        handle_local_isolate(self.isolate().heap_mut().functions_marked_for_disabled_eager_inlining(), self.isolate())
    }

    #[inline]
    pub unsafe fn functions_marked_for_manual_optimization(&self) -> handles::Handle<Object> {
        handle_local_isolate(self.isolate().heap_mut().functions_marked_for_manual_optimization(), self.isolate())
    }

    #[inline]
    pub unsafe fn interpreter_entry_return_pc_offset(&self) -> handles::Handle<Smi> {
        handle_local_isolate(self.isolate().heap_mut().interpreter_entry_return_pc_offset(), self.isolate())
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().is_concat_spreadable_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn js_to_wasm_wrappers(&self) -> Handle_2<ProtectedWeakFixedArray> {
        handle_local_isolate(self.isolate().heap_mut().js_to_wasm_wrappers(), self.isolate())
    }

    #[inline]
    pub unsafe fn last_debugging_id(&self) -> handles::Handle<Smi> {
        handle_local_isolate(self.isolate().heap_mut().last_debugging_id(), self.isolate())
    }

    #[inline]
    pub unsafe fn last_script_id(&self) -> handles::Handle<Smi> {
        handle_local_isolate(self.isolate().heap_mut().last_script_id(), self.isolate())
    }

    #[inline]
    pub unsafe fn last_stack_trace_id(&self) -> handles::Handle<Smi> {
        handle_local_isolate(self.isolate().heap_mut().last_stack_trace_id(), self.isolate())
    }

    #[inline]
    pub unsafe fn lazy_closure_accessor(&self) -> Handle_2<AccessorInfo> {
        handle_local_isolate(self.isolate().heap_mut().lazy_closure_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn locals_block_list_cache(&self) -> Handle_2<HeapObject> {
        handle_local_isolate(self.isolate().heap_mut().locals_block_list_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn map_iterator_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().map_iterator_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn materialized_objects(&self) -> Handle_2<FixedArray> {
        handle_local_isolate(self.isolate().heap_mut().materialized_objects(), self.isolate())
    }

    #[inline]
    pub unsafe fn mega_dom_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().mega_dom_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn message_listeners(&self) -> Handle_2<ArrayList> {
        handle_local_isolate(self.isolate().heap_mut().message_listeners(), self.isolate())
    }

    #[inline]
    pub unsafe fn module_namespace_property_accessor(&self) -> Handle_2<AccessorInfo> {
        handle_local_isolate(self.isolate().heap_mut().module_namespace_property_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn next_cached_bigint_divisor(&self) -> handles::Handle<Object> {
        handle_local_isolate(self.isolate().heap_mut().next_cached_bigint_divisor(), self.isolate())
    }

    #[inline]
    pub unsafe fn next_template_serial_number(&self) -> handles::Handle<Smi> {
        handle_local_isolate(self.isolate().heap_mut().next_template_serial_number(), self.isolate())
    }

    #[inline]
    pub unsafe fn no_date_time_configuration_change_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().no_date_time_configuration_change_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn no_elements_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().no_elements_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn no_profiling_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().no_profiling_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn no_undetectable_objects_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().no_undetectable_objects_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().number_string_not_regexp_like_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().promise_all_resolve_element_closure_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().promise_all_settled_reject_element_closure_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().promise_all_settled_resolve_element_closure_shared_fun(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().promise_any_reject_element_closure_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().promise_capability_default_reject_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().promise_capability_default_resolve_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().promise_catch_finally_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().promise_get_capabilities_executor_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_hook_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().promise_hook_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_resolve_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().promise_resolve_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_species_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().promise_species_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_then_finally_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().promise_then_finally_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_then_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().promise_then_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().promise_thrower_finally_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().promise_value_thunk_finally_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn proxy_revoke_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().proxy_revoke_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn public_symbol_table(&self) -> Handle_2<RegisteredSymbolTable> {
        handle_local_isolate(self.isolate().heap_mut().public_symbol_table(), self.isolate())
    }

    #[inline]
    pub unsafe fn regexp_match_global_atom_cache(&self) -> Handle_2<FixedArray> {
        handle_local_isolate(self.isolate().heap_mut().regexp_match_global_atom_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn regexp_multiple_cache(&self) -> Handle_2<FixedArray> {
        handle_local_isolate(self.isolate().heap_mut().regexp_multiple_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn regexp_species_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().regexp_species_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn regexp_split_cache(&self) -> Handle_2<FixedArray> {
        handle_local_isolate(self.isolate().heap_mut().regexp_split_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn script_list(&self) -> Handle_2<WeakArrayList> {
        handle_local_isolate(self.isolate().heap_mut().script_list(), self.isolate())
    }

    #[inline]
    pub unsafe fn serialized_global_proxy_sizes(&self) -> Handle_2<FixedArray> {
        handle_local_isolate(self.isolate().heap_mut().serialized_global_proxy_sizes(), self.isolate())
    }

    #[inline]
    pub unsafe fn serialized_objects(&self) -> Handle_2<HeapObject> {
        handle_local_isolate(self.isolate().heap_mut().serialized_objects(), self.isolate())
    }

    #[inline]
    pub unsafe fn set_iterator_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().set_iterator_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(self.isolate().heap_mut().shadow_realm_import_value_fulfilled_shared_fun(), self.isolate())
    }

    #[inline]
    pub unsafe fn shared_wasm_memories(&self) -> Handle_2<WeakArrayList> {
        handle_local_isolate(self.isolate().heap_mut().shared_wasm_memories(), self.isolate())
    }

    #[inline]
    pub unsafe fn short_string_cache(&self) -> Handle_2<FixedArray> {
        handle_local_isolate(self.isolate().heap_mut().short_string_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn smi_string_cache(&self) -> Handle_2<SmiStringCache> {
        handle_local_isolate(self.isolate().heap_mut().smi_string_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().source_text_module_execute_async_module_fulfilled_sfi(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi(&self) -> Handle_2<SharedFunctionInfo> {
        handle_local_isolate(
            self.isolate().heap_mut().source_text_module_execute_async_module_rejected_sfi(),
            self.isolate(),
        )
    }

    #[inline]
    pub unsafe fn string_iterator_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().string_iterator_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn string_length_accessor(&self) -> Handle_2<AccessorInfo> {
        handle_local_isolate(self.isolate().heap_mut().string_length_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn string_length_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().string_length_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn string_split_cache(&self) -> Handle_2<FixedArray> {
        handle_local_isolate(self.isolate().heap_mut().string_split_cache(), self.isolate())
    }

    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().string_wrapper_to_primitive_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn typed_array_species_protector(&self) -> Handle_2<PropertyCell> {
        handle_local_isolate(self.isolate().heap_mut().typed_array_species_protector(), self.isolate())
    }

    #[inline]
    pub unsafe fn value_unavailable_accessor(&self) -> Handle_2<AccessorInfo> {
        handle_local_isolate(self.isolate().heap_mut().value_unavailable_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn wasm_canonical_rtts(&self) -> Handle_2<WeakFixedArray> {
        handle_local_isolate(self.isolate().heap_mut().wasm_canonical_rtts(), self.isolate())
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts(&self) -> Handle_2<WeakFixedArray> {
        handle_local_isolate(self.isolate().heap_mut().wasm_shared_canonical_rtts(), self.isolate())
    }

    #[inline]
    pub unsafe fn weak_refs_keep_during_job(&self) -> Handle_2<HeapObject> {
        handle_local_isolate(self.isolate().heap_mut().weak_refs_keep_during_job(), self.isolate())
    }

    #[inline]
    pub unsafe fn wrapped_function_length_accessor(&self) -> Handle_2<AccessorInfo> {
        handle_local_isolate(self.isolate().heap_mut().wrapped_function_length_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn wrapped_function_name_accessor(&self) -> Handle_2<AccessorInfo> {
        handle_local_isolate(self.isolate().heap_mut().wrapped_function_name_accessor(), self.isolate())
    }

    #[inline]
    pub unsafe fn new_number_old(&self, value: f64) -> handles::Handle<Number> {
        // Materialize as a SMI if possible.
        let mut int_value: i32 = 0;
        if double_to_smi_integer(value, int_value.p()) {
            return handles::Handle::from_handle_smi(handle_local_isolate(Smi::from_int(int_value), self.isolate()));
        }
        handles::Handle::from_handle(self.new_heap_number_old(value))
    }

    #[inline]
    pub unsafe fn new_number_from_int(&self, value: i32) -> handles::Handle<Number> {
        if Smi::is_valid(value) {
            return handles::Handle::from_handle_smi(handle_local_isolate(Smi::from_int(value), self.isolate()));
        }
        // Bypass new_number to avoid various redundant checks.
        handles::Handle::from_handle(self.new_heap_number_old(fast_i2_d(value)))
    }

    #[inline]
    pub unsafe fn new_number_from_uint_old(&self, value: u32) -> handles::Handle<Number> {
        let int32v = value as i32;
        if int32v >= 0 && Smi::is_valid(int32v) {
            return handles::Handle::from_handle_smi(handle_local_isolate(Smi::from_int(int32v), self.isolate()));
        }
        handles::Handle::from_handle(self.new_heap_number_old(fast_ui2_d(value)))
    }

    #[inline]
    pub unsafe fn new_number_from_int64(&self, value: isize) -> handles::DirectHandle<Number, handles::Handle<Number>> {
        if value <= i32::MAX as isize && value >= i32::MIN as isize && Smi::is_valid(value as i32) {
            return handles::DirectHandle::from_direct_handle_smi(direct_handle_tagged_local_isolate(
                Smi::from_int(value as i32),
                self.isolate(),
            ));
        }
        handles::DirectHandle::from_handle_heap_number(self.new_heap_number_old(value as f64))
    }

    #[inline]
    pub unsafe fn new_heap_number_old(&self, value: f64) -> Handle_2<HeapNumber> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<HeapNumber>() as i32, AllocationType::Old, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        rt::scoped!(
            OptionalSharedObjectConditionalSafePublishGuard,
            publish_guard = OptionalSharedObjectConditionalSafePublishGuard::new()
        );
        let p = HeapObject::operator_new(size_of::<HeapNumber>(), witness.p()).cast::<HeapNumber>();
        p.construct(witness.p(), value);
        handle_ptr_local_isolate(p, self.isolate())
    }

    pub unsafe fn new_accessor_pair(&self) -> Handle_2<AccessorPair> {
        indirect_handle_with_isolate_local_isolate(
            self.make_2::<AccessorPair, { AllocationType::Old as u8 }, LocalIsolate>(),
            self.isolate(),
        )
    }

    pub unsafe fn new_code(&self, options: Ptr<NewCodeOptions>) -> Handle_2<Code> {
        let wrapper = self.new_code_wrapper::<LocalIsolate>();
        let map = Tagged::from_tagged_read_only(self.read_only_roots().code_map());
        let size = map.instance_size();
        let code = trusted_cast::<Code, HeapObject, _, Tagged<Code>>(self.allocate_raw_with_immortal_map(
            size,
            AllocationType::Trusted,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        ));
        // Allocates the Code object's self-indirect pointer in the Trusted Pointer
        // Table (TPT) in an unpublished state. Due to the split initialization of
        // Code and InstructionStream, publication is deferred to
        // InstructionStream::finalize() (if a stream exists) once cross-object
        // invariants (such as instruction_start) are established.
        code.init_dont_publish_local_isolate(self.isolate());
        code.initialize_flags(options.kind, options.is_context_specialized, options.is_turbofanned);
        code.set_builtin_id(options.builtin);
        code.set_instruction_size(options.instruction_size);
        code.set_metadata_size(options.metadata_size);
        code.set_inlined_bytecode_size(options.inlined_bytecode_size);
        code.set_osr_offset(options.osr_offset);
        rt::check!(
            !options.deoptimization_data.is_null() || options.osr_offset.is_none(),
            v8_fatal,
            c"options.deoptimization_data.is_null() implies options.osr_offset.IsNone()"
        );
        code.set_handler_table_offset(options.handler_table_offset);
        code.set_constant_pool_offset(options.constant_pool_offset);
        code.set_code_comments_offset(options.code_comments_offset);
        code.set_jump_table_info_offset(options.jump_table_info_offset);
        code.set_unwinding_info_offset(options.unwinding_info_offset);
        code.set_parameter_count(options.parameter_count);
        code.set_js_dispatch_handle(NULL_JS_DISPATCH_HANDLE);
        // Set bytecode/interpreter data or deoptimization data.
        if code_kind_uses_bytecode_or_interpreter_data(options.kind) {
            // DCHECK(options.deoptimization_data.is_null());
            let data = options.bytecode_or_interpreter_data.to_handle_checked_2().deref_2();
            // DCHECK(is_bytecode_array(data) || is_interpreter_data(data));
            code.set_bytecode_or_interpreter_data(data, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else if code_kind_uses_deoptimization_data(options.kind) {
            // DCHECK(options.bytecode_or_interpreter_data.is_null());
            code.set_deoptimization_data(
                options.deoptimization_data.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            // DCHECK(options.deoptimization_data.is_null());
            // DCHECK(options.bytecode_or_interpreter_data.is_null());
            code.clear_deoptimization_data_and_interpreter_data();
        }
        // Set bytecode offset table or source position table.
        if code_kind_uses_bytecode_offset_table(options.kind) {
            // DCHECK(options.source_position_table.is_null());
            code.set_bytecode_offset_table(
                options.bytecode_offset_table.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else if code_kind_may_lack_source_position_table(options.kind) {
            // DCHECK(options.bytecode_offset_table.is_null());
            let mut table = Handle_2::<TrustedByteArray>::new();
            if options.source_position_table.to_handle(table.p()) {
                code.set_source_position_table(table.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            } else {
                code.clear_source_position_table_and_bytecode_offset_table();
            }
        } else {
            // DCHECK(options.bytecode_offset_table.is_null());
            code.set_source_position_table(
                options.source_position_table.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // Set instruction stream and entrypoint.
        let mut istream = Handle_2::<InstructionStream>::new();
        if options.instruction_stream.to_handle(istream.p()) {
            // DCHECK_EQ(options.instruction_start, NULL_ADDRESS);
            // This avoids setting the instruction stream start which would publish the
            // object. See `InstructionStream::finalize()` for the actual finalization
            // sequence.
            code.set_raw_instruction_stream(
                TaggedObject::from_tagged_impl(istream.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            code.set_instruction_start(IsolateForSandbox::from_local_isolate(self.isolate()), NULL_ADDRESS);
        } else {
            // DCHECK_NE(options.instruction_start, NULL_ADDRESS);
            code.set_raw_instruction_stream(
                TaggedObject::from_tagged_impl(Smi::zero().base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            code.set_instruction_start_for_off_heap_builtin(
                IsolateForSandbox::from_local_isolate(self.isolate()),
                options.instruction_start,
            );
            code.publish_isolate_for_sandbox(IsolateForSandbox::from_local_isolate(self.isolate()));
            wrapper.set_code(code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        code.set_wrapper(wrapper.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        code.clear_padding();
        handle_local_isolate(code, self.isolate())
    }

    pub unsafe fn new_fixed_array(
        &self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_2<FixedArray> {
        FixedArray::make_local_isolate(self.isolate(), length, allocation, hint)
    }

    pub unsafe fn new_trusted_fixed_array(
        &self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_2<TrustedFixedArray> {
        // DCHECK(allocation == AllocationType::Trusted || allocation == AllocationType::SharedTrusted);
        // TODO(saelo): Move this check to TrustedFixedArray::New once we have a RO
        // trusted space.
        if length == 0 {
            return self.empty_trusted_fixed_array();
        }
        TrustedFixedArray::make(self.isolate(), length, allocation)
    }

    pub unsafe fn new_protected_fixed_array(&self, length: u32) -> Handle_2<ProtectedFixedArray> {
        if length == 0 {
            return self.empty_protected_fixed_array();
        }
        ProtectedFixedArray::make(self.isolate(), length)
    }

    pub unsafe fn new_fixed_array_with_holes(&self, length: u32, allocation: AllocationType) -> Handle_2<FixedArray> {
        if length == 0 {
            return self.impl_().empty_fixed_array();
        }
        self.new_fixed_array_with_filler::<LocalIsolate>(
            handles::DirectHandle::from_handle(self.fixed_array_map()),
            length,
            handles::DirectHandle::from_handle_the_hole(self.the_hole_value()),
            allocation,
        )
    }

    pub unsafe fn new_fixed_double_array(&self, length: u32, allocation: AllocationType) -> Handle_2<FixedArrayBase> {
        FixedDoubleArray::make_local_isolate(self.isolate(), length, allocation)
    }

    pub unsafe fn new_weak_fixed_array(&self, length: u32, allocation: AllocationType) -> Handle_2<WeakFixedArray> {
        WeakFixedArray::make_local_isolate(self.isolate(), length, allocation, MaybeDirectHandle::new())
    }

    pub unsafe fn new_byte_array(
        &self,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_2<ByteArray> {
        ByteArray::make_local_isolate(self.isolate(), length, allocation, alignment)
    }

    pub unsafe fn new_trusted_byte_array(
        &self,
        length: u32,
        allocation_type: AllocationType,
    ) -> Handle_2<TrustedByteArray> {
        if length == 0 {
            return self.empty_trusted_byte_array();
        }
        TrustedByteArray::make(self.isolate(), length, allocation_type)
    }

    pub unsafe fn new_deoptimization_literal_array(
        &self,
        length: u32,
    ) -> handles::DirectHandle<DeoptimizationLiteralArray> {
        handles::DirectHandle::from_handle(trusted_cast::<
            DeoptimizationLiteralArray,
            TrustedWeakFixedArray,
            _,
            Handle_2<DeoptimizationLiteralArray>,
        >(self.new_trusted_weak_fixed_array::<LocalIsolate>(length)))
    }

    pub unsafe fn new_script(
        &self,
        source: DirectHandleString,
        script_event_type: ScriptEventType,
    ) -> Handle_2<Script> {
        self.new_script_with_id(source, self.isolate().get_next_script_id(), script_event_type)
    }

    pub unsafe fn new_script_with_id(
        &self,
        mut source: DirectHandleString,
        mut script_id: i32,
        script_event_type: ScriptEventType,
    ) -> Handle_2<Script> {
        // DCHECK(IsString(*source) || IsUndefined(*source));
        // Create and initialize script object.
        let script = indirect_handle_with_isolate_local_isolate(
            self.make::<Script, { AllocationType::Old as u8 }, Ptr<DirectHandleString>, _, _, i32, LocalIsolate>(
                source.p(),
                script_id.p(),
            ),
            self.isolate(),
        );
        self.impl_().process_new_script(handles::DirectHandle::from_handle(script), script_event_type);
        script
    }

    pub unsafe fn clone_shared_function_info(
        &self,
        mut other: handles::DirectHandle<SharedFunctionInfo>,
    ) -> Handle_2<SharedFunctionInfo> {
        indirect_handle_with_isolate_local_isolate(self.make::<SharedFunctionInfo, { AllocationType::Old as u8 }, Ptr<handles::DirectHandle<SharedFunctionInfo>>, _, _, LocalIsolate, ()>(other.p(), Ptr::to(&mut self.isolate())), self.isolate())
    }

    pub unsafe fn new_regexp_data_wrapper(&self) -> handles::DirectHandle<RegExpDataWrapper> {
        self.make_2::<RegExpDataWrapper, { AllocationType::Old as u8 }, LocalIsolate>()
    }

    pub unsafe fn new_raw_string_with_map_seq_one_byte_string(
        &self,
        length: u32,
        map: Tagged<Map>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle<SeqOneByteString> {
        // DCHECK(SeqStringT::IsCompatibleMap(map, read_only_roots()));
        // DCHECK_IMPLIES(!StringShape(map).is_shared(), RefineAllocationTypeForInPlaceInternalizableString(allocation,
        //     map) == allocation);
        if length > String::MAX_LENGTH {
            let isolate = self.isolate();
            isolate.throw(isolate.factory().new_invalid_string_length_error().deref_object());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // DCHECK_GT(length, 0);  // Use Factory::empty_string() instead.
        let size = SeqOneByteString::size_for(length as i32);
        // DCHECK_GE(ObjectTraits<SeqStringT>::MAX_SIZE, size);
        let string = cast::<SeqOneByteString, HeapObject, _, Tagged<SeqOneByteString>>(
            self.allocate_raw_with_immortal_map(size, allocation, map, AllocationAlignment::TaggedAligned, hint),
        );
        string.clear_padding_destructively(length);
        string.set_length(length);
        string.set_raw_hash_field(Name::EMPTY_HASH_FIELD as u32);
        // DCHECK_EQ(size, string->Size());
        MaybeHandle::from_handle(handle_local_isolate::<_, Handle_2<SeqOneByteString>>(string, self.isolate()))
    }

    pub unsafe fn new_raw_string_with_map_seq_two_byte_string(
        &self,
        length: u32,
        map: Tagged<Map>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle<SeqTwoByteString> {
        // DCHECK(SeqStringT::IsCompatibleMap(map, read_only_roots()));
        // DCHECK_IMPLIES(!StringShape(map).is_shared(), RefineAllocationTypeForInPlaceInternalizableString(allocation,
        //     map) == allocation);
        if length > String::MAX_LENGTH {
            let isolate = self.isolate();
            isolate.throw(isolate.factory().new_invalid_string_length_error().deref_object());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // DCHECK_GT(length, 0);  // Use Factory::empty_string() instead.
        let size = SeqTwoByteString::size_for(length as i32);
        // DCHECK_GE(ObjectTraits<SeqStringT>::MAX_SIZE, size);
        let string = cast::<SeqTwoByteString, HeapObject, _, Tagged<SeqTwoByteString>>(
            self.allocate_raw_with_immortal_map(size, allocation, map, AllocationAlignment::TaggedAligned, hint),
        );
        string.clear_padding_destructively(length);
        string.set_length(length);
        string.set_raw_hash_field(Name::EMPTY_HASH_FIELD as u32);
        // DCHECK_EQ(size, string->Size());
        MaybeHandle::from_handle(handle_local_isolate::<_, Handle_2<SeqTwoByteString>>(string, self.isolate()))
    }

    pub unsafe fn new_cons_string_left_direct_handle(
        &self,
        mut left: handles::DirectHandle<String>,
        mut right: handles::DirectHandle<String>,
        allocation: AllocationType,
    ) -> MaybeDirectHandle<String> {
        // We check if the string is thin using an acquire load. This guarantees that
        // if it is thin, reading actual() is safe. The string might still
        // concurrently turn thin right after we've checked, but that's fine - we'll
        // just put ThinStrings into a ConsString, which is slightly inefficient, but
        // nothing will go wrong.
        if is_thin_string_heap_object_with_acquire_load_tag(left.deref().base, ACQUIRE_LOAD) {
            left = <handles::DirectHandle<String>>::with_object_local_isolate(
                <Tagged<String>>::from_tagged(cast::<ThinString, String, _, Tagged<ThinString>>(left.deref()).actual()),
                self.isolate(),
            );
        }
        if is_thin_string_heap_object_with_acquire_load_tag(right.deref().base, ACQUIRE_LOAD) {
            right = <handles::DirectHandle<String>>::with_object_local_isolate(
                <Tagged<String>>::from_tagged(
                    cast::<ThinString, String, _, Tagged<ThinString>>(right.deref()).actual(),
                ),
                self.isolate(),
            );
        }
        let left_length = left.length();
        if left_length == 0 {
            return MaybeDirectHandle::from_direct_handle(right);
        }
        let right_length = right.length();
        if right_length == 0 {
            return MaybeDirectHandle::from_direct_handle(left);
        }
        let length = left_length.wrapping_add(right_length);
        if length == 2 {
            let c1 = left.get_with_local_isolate(0, self.isolate());
            let c2 = right.get_with_local_isolate(0, self.isolate());
            return MaybeDirectHandle::from_handle::<String, _>(self.make_or_find_two_character_string(c1, c2));
        }
        // Make sure that an out of memory exception is thrown if the length
        // of the new cons string is too large.
        if length > String::MAX_LENGTH || length < 0 {
            let isolate = self.isolate();
            isolate.throw(isolate.factory().new_invalid_string_length_error().deref_object());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let left_is_one_byte = left.is_one_byte_representation();
        let right_is_one_byte = right.is_one_byte_representation();
        let is_one_byte = left_is_one_byte && right_is_one_byte;
        // If the resulting string is small make a flat string.
        if length < ConsString::MIN_LENGTH {
            // Note that neither of the two inputs can be a slice because:
            // DCHECK(left->is_flat());
            // DCHECK(right->is_flat());
            // This branch doesn't handle ThinStrings correctly. But Maglev or Turbofan
            // background compilation will never end up here, because they only call
            // into this function with sufficiently long strings (see static_assert in
            // ConcatenateStrings).
            // DCHECK(!is_thin_string(*left));
            // DCHECK(!is_thin_string(*right));
            if is_one_byte {
                let result = <handles::DirectHandle<SeqOneByteString>>::from_handle(
                    self.new_raw_one_byte_string(length, allocation, AllocationHint::new()).to_handle_checked(),
                );
                let no_gc = DisallowGarbageCollection::new();
                rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(self.isolate()));
                let dest = result.get_chars_with_access_guard(no_gc, access_guard);
                // Copy left part.
                let src = left.get_direct_string_chars::<u8>(no_gc.p(), access_guard);
                copy_chars_u8_u8(dest.raw(), src.raw(), left_length as usize);
                // Copy right part.
                let src = right.get_direct_string_chars::<u8>(no_gc.p(), access_guard);
                copy_chars_u8_u8(dest.offset(left_length as isize).raw(), src.raw(), right_length as usize);
                return MaybeDirectHandle::from_direct_handle_seq_one_byte_string(result);
            }
            let result = <handles::DirectHandle<SeqTwoByteString>>::from_handle(
                self.new_raw_two_byte_string(length, allocation, AllocationHint::new()).to_handle_checked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(self.isolate()));
            let sink = result.get_chars_with_access_guard(no_gc, access_guard);
            String::write_to_flat_with_access_guard(left.deref(), sink, 0, left.length(), access_guard);
            String::write_to_flat_with_access_guard(
                right.deref(),
                sink.offset(left.length() as isize),
                0,
                right.length(),
                access_guard,
            );
            return MaybeDirectHandle::from_direct_handle_seq_two_byte_string(result);
        }
        MaybeDirectHandle::from_handle::<String, _>(self.new_cons_string_string_2::<LocalIsolate>(
            left,
            right,
            length as i32,
            is_one_byte,
            allocation,
        ))
    }

    pub unsafe fn new_cons_string_left_handle(
        &self,
        mut left: Handle_2<String>,
        mut right: Handle_2<String>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        // We check if the string is thin using an acquire load. This guarantees that
        // if it is thin, reading actual() is safe. The string might still
        // concurrently turn thin right after we've checked, but that's fine - we'll
        // just put ThinStrings into a ConsString, which is slightly inefficient, but
        // nothing will go wrong.
        if is_thin_string_heap_object_with_acquire_load_tag(left.deref().base, ACQUIRE_LOAD) {
            left = Handle_2::with_object_local_isolate(
                <Tagged<String>>::from_tagged(cast::<ThinString, String, _, Tagged<ThinString>>(left.deref()).actual()),
                self.isolate(),
            );
        }
        if is_thin_string_heap_object_with_acquire_load_tag(right.deref().base, ACQUIRE_LOAD) {
            right = Handle_2::with_object_local_isolate(
                <Tagged<String>>::from_tagged(
                    cast::<ThinString, String, _, Tagged<ThinString>>(right.deref()).actual(),
                ),
                self.isolate(),
            );
        }
        let left_length = left.length();
        if left_length == 0 {
            return MaybeHandle::from_handle(right);
        }
        let right_length = right.length();
        if right_length == 0 {
            return MaybeHandle::from_handle(left);
        }
        let length = left_length.wrapping_add(right_length);
        if length == 2 {
            let c1 = left.get_with_local_isolate(0, self.isolate());
            let c2 = right.get_with_local_isolate(0, self.isolate());
            return MaybeHandle::from_handle(self.make_or_find_two_character_string(c1, c2));
        }
        // Make sure that an out of memory exception is thrown if the length
        // of the new cons string is too large.
        if length > String::MAX_LENGTH || length < 0 {
            let isolate = self.isolate();
            isolate.throw(isolate.factory().new_invalid_string_length_error().deref_object());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let left_is_one_byte = left.is_one_byte_representation();
        let right_is_one_byte = right.is_one_byte_representation();
        let is_one_byte = left_is_one_byte && right_is_one_byte;
        // If the resulting string is small make a flat string.
        if length < ConsString::MIN_LENGTH {
            // Note that neither of the two inputs can be a slice because:
            // DCHECK(left->is_flat());
            // DCHECK(right->is_flat());
            // This branch doesn't handle ThinStrings correctly. But Maglev or Turbofan
            // background compilation will never end up here, because they only call
            // into this function with sufficiently long strings (see static_assert in
            // ConcatenateStrings).
            // DCHECK(!is_thin_string(*left));
            // DCHECK(!is_thin_string(*right));
            if is_one_byte {
                let result =
                    self.new_raw_one_byte_string(length, allocation, AllocationHint::new()).to_handle_checked();
                let no_gc = DisallowGarbageCollection::new();
                rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(self.isolate()));
                let dest = result.get_chars_with_access_guard(no_gc, access_guard);
                // Copy left part.
                let src = left.get_direct_string_chars::<u8>(no_gc.p(), access_guard);
                copy_chars_u8_u8(dest.raw(), src.raw(), left_length as usize);
                // Copy right part.
                let src = right.get_direct_string_chars::<u8>(no_gc.p(), access_guard);
                copy_chars_u8_u8(dest.offset(left_length as isize).raw(), src.raw(), right_length as usize);
                return MaybeHandle::from_handle(result);
            }
            let result = self.new_raw_two_byte_string(length, allocation, AllocationHint::new()).to_handle_checked();
            let no_gc = DisallowGarbageCollection::new();
            rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(self.isolate()));
            let sink = result.get_chars_with_access_guard(no_gc, access_guard);
            String::write_to_flat_with_access_guard(left.deref(), sink, 0, left.length(), access_guard);
            String::write_to_flat_with_access_guard(
                right.deref(),
                sink.offset(left.length() as isize),
                0,
                right.length(),
                access_guard,
            );
            return MaybeHandle::from_handle(result);
        }
        MaybeHandle::from_handle(self.new_cons_string_string_2::<LocalIsolate>(
            handles::DirectHandle::from_handle(left),
            handles::DirectHandle::from_handle(right),
            length as i32,
            is_one_byte,
            allocation,
        ))
    }

    pub unsafe fn lookup_single_character_string_from_code(&self, code: u16) -> Handle_2<String> {
        if code as i32 <= String::MAX_ONE_BYTE_CHAR_CODE {
            return cast::<String, Object, _, _>(
                self.isolate().root_handle(RootsTable::single_character_string_index(code as i32)),
            );
        }
        let mut buffer: [u16; 1] = [code];
        Handle_2::from_handle(self.internalize_string_u16(Vector::with_data(buffer.p().cast(), 1)))
    }

    pub unsafe fn new_string_from_one_byte(
        &self,
        string: Vector<u8>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        // DCHECK_NE(allocation, AllocationType::ReadOnly);
        let length = string.size();
        if length == 0 {
            return MaybeHandle::from_handle(self.empty_string());
        }
        if length == 1 {
            return MaybeHandle::from_handle(self.lookup_single_character_string_from_code(*string.index(0) as u16));
        }
        if length > String::MAX_LENGTH as usize {
            let isolate = self.isolate();
            isolate.throw(isolate.factory().new_invalid_string_length_error().deref_object());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let length_uint32 = length as u32;
        let mut result = Handle_2::<SeqOneByteString>::new();
        assign_return_on_exception_3!(
            result.p(),
            self.new_raw_one_byte_string(length_uint32, allocation, AllocationHint::new())
        );
        let no_gc = DisallowGarbageCollection::new();
        // Copy the characters into the new object.
        // SharedStringAccessGuardIfNeeded is not_needed because {result} is freshly
        // allocated and hasn't escaped the factory yet, so it can't be concurrently
        // accessed.
        {
            let object =
                cast::<SeqOneByteString, SeqOneByteString, _, Tagged<SeqOneByteString>>(result.deref()).arrow();
            rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
            copy_chars_u8_u8(object.get_chars_with_access_guard(no_gc, t).raw(), string.begin().raw(), length);
        }
        MaybeHandle::from_handle(result)
    }

    pub unsafe fn double_to_string(&self, value: f64, canonicalize: bool, mode: NumberCacheMode) -> Handle_2<String> {
        if canonicalize {
            // Try to canonicalize doubles.
            let mut smi_value: i32 = 0;
            if double_to_smi_integer(value, smi_value.p()) {
                return self.smi_to_string(Smi::from_int(smi_value), mode);
            }
        }
        // LocalFactory does not have access to number string cache, only
        // main thread Factory does (since it's a mutable root).
        let result: Handle_2<String> = if value == 0.0 {
            Handle_2::<String>::from_handle(self.zero_string())
        } else if isnan_f64(value) {
            Handle_2::<String>::from_handle(self.nan_string())
        } else {
            rt::local!(arr, [i8; NUMBER_TO_STRING_BUFFER_SIZE as usize]);
            let buffer = Vector::<i8>::with_data(arr.cast(), rt::len(arr));
            let string = double_to_string_view(value, buffer);
            string_view_to_string(self.p(), string, mode)
        };
        result
    }

    #[inline]
    pub unsafe fn smi_to_string(&self, number: TaggedSmi, mode: NumberCacheMode) -> Handle_2<String> {
        // LINT.IfChange(CheckPreallocatedNumberStrings)
        // DCHECK_EQ(PREALLOCATED_NUMBER_STRING_TABLE_SIZE, preallocated_number_string_table()->ulength().value());
        let index = number.value();
        if (index as u32) < PREALLOCATED_NUMBER_STRING_TABLE_SIZE {
            return handle_local_isolate(
                cast::<String, Object, _, Tagged<String>>(self.preallocated_number_string_table().get(index as u32)),
                self.isolate(),
            );
        }
        // LINT.ThenChange(/src/codegen/code-stub-assembler.cc:CheckPreallocatedNumberStrings)

        // LocalFactory does not have access to the number_string_cache, only
        // main thread Factory does (since it's a mutable root).
        let result: Handle_2<String> = {
            rt::local!(arr, [i8; NUMBER_TO_STRING_BUFFER_SIZE as usize]);
            let buffer = Vector::<i8>::with_data(arr.cast(), rt::len(arr));
            let string = int_to_string_view(number.value(), buffer);
            string_view_to_string(self.p(), string, mode)
        };
        // Compute the hash here (rather than letting the caller take care of it) so
        // that the "cache hit" case above doesn't have to bother with it.
        let raw = result.deref();
        if raw.raw_hash_field() == Name::EMPTY_HASH_FIELD as u32 && number.value() >= 0 {
            let raw_hash_field = StringHasher::make_array_index_hash_with_seed(
                number.value() as u32,
                raw.length(),
                HashSeed::from_read_only_roots(self.read_only_roots()),
            );
            raw.set_raw_hash_field(raw_hash_field);
        }
        result
    }

    pub unsafe fn new_shared_function_info(&self, allocation: AllocationType) -> Handle_2<SharedFunctionInfo> {
        indirect_handle_with_isolate_local_isolate(
            self.make_with_allocation_shared_function_info_u32::<LocalIsolate>(
                allocation,
                Ptr::to(&mut self.isolate().get_and_inc_next_unique_sfi_id()),
            ),
            self.isolate(),
        )
    }

    pub unsafe fn allocate_raw_one_byte_internalized_string(
        &self,
        length: i32,
        raw_hash_field: u32,
    ) -> Handle_2<SeqOneByteString> {
        let _cmp = cmp_ge_impl_u32(String::MAX_LENGTH, length);
        rt::check!(_cmp, v8_fatal, c"String::kMaxLength >= length");
        // The canonical empty_string is the only zero-length string we allow.
        // DCHECK_IMPLIES(length == 0, !impl()->empty_string_root_is_initialized());
        let map = Tagged::from_tagged_read_only(self.read_only_roots().internalized_one_byte_string_map());
        let size = SeqOneByteString::size_for(length);
        // TODO(jgruber): Can we promote these in ReadOnlyPromotion instead? There
        // must've been a reason we didn't do so initially, but it may no longer
        // apply.
        let can_alloc_in_ro_space =
            self.impl_().can_allocate_in_read_only_space() && size <= MAX_REGULAR_HEAP_OBJECT_SIZE;
        let allocation = self.refine_allocation_type_for_in_place_internalizable_string(
            if can_alloc_in_ro_space { AllocationType::ReadOnly } else { AllocationType::Old },
            map,
        );
        let result = self.allocate_raw_with_immortal_map(
            size,
            allocation,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let answer = cast::<SeqOneByteString, HeapObject, _, Tagged<SeqOneByteString>>(result);
        answer.clear_padding_destructively(length as u32);
        answer.set_length(length as u32);
        answer.set_raw_hash_field(raw_hash_field);
        // DCHECK_EQ(size, answer->Size());
        handle_local_isolate(answer, self.isolate())
    }

    pub unsafe fn allocate_raw_two_byte_internalized_string(
        &self,
        length: i32,
        raw_hash_field: u32,
    ) -> Handle_2<SeqTwoByteString> {
        let _cmp = cmp_ge_impl_u32(String::MAX_LENGTH, length);
        rt::check!(_cmp, v8_fatal, c"String::kMaxLength >= length");
        // DCHECK_NE(0, length);  // Use Heap::empty_string() instead.
        let map = Tagged::from_tagged_read_only(self.read_only_roots().internalized_two_byte_string_map());
        let size = SeqTwoByteString::size_for(length);
        // TODO(jgruber): Can we promote these in ReadOnlyPromotion instead? There
        // must've been a reason we didn't do so initially, but it may no longer
        // apply.
        let can_alloc_in_ro_space =
            self.impl_().can_allocate_in_read_only_space() && size <= MAX_REGULAR_HEAP_OBJECT_SIZE;
        let answer =
            cast::<SeqTwoByteString, HeapObject, _, Tagged<SeqTwoByteString>>(self.allocate_raw_with_immortal_map(
                size,
                self.refine_allocation_type_for_in_place_internalizable_string(
                    if can_alloc_in_ro_space { AllocationType::ReadOnly } else { AllocationType::Old },
                    map,
                ),
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ));
        answer.clear_padding_destructively(length as u32);
        answer.set_length(length as u32);
        answer.set_raw_hash_field(raw_hash_field);
        // DCHECK_EQ(size, answer->Size());
        handle_local_isolate(answer, self.isolate())
    }

    pub unsafe fn allocate_raw_array(
        &self,
        size: i32,
        allocation: AllocationType,
        hint: AllocationHint,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject {
        let result = self.allocate_raw(size, allocation, alignment, hint);
        if size > self.isolate().heap_mut().as_heap().max_regular_heap_object_size(allocation)
            && V8_FLAGS.use_marking_progress_bar.to_value()
        {
            LargePage::from_heap_object(self.isolate().get_main_thread_isolate_unsafe(), result)
                .marking_progress_tracker()
                .enable(size as usize);
        }
        result
    }

    pub unsafe fn allocate_raw_with_immortal_map(
        &self,
        size: i32,
        allocation: AllocationType,
        map: Tagged<Map>,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        // TODO(delphick): Potentially you could also pass an immortal immovable Map
        // from OLD_SPACE here, like external_map or message_object_map, but currently
        // no one does so this check is sufficient.
        // DCHECK(ReadOnlyHeap::Contains(map));
        let result = self.allocate_raw(size, allocation, alignment, hint);
        result.set_map_after_allocation(self.isolate(), map, WriteBarrierMode::SKIP_WRITE_BARRIER);
        result
    }

    pub unsafe fn allocate_raw(
        &self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        self.impl_().allocate_raw(size, allocation, alignment, hint)
    }

    pub unsafe fn refine_allocation_type_for_in_place_internalizable_string(
        &self,
        mut allocation: AllocationType,
        string_map: Tagged<Map>,
    ) -> AllocationType {
        if FlagValues::SINGLE_GENERATION.to_value() && matches!(allocation, AllocationType::Young) {
            allocation = AllocationType::Old;
        }
        if !matches!(allocation, AllocationType::Old) {
            return allocation;
        }
        self.impl_().allocation_type_for_in_place_internalizable_string()
    }

    pub unsafe fn new_js_dispatch_handle(
        &self,
        mut parameter_count: u16,
        mut code: handles::DirectHandle<Code>,
        mut space: Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>>,
    ) -> JSDispatchHandle {
        let jdt = self.isolate().js_dispatch_table();
        let mut result = jdt.try_allocate_and_initialize_entry(space, parameter_count, code.deref());
        if result.to_bool() {
            return *result.deref_mut_2();
        }
        let allocate_callback = NewJSDispatchHandleClosure::<LocalFactory> {
            result: result.p(),
            jdt,
            space: space.p(),
            parameter_count: parameter_count.p(),
            code: code.p(),
            _of: PhantomData,
        };
        // Dispatch entries are only freed on major GCs.
        let type_ = AllocationType::Old;
        let allocator = self.isolate().heap_mut().allocator();
        allocator.retry_custom_allocate_or_fail(
            FunctionRef::new(allocate_callback.p()),
            type_,
            GarbageCollectionReason::AllocationFailure,
        );
        *result.deref_mut_2()
    }
}

pub trait NewStringFromOneByte: Sized {
    unsafe fn new_string_from_one_byte(&self, string: Vector<u8>, allocation: AllocationType) -> MaybeHandle<String>;
}

pub trait NewConsString: Sized {
    unsafe fn new_cons_string(
        &self,
        left: Handle_2<String>,
        right: Handle_2<String>,
        allocation: AllocationType,
    ) -> MaybeHandle<String>;
}

rt::forward!(FactoryBase<Factory> as Isolate<isolate::Isolate>: isolate(&self) -> Ptr<isolate::Isolate> = Self::isolate);
rt::forward!(FactoryBase<LocalFactory> as Isolate<LocalIsolate>: isolate(&self) -> Ptr<LocalIsolate> = Self::isolate);
rt::forward!(FactoryBase<Factory> as ReadOnlyRoots: read_only_roots(&self) -> roots::ReadOnlyRoots = Self::read_only_roots);
rt::forward!(FactoryBase<LocalFactory> as ReadOnlyRoots: read_only_roots(&self) -> roots::ReadOnlyRoots = Self::read_only_roots);
rt::forward!(FactoryBase<Factory> as EmptyFixedArray: empty_fixed_array(&self) -> Handle_2<FixedArray> = Self::empty_fixed_array);
rt::forward!(FactoryBase<Factory> as EmptySwissPropertyDictionary: empty_swiss_property_dictionary(&self) -> Handle_2<SwissNameDictionary> = Self::empty_swiss_property_dictionary);
rt::forward!(FactoryBase<Factory> as ExternalInternalizedOneByteStringMap: external_internalized_one_byte_string_map(&self) -> Handle_2<Map> = Self::external_internalized_one_byte_string_map);
rt::forward!(FactoryBase<Factory> as ExternalInternalizedTwoByteStringMap: external_internalized_two_byte_string_map(&self) -> Handle_2<Map> = Self::external_internalized_two_byte_string_map);
rt::forward!(FactoryBase<Factory> as FalseValue: false_value(&self) -> Handle_2<False> = Self::false_value);
rt::forward!(FactoryBase<Factory> as InternalizedOneByteStringMap: internalized_one_byte_string_map(&self) -> Handle_2<Map> = Self::internalized_one_byte_string_map);
rt::forward!(FactoryBase<Factory> as InternalizedTwoByteStringMap: internalized_two_byte_string_map(&self) -> Handle_2<Map> = Self::internalized_two_byte_string_map);
rt::forward!(FactoryBase<Factory> as ModuleInfoMap: module_info_map(&self) -> Handle_2<Map> = Self::module_info_map);
rt::forward!(FactoryBase<Factory> as TrueValue: true_value(&self) -> Handle_2<True> = Self::true_value);
rt::forward!(FactoryBase<Factory> as UndefinedValue: undefined_value(&self) -> Handle_2<Undefined> = Self::undefined_value);
rt::forward!(FactoryBase<LocalFactory> as EmptyFixedArray: empty_fixed_array(&self) -> Handle_2<FixedArray> = Self::empty_fixed_array);
rt::forward!(FactoryBase<LocalFactory> as EmptySwissPropertyDictionary: empty_swiss_property_dictionary(&self) -> Handle_2<SwissNameDictionary> = Self::empty_swiss_property_dictionary);
rt::forward!(FactoryBase<LocalFactory> as ExternalInternalizedOneByteStringMap: external_internalized_one_byte_string_map(&self) -> Handle_2<Map> = Self::external_internalized_one_byte_string_map);
rt::forward!(FactoryBase<LocalFactory> as ExternalInternalizedTwoByteStringMap: external_internalized_two_byte_string_map(&self) -> Handle_2<Map> = Self::external_internalized_two_byte_string_map);
rt::forward!(FactoryBase<LocalFactory> as FalseValue: false_value(&self) -> Handle_2<False> = Self::false_value);
rt::forward!(FactoryBase<LocalFactory> as InternalizedOneByteStringMap: internalized_one_byte_string_map(&self) -> Handle_2<Map> = Self::internalized_one_byte_string_map);
rt::forward!(FactoryBase<LocalFactory> as InternalizedTwoByteStringMap: internalized_two_byte_string_map(&self) -> Handle_2<Map> = Self::internalized_two_byte_string_map);
rt::forward!(FactoryBase<LocalFactory> as ModuleInfoMap: module_info_map(&self) -> Handle_2<Map> = Self::module_info_map);
rt::forward!(FactoryBase<LocalFactory> as TrueValue: true_value(&self) -> Handle_2<True> = Self::true_value);
rt::forward!(FactoryBase<LocalFactory> as UndefinedValue: undefined_value(&self) -> Handle_2<Undefined> = Self::undefined_value);
rt::forward!(FactoryBase<Factory> as EmptyProtectedWeakFixedArray: empty_protected_weak_fixed_array(&self) -> Handle_2<ProtectedWeakFixedArray> = Self::empty_protected_weak_fixed_array);
rt::forward!(FactoryBase<Factory> as EmptyTrustedWeakFixedArray: empty_trusted_weak_fixed_array(&self) -> Handle_2<TrustedWeakFixedArray> = Self::empty_trusted_weak_fixed_array);
rt::forward!(FactoryBase<LocalFactory> as EmptyProtectedWeakFixedArray: empty_protected_weak_fixed_array(&self) -> Handle_2<ProtectedWeakFixedArray> = Self::empty_protected_weak_fixed_array);
rt::forward!(FactoryBase<LocalFactory> as EmptyTrustedWeakFixedArray: empty_trusted_weak_fixed_array(&self) -> Handle_2<TrustedWeakFixedArray> = Self::empty_trusted_weak_fixed_array);

pub trait FalseValue: Sized {
    unsafe fn false_value(&self) -> Handle_2<False>;
}

pub trait TrueValue: Sized {
    unsafe fn true_value(&self) -> Handle_2<True>;
}

pub unsafe fn unwrap_allocation_arg_2<T: Copy>(arg: Ptr<T>) -> Ptr<T> { arg }

pub unsafe fn unwrap_allocation_arg<T: Copy, U: Copy, V: Copy>(arg: handles::DirectHandle<T, U>) -> V
where
    handles::DirectHandle<T, U>: Deref<V>,
{
    <handles::DirectHandle<T, U> as Deref<V>>::deref(&arg)
}

pub unsafe fn unwrap_allocation_arg_handle<T: Copy>(arg: Handle_2<T>) -> Tagged<T> { arg.deref() }

pub unsafe fn unwrap_allocation_arg_object(arg: handles::Handle<Object>) -> TaggedObject { arg.deref_object() }

pub trait DirectHandle<T, T_2>: Sized {
    unsafe fn direct_handle(object: Self, isolate: Ptr<T>) -> handles::DirectHandle<T_2>;
}

pub trait Isolate<T>: Sized {
    unsafe fn isolate(&self) -> Ptr<T>;
}

pub trait New<IsolateT>: Sized {
    unsafe fn new(isolate: Ptr<IsolateT>) -> IsolateForSandbox;
}

rt::forward!(FactoryBase<Factory> as Make<AccessCheckInfo, ()>: make(&self, allocation: AllocationType) -> handles::DirectHandle<AccessCheckInfo> = Self::make_with_allocation_access_check_info);

impl<Impl: Copy, T: Copy> Make<AccessorPair, T> for FactoryBase<Impl>
where
    Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
    Ptr<AccessorPair>: DirectHandle<T, AccessorPair>,
{
    #[inline(always)]
    unsafe fn make(&self, allocation: AllocationType) -> handles::DirectHandle<AccessorPair> {
        FactoryBase::<Impl>::make_with_allocation_accessor_pair::<T>(self, allocation)
    }
}

rt::forward!(FactoryBase<Factory> as MakeWithArgs<i32, AliasedArgumentsEntry, Ptr<i32>>: make(&self, allocation: AllocationType, args: Ptr<i32>) -> handles::DirectHandle<AliasedArgumentsEntry> = Self::make_with_allocation_aliased_arguments_entry);

impl<Impl: Copy, T: Copy>
    MakeWith2Args<
        ElementsKind,
        handles::DirectHandle<FixedArrayBase>,
        ArrayBoilerplateDescription,
        Ptr<ElementsKind>,
        Ptr<handles::DirectHandle<FixedArrayBase>>,
        T,
    > for FactoryBase<Impl>
where
    Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
    Ptr<ArrayBoilerplateDescription>: DirectHandle<T, ArrayBoilerplateDescription>,
{
    #[inline(always)]
    unsafe fn make(
        &self,
        allocation: AllocationType,
        args: Ptr<ElementsKind>,
        args_2: Ptr<handles::DirectHandle<FixedArrayBase>>,
    ) -> handles::DirectHandle<ArrayBoilerplateDescription> {
        FactoryBase::<Impl>::make_with_allocation_array_boilerplate_description::<T>(self, allocation, args, args_2)
    }
}

rt::forward!(FactoryBase<Factory> as MakeWith2Args<i32, handles::DirectHandle<String>, BreakPoint, Ptr<i32>, Ptr<handles::DirectHandle<String>>, ()>: make(&self, allocation: AllocationType, args: Ptr<i32>, args_2: Ptr<handles::DirectHandle<String>>) -> handles::DirectHandle<BreakPoint> = Self::make_with_allocation_break_point);
rt::forward!(FactoryBase<Factory> as MakeWithArgs<i32, BreakPointInfo, Ptr<i32>>: make(&self, allocation: AllocationType, args: Ptr<i32>) -> handles::DirectHandle<BreakPointInfo> = Self::make_with_allocation_break_point_info);
rt::forward!(FactoryBase<Factory> as MakeWith5Args<handles::DirectHandle<JSAny, handles::Handle<JSAny>>, Union<Smi, JSFunction>, handles::Handle<Union<Smi, JSFunction>>, DirectHandleCode, i32, i32, CallSiteInfo, Ptr<handles::DirectHandle<JSAny, handles::Handle<JSAny>>>, Ptr<DirectHandleSmiJSFunction>, Ptr<DirectHandleCode>, Ptr<i32>, Ptr<i32>>: make(&self, allocation: AllocationType, args: Ptr<handles::DirectHandle<JSAny, handles::Handle<JSAny>>>, args_2: Ptr<DirectHandleSmiJSFunction>, args_3: Ptr<DirectHandleCode>, args_4: Ptr<i32>, args_5: Ptr<i32>) -> handles::DirectHandle<CallSiteInfo> = Self::make_with_allocation_call_site_info);
rt::forward!(FactoryBase<Factory> as MakeWith3Args<JSReceiver, NativeContext, Handle_2<NativeContext>, handles::Handle<Object>, CallableTask, Ptr<handles::DirectHandle<JSReceiver>>, Ptr<handles::DirectHandle<NativeContext>>, handles::Handle<Object>>: make(&self, allocation: AllocationType, args: Ptr<handles::DirectHandle<JSReceiver>>, args_2: Ptr<handles::DirectHandle<NativeContext>>, args_3: Ptr<handles::Handle<Object>>) -> handles::DirectHandle<CallableTask> = Self::make_with_allocation_callable_task);
rt::forward!(FactoryBase<Factory> as MakeWith3Args<Foreign, Object, handles::Handle<Object>, handles::Handle<Object>, CallbackTask, Ptr<handles::DirectHandle<Foreign>>, Ptr<handles::DirectHandle<Object, handles::Handle<Object>>>, handles::Handle<Object>>: make(&self, allocation: AllocationType, args: Ptr<handles::DirectHandle<Foreign>>, args_2: Ptr<handles::DirectHandle<Object, handles::Handle<Object>>>, args_3: Ptr<handles::Handle<Object>>) -> handles::DirectHandle<CallbackTask> = Self::make_with_allocation_callback_task);
rt::forward!(FactoryBase<Factory> as MakeWithArgs<TaggedSmi, Cell, Ptr<TaggedSmi>>: make(&self, allocation: AllocationType, args: Ptr<TaggedSmi>) -> handles::DirectHandle<Cell> = Self::make_with_allocation_cell_smi);
rt::forward!(FactoryBase<Factory> as Make<Cell, ()>: make(&self, allocation: AllocationType) -> handles::DirectHandle<Cell> = Self::make_with_allocation_cell_factory);

impl<Impl: Copy, T: Copy> MakeWith2Args<i32, i32, ClassPositions, Ptr<i32>, Ptr<i32>, T> for FactoryBase<Impl>
where
    Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
    Ptr<ClassPositions>: DirectHandle<T, ClassPositions>,
{
    #[inline(always)]
    unsafe fn make(
        &self,
        allocation: AllocationType,
        args: Ptr<i32>,
        args_2: Ptr<i32>,
    ) -> handles::DirectHandle<ClassPositions> {
        FactoryBase::<Impl>::make_with_allocation_class_positions::<T>(self, allocation, args, args_2)
    }
}

impl<Impl: Copy, T: Copy> Make<CodeWrapper, T> for FactoryBase<Impl>
where
    Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
    Ptr<CodeWrapper>: DirectHandle<T, CodeWrapper>,
{
    #[inline(always)]
    unsafe fn make(&self, allocation: AllocationType) -> handles::DirectHandle<CodeWrapper> {
        FactoryBase::<Impl>::make_with_allocation_code_wrapper::<T>(self, allocation)
    }
}

rt::forward!(FactoryBase<Factory> as MakeWith2Args<handles::DirectHandle<ByteArray>, handles::DirectHandle<FixedArray>, DebugScriptScopeInfo, Ptr<handles::DirectHandle<ByteArray>>, Ptr<handles::DirectHandle<FixedArray>>, ()>: make(&self, allocation: AllocationType, args: Ptr<handles::DirectHandle<ByteArray>>, args_2: Ptr<handles::DirectHandle<FixedArray>>) -> handles::DirectHandle<DebugScriptScopeInfo> = Self::make_with_allocation_debug_script_scope_info);
rt::forward!(FactoryBase<Factory> as MakeWith2Args<handles::DirectHandle<UnionStringFixedArray, handles::Handle<UnionStringFixedArray>>, handles::DirectHandle<StackTraceInfo>, ErrorStackData, Ptr<handles::DirectHandle<UnionStringFixedArray, handles::Handle<UnionStringFixedArray>>>, Ptr<handles::DirectHandle<StackTraceInfo>>, ()>: make(&self, allocation: AllocationType, args: Ptr<handles::DirectHandle<UnionStringFixedArray, handles::Handle<UnionStringFixedArray>>>, args_2: Ptr<handles::DirectHandle<StackTraceInfo>>) -> handles::DirectHandle<ErrorStackData> = Self::make_with_allocation_error_stack_data);
rt::forward!(FactoryBase<Factory> as MakeWith2Args<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>, handles::DirectHandle<ClosureFeedbackCellArray>, FeedbackCell, TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>, Ptr<handles::DirectHandle<ClosureFeedbackCellArray>>, ()>: make(&self, allocation: AllocationType, args: Ptr<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>, args_2: Ptr<handles::DirectHandle<ClosureFeedbackCellArray>>) -> handles::DirectHandle<FeedbackCell> = Self::make_with_allocation_feedback_cell_closure_feedback_cell_array);
rt::forward!(FactoryBase<Factory> as MakeWithArgs<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>, FeedbackCell, TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>: make(&self, allocation: AllocationType, args: Ptr<TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>) -> handles::DirectHandle<FeedbackCell> = Self::make_with_allocation_feedback_cell_factory);

impl<Impl: Copy, T: Copy> Make<FunctionTemplateRareData, T> for FactoryBase<Impl>
where
    Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
    Ptr<FunctionTemplateRareData>: DirectHandle<T, FunctionTemplateRareData>,
{
    #[inline(always)]
    unsafe fn make(&self, allocation: AllocationType) -> handles::DirectHandle<FunctionTemplateRareData> {
        FactoryBase::<Impl>::make_with_allocation_function_template_rare_data::<T>(self, allocation)
    }
}

impl<Impl: Copy, T: Copy>
    MakeWith4Args<
        String,
        Handle_2<String>,
        ModuleImportPhase,
        FixedArray,
        i32,
        ModuleRequest,
        Ptr<handles::DirectHandle<String>>,
        Ptr<ModuleImportPhase>,
        Ptr<handles::DirectHandle<FixedArray>>,
        Ptr<i32>,
        T,
    > for FactoryBase<Impl>
where
    Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
    Ptr<ModuleRequest>: DirectHandle<T, ModuleRequest>,
{
    #[inline(always)]
    unsafe fn make(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<String>>,
        args_2: Ptr<ModuleImportPhase>,
        args_3: Ptr<handles::DirectHandle<FixedArray>>,
        args_4: Ptr<i32>,
    ) -> handles::DirectHandle<ModuleRequest> {
        FactoryBase::<Impl>::make_with_allocation_module_request::<T>(self, allocation, args, args_2, args_3, args_4)
    }
}

rt::forward!(FactoryBase<Factory> as MakeWith3Args<JSPromise, JSFunction, Handle_2<JSFunction>, handles::DirectHandle<JSFunction>, PromiseCapability, Ptr<handles::DirectHandle<JSPromise>>, Ptr<handles::DirectHandle<JSFunction>>, Ptr<handles::DirectHandle<JSFunction>>>: make(&self, allocation: AllocationType, args: Ptr<handles::DirectHandle<JSPromise>>, args_2: Ptr<handles::DirectHandle<JSFunction>>, args_3: Ptr<handles::DirectHandle<JSFunction>>) -> handles::DirectHandle<PromiseCapability> = Self::make_with_allocation_promise_capability);
rt::forward!(FactoryBase<Factory> as MakeWith5Args<handles::DirectHandle<JSPromise>, JSReceiver, Handle_2<JSReceiver>, handles::DirectHandle<JSReceiver>, handles::DirectHandle<Context>, handles::Handle<Object>, PromiseResolveThenableJobTask, Ptr<handles::DirectHandle<JSPromise>>, Ptr<handles::DirectHandle<JSReceiver>>, Ptr<handles::DirectHandle<JSReceiver>>, Ptr<handles::DirectHandle<Context>>, handles::Handle<Object>>: make(&self, allocation: AllocationType, args: Ptr<handles::DirectHandle<JSPromise>>, args_2: Ptr<handles::DirectHandle<JSReceiver>>, args_3: Ptr<handles::DirectHandle<JSReceiver>>, args_4: Ptr<handles::DirectHandle<Context>>, args_5: Ptr<handles::Handle<Object>>) -> handles::DirectHandle<PromiseResolveThenableJobTask> = Self::make_with_allocation_promise_resolve_thenable_job_task);
rt::forward!(FactoryBase<Factory> as Make<PropertyDescriptorObject, ()>: make(&self, allocation: AllocationType) -> handles::DirectHandle<PropertyDescriptorObject> = Self::make_with_allocation_property_descriptor_object);
rt::forward!(FactoryBase<Factory> as Make<PrototypeInfo, ()>: make(&self, allocation: AllocationType) -> handles::DirectHandle<PrototypeInfo> = Self::make_with_allocation_prototype_info);
rt::forward!(FactoryBase<Factory> as MakeWith3Args<ObjectBoilerplateDescription, ClosureFeedbackCellArray, Handle_2<ClosureFeedbackCellArray>, handles::DirectHandle<Context>, PrototypeSharedClosureInfo, Ptr<handles::DirectHandle<ObjectBoilerplateDescription>>, Ptr<handles::DirectHandle<ClosureFeedbackCellArray>>, Ptr<handles::DirectHandle<Context>>>: make(&self, allocation: AllocationType, args: Ptr<handles::DirectHandle<ObjectBoilerplateDescription>>, args_2: Ptr<handles::DirectHandle<ClosureFeedbackCellArray>>, args_3: Ptr<handles::DirectHandle<Context>>) -> handles::DirectHandle<PrototypeSharedClosureInfo> = Self::make_with_allocation_prototype_shared_closure_info);

impl<Impl: Copy, T: Copy>
    MakeWith2Args<
        handles::DirectHandle<RegExpData>,
        TaggedSmi,
        RegExpBoilerplateDescription,
        Ptr<handles::DirectHandle<RegExpData>>,
        Ptr<TaggedSmi>,
        T,
    > for FactoryBase<Impl>
where
    Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
    Ptr<RegExpBoilerplateDescription>: DirectHandle<T, RegExpBoilerplateDescription>,
{
    #[inline(always)]
    unsafe fn make(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<RegExpData>>,
        args_2: Ptr<TaggedSmi>,
    ) -> handles::DirectHandle<RegExpBoilerplateDescription> {
        FactoryBase::<Impl>::make_with_allocation_regexp_boilerplate_description::<T>(self, allocation, args, args_2)
    }
}

impl<Impl: Copy, T: Copy> Make<RegExpDataWrapper, T> for FactoryBase<Impl>
where
    Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
    Ptr<RegExpDataWrapper>: DirectHandle<T, RegExpDataWrapper>,
{
    #[inline(always)]
    unsafe fn make(&self, allocation: AllocationType) -> handles::DirectHandle<RegExpDataWrapper> {
        FactoryBase::<Impl>::make_with_allocation_regexp_data_wrapper::<T>(self, allocation)
    }
}

rt::forward!(FactoryBase<Factory> as MakeWith3Args<Script, String, Handle_2<String>, i32, Script, Ptr<handles::DirectHandle<Script>>, Ptr<handles::DirectHandle<String>>, Ptr<i32>>: make(&self, allocation: AllocationType, args: Ptr<handles::DirectHandle<Script>>, args_2: Ptr<handles::DirectHandle<String>>, args_3: Ptr<i32>) -> handles::DirectHandle<Script> = Self::make_with_allocation_script_script);

impl<Impl: Copy, T: Copy> MakeWith2Args<DirectHandleString, i32, Script, Ptr<DirectHandleString>, Ptr<i32>, T>
    for FactoryBase<Impl>
where
    Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
    Ptr<Script>: DirectHandle<T, Script>,
{
    #[inline(always)]
    unsafe fn make(
        &self,
        allocation: AllocationType,
        args: Ptr<DirectHandleString>,
        args_2: Ptr<i32>,
    ) -> handles::DirectHandle<Script> {
        FactoryBase::<Impl>::make_with_allocation_script_string::<T>(self, allocation, args, args_2)
    }
}

impl<T: Copy, Impl: Copy>
    MakeWith2Args<
        handles::DirectHandle<SharedFunctionInfo>,
        Ptr<T>,
        SharedFunctionInfo,
        Ptr<handles::DirectHandle<SharedFunctionInfo>>,
        Ptr<T>,
        (),
    > for FactoryBase<Impl>
where
    Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
    IsolateForSandbox: New<T>,
    Ptr<SharedFunctionInfo>: DirectHandle<T, SharedFunctionInfo>,
{
    #[inline(always)]
    unsafe fn make(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<SharedFunctionInfo>>,
        args_2: Ptr<Ptr<T>>,
    ) -> handles::DirectHandle<SharedFunctionInfo> {
        FactoryBase::<Impl>::make_with_allocation_shared_function_info_shared_function_info::<T>(
            self, allocation, args, args_2,
        )
    }
}

rt::forward!(FactoryBase<Factory> as MakeWith4Args<Union<SharedFunctionInfo, Script>, handles::Handle<Union<SharedFunctionInfo, Script>>, i32, String, bool, StackFrameInfo, Ptr<DirectHandleSharedFunctionInfo>, Ptr<i32>, Ptr<handles::DirectHandle<String>>, Ptr<bool>, ()>: make(&self, allocation: AllocationType, args: Ptr<DirectHandleSharedFunctionInfo>, args_2: Ptr<i32>, args_3: Ptr<handles::DirectHandle<String>>, args_4: Ptr<bool>) -> handles::DirectHandle<StackFrameInfo> = Self::make_with_allocation_stack_frame_info);
rt::forward!(FactoryBase<Factory> as MakeWith2Args<i32, handles::DirectHandle<FixedArray>, StackTraceInfo, i32, Ptr<handles::DirectHandle<FixedArray>>, ()>: make(&self, allocation: AllocationType, args: Ptr<i32>, args_2: Ptr<handles::DirectHandle<FixedArray>>) -> handles::DirectHandle<StackTraceInfo> = Self::make_with_allocation_stack_trace_info);

impl<Impl: Copy, T: Copy>
    MakeWith2Args<
        handles::DirectHandle<FixedArray>,
        handles::DirectHandle<FixedArray>,
        TemplateObjectDescription,
        Ptr<handles::DirectHandle<FixedArray>>,
        Ptr<handles::DirectHandle<FixedArray>>,
        T,
    > for FactoryBase<Impl>
where
    Self: AllocateRaw + ReadOnlyRoots + Isolate<T>,
    Ptr<TemplateObjectDescription>: DirectHandle<T, TemplateObjectDescription>,
{
    #[inline(always)]
    unsafe fn make(
        &self,
        allocation: AllocationType,
        args: Ptr<handles::DirectHandle<FixedArray>>,
        args_2: Ptr<handles::DirectHandle<FixedArray>>,
    ) -> handles::DirectHandle<TemplateObjectDescription> {
        FactoryBase::<Impl>::make_with_allocation_template_object_description::<T>(self, allocation, args, args_2)
    }
}

rt::forward!(FactoryBase<Factory> as MakeWithArgs<i32, WasmExceptionTag, Ptr<i32>>: make(&self, allocation: AllocationType, args: Ptr<i32>) -> handles::DirectHandle<WasmExceptionTag> = Self::make_with_allocation_wasm_exception_tag);
rt::forward!(FactoryBase<Factory> as MakeWith2Args<handles::DirectHandle<WasmInternalFunction>, handles::DirectHandle<Map>, WasmFuncRef, Ptr<handles::DirectHandle<WasmInternalFunction>>, Ptr<handles::DirectHandle<Map>>, ()>: make(&self, allocation: AllocationType, args: Ptr<handles::DirectHandle<WasmInternalFunction>>, args_2: Ptr<handles::DirectHandle<Map>>) -> handles::DirectHandle<WasmFuncRef> = Self::make_with_allocation_wasm_func_ref);
rt::forward!(FactoryBase<Factory> as MakeWith5Args<Ptr<isolate::Isolate>, Union<WasmTrustedInstanceData, WasmImportData>, handles::Handle<Union<WasmTrustedInstanceData, WasmImportData>>, i32, WasmCodePointer, Ptr<CanonicalSig>, WasmInternalFunction, Ptr<isolate::Isolate>, DirectHandleWasmTrustedInstanceData, Ptr<i32>, Ptr<WasmCodePointer>, Ptr<Ptr<CanonicalSig>>>: make(&self, allocation: AllocationType, args: Ptr<Ptr<isolate::Isolate>>, args_2: Ptr<DirectHandleWasmTrustedInstanceData>, args_3: Ptr<i32>, args_4: Ptr<WasmCodePointer>, args_5: Ptr<Ptr<CanonicalSig>>) -> handles::DirectHandle<WasmInternalFunction> = Self::make_with_allocation_wasm_internal_function);

pub trait Make<T, U>: Sized {
    unsafe fn make(&self, allocation: AllocationType) -> handles::DirectHandle<T>;
}

pub trait MakeWithArgs<T, T_2, Args0>: Sized {
    unsafe fn make(&self, allocation: AllocationType, args: Ptr<T>) -> handles::DirectHandle<T_2>;
}

pub trait MakeWith2Args<T, U, T_2, Args0, Args1, V>: Sized {
    unsafe fn make(&self, allocation: AllocationType, args: Ptr<T>, args_2: Ptr<U>) -> handles::DirectHandle<T_2>;
}

pub trait MakeWith5Args<T, U, V, W, X, Y, T_2, Args0, Args1, Args2, Args3, Args4>: Sized {
    unsafe fn make(
        &self,
        allocation: AllocationType,
        args: Ptr<T>,
        args_2: Ptr<handles::DirectHandle<U, V>>,
        args_3: Args2,
        args_4: Args3,
        args_5: Ptr<Y>,
    ) -> handles::DirectHandle<T_2>;
}

pub trait MakeWith3Args<T, U, V, W, T_2, Args0, Args1, Args2>: Sized {
    unsafe fn make(
        &self,
        allocation: AllocationType,
        args: Args0,
        args_2: Args1,
        args_3: Ptr<W>,
    ) -> handles::DirectHandle<T_2>;
}

pub trait MakeWith4Args<T, U, V, W, X, T_2, Args0, Args1, Args2, Args3, Y>: Sized {
    unsafe fn make(
        &self,
        allocation: AllocationType,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
    ) -> handles::DirectHandle<T_2>;
}

impl FactoryBase<Factory> {
    #[inline]
    pub unsafe fn make_3<T_2: Copy, const ALLOCATION: u8, Args0: Copy, T: Copy>(
        &self,
        args: Ptr<T>,
    ) -> handles::DirectHandle<T_2>
    where
        Self: MakeWithArgs<T, T_2, Args0>,
    {
        <Self as MakeWithArgs<T, T_2, Args0>>::make(self, AllocationType::from_raw(ALLOCATION), args)
    }

    #[inline]
    pub unsafe fn make_ref<
        T_2: Copy,
        const ALLOCATION: u8,
        Args1: Copy,
        Args4: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
    >(
        &self,
        args: Ptr<T>,
        args_2: Ptr<handles::DirectHandle<U, V>>,
        args_3: Ptr<W>,
        args_4: Ptr<X>,
        args_5: Ptr<Y>,
    ) -> handles::DirectHandle<T_2>
    where
        Self: MakeWith5Args<T, U, V, W, X, Y, T_2, Ptr<Z>, Args1, Ptr<W>, Ptr<X>, Args4>,
    {
        <Self as MakeWith5Args<T, U, V, W, X, Y, T_2, Ptr<Z>, Args1, Ptr<W>, Ptr<X>, Args4>>::make(
            self,
            AllocationType::from_raw(ALLOCATION),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn make_direct_handle<T_2: Copy, const ALLOCATION: u8, Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        args: Ptr<handles::DirectHandle<T>>,
        args_2: Ptr<handles::DirectHandle<U, V>>,
        args_3: Ptr<W>,
    ) -> handles::DirectHandle<T_2>
    where
        Self: MakeWith3Args<T, U, V, W, T_2, Ptr<handles::DirectHandle<T>>, Ptr<handles::DirectHandle<U, V>>, Args2>,
    {
        <Self as MakeWith3Args<
            T,
            U,
            V,
            W,
            T_2,
            Ptr<handles::DirectHandle<T>>,
            Ptr<handles::DirectHandle<U, V>>,
            Args2,
        >>::make(self, AllocationType::from_raw(ALLOCATION), args, args_2, args_3)
    }

    pub unsafe fn internalize_string_with_key<StringTableKey: Copy>(
        &self,
        key: Ptr<StringTableKey>,
    ) -> Handle_2<InternalizedString>
    where
        StringTable: LookupKey<isolate::Isolate, StringTableKey>,
    {
        indirect_handle_with_isolate(
            <StringTable as LookupKey<isolate::Isolate, StringTableKey>>::lookup_key(
                &self.isolate().string_table(),
                self.isolate(),
                key,
            ),
            self.isolate(),
        )
    }
}

pub trait HandleCoverageInfo<T, T_2>: Sized {
    unsafe fn handle(object: Self, isolate: Ptr<T>) -> Handle_2<T_2>;
}

pub trait UndefinedValue: Sized {
    unsafe fn undefined_value(&self) -> Handle_2<Undefined>;
}

pub trait Handle<T, U, T_2>: Sized {
    unsafe fn handle(object: Self, isolate: Ptr<T>) -> U;
}

pub trait DirectHandleAbstractCode<T, T_2, U>: Sized {
    unsafe fn direct_handle(object: Self, isolate: Ptr<T>) -> handles::DirectHandle<T_2, U>;
}

pub trait EmptyFixedArray: Sized {
    unsafe fn empty_fixed_array(&self) -> Handle_2<FixedArray>;
}

pub trait ReadOnlyRoots: Sized {
    unsafe fn read_only_roots(&self) -> roots::ReadOnlyRoots;
}

pub trait AllocateRawArray: Sized {
    unsafe fn allocate_raw_array(
        &self,
        size: i32,
        allocation: AllocationType,
        hint: AllocationHint,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject;
}

pub trait EmptyTrustedWeakFixedArray: Sized {
    unsafe fn empty_trusted_weak_fixed_array(&self) -> Handle_2<TrustedWeakFixedArray>;
}

pub trait EmptyProtectedWeakFixedArray: Sized {
    unsafe fn empty_protected_weak_fixed_array(&self) -> Handle_2<ProtectedWeakFixedArray>;
}

rt::forward!(FactoryBase<Factory> as NewByteArray: new_byte_array(&self, length: u32, allocation: AllocationType, alignment: AllocationAlignment) -> Handle_2<ByteArray> = Self::new_byte_array);
rt::forward!(FactoryBase<LocalFactory> as NewByteArray: new_byte_array(&self, length: u32, allocation: AllocationType, alignment: AllocationAlignment) -> Handle_2<ByteArray> = Self::new_byte_array);
rt::forward!(FactoryBase<Factory> as NewTrustedByteArray: new_trusted_byte_array(&self, length: u32, allocation_type: AllocationType) -> Handle_2<TrustedByteArray> = Self::new_trusted_byte_array);
rt::forward!(FactoryBase<LocalFactory> as NewTrustedByteArray: new_trusted_byte_array(&self, length: u32, allocation_type: AllocationType) -> Handle_2<TrustedByteArray> = Self::new_trusted_byte_array);

pub trait NewTrustedByteArray: Sized {
    unsafe fn new_trusted_byte_array(&self, length: u32, allocation_type: AllocationType)
    -> Handle_2<TrustedByteArray>;
}

pub trait AllocateRawWithImmortalMap: Sized {
    unsafe fn allocate_raw_with_immortal_map(
        &self,
        size: i32,
        allocation: AllocationType,
        map: Tagged<Map>,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject;
}

pub trait InitDontPublish<T>: Sized {
    unsafe fn init_dont_publish(&self, isolate: Ptr<T>);
}

pub trait MakeWithIsolate<IsolateT>: Sized {
    unsafe fn make(
        isolate: Ptr<IsolateT>,
        capacity: u32,
        allocation: AllocationType,
    ) -> handles::DirectHandle<ArrayList>;
}

pub trait InitAndPublish<T>: Sized {
    unsafe fn init_and_publish(&self, isolate: Ptr<T>);
}

pub trait NewSharedFunctionInfo: Sized {
    unsafe fn new_shared_function_info(&self, allocation: AllocationType) -> Handle_2<SharedFunctionInfo>;
}

pub trait IndirectHandle<T, U>: Sized {
    unsafe fn indirect_handle(handle: Self, isolate: Ptr<T>) -> U;
}

impl FactoryBase<LocalFactory> {
    pub unsafe fn internalize_string_with_key<T: Copy>(
        &self,
        key: Ptr<SequentialStringKey<T>>,
    ) -> Handle_2<InternalizedString>
    where
        Ptr<u8>: CompareCharsEqual<T>,
        Ptr<u16>: CompareCharsEqual<T>,
        SequentialStringKey<T>: PrepareForInsertion<LocalIsolate>,
    {
        indirect_handle_with_isolate_local_isolate(
            self.isolate().string_table().lookup_key(self.isolate(), key),
            self.isolate(),
        )
    }
}

pub trait LookupKey<IsolateT, StringTableKey>: Sized {
    unsafe fn lookup_key(
        &self,
        isolate: Ptr<IsolateT>,
        key: Ptr<StringTableKey>,
    ) -> handles::DirectHandle<InternalizedString>;
}

impl<StringTableKey: Copy> InternalizeStringWithKey<StringTableKey> for FactoryBase<Factory>
where
    StringTable: LookupKey<isolate::Isolate, StringTableKey>,
{
    #[inline(always)]
    unsafe fn internalize_string_with_key(&self, key: Ptr<StringTableKey>) -> Handle_2<InternalizedString> {
        FactoryBase::<Factory>::internalize_string_with_key::<StringTableKey>(self, key)
    }
}

impl<T: Copy> InternalizeStringWithKey<SequentialStringKey<T>> for FactoryBase<LocalFactory>
where
    Ptr<u8>: CompareCharsEqual<T>,
    Ptr<u16>: CompareCharsEqual<T>,
    SequentialStringKey<T>: PrepareForInsertion<LocalIsolate>,
{
    #[inline(always)]
    unsafe fn internalize_string_with_key(&self, key: Ptr<SequentialStringKey<T>>) -> Handle_2<InternalizedString> {
        FactoryBase::<LocalFactory>::internalize_string_with_key::<T>(self, key)
    }
}

pub trait InternalizeStringWithKey<StringTableKey>: Sized {
    unsafe fn internalize_string_with_key(&self, key: Ptr<StringTableKey>) -> Handle_2<InternalizedString>;
}

pub trait AllocateRawOneByteInternalizedString: Sized {
    unsafe fn allocate_raw_one_byte_internalized_string(
        &self,
        length: i32,
        raw_hash_field: u32,
    ) -> Handle_2<SeqOneByteString>;
}

pub trait AllocateRawTwoByteInternalizedString: Sized {
    unsafe fn allocate_raw_two_byte_internalized_string(
        &self,
        length: i32,
        raw_hash_field: u32,
    ) -> Handle_2<SeqTwoByteString>;
}

rt::forward!(FactoryBase<Factory> as NewRawStringWithMap: new_raw_string_with_map(&self, length: u32, map: Tagged<Map>, allocation: AllocationType, hint: AllocationHint) -> MaybeHandle<SeqOneByteString> = Self::new_raw_string_with_map_seq_one_byte_string);
rt::forward!(FactoryBase<Factory> as NewRawStringWithMap_2: new_raw_string_with_map(&self, length: u32, map: Tagged<Map>, allocation: AllocationType, hint: AllocationHint) -> MaybeHandle<SeqTwoByteString> = Self::new_raw_string_with_map_seq_two_byte_string);
rt::forward!(FactoryBase<LocalFactory> as NewRawStringWithMap: new_raw_string_with_map(&self, length: u32, map: Tagged<Map>, allocation: AllocationType, hint: AllocationHint) -> MaybeHandle<SeqOneByteString> = Self::new_raw_string_with_map_seq_one_byte_string);
rt::forward!(FactoryBase<LocalFactory> as NewRawStringWithMap_2: new_raw_string_with_map(&self, length: u32, map: Tagged<Map>, allocation: AllocationType, hint: AllocationHint) -> MaybeHandle<SeqTwoByteString> = Self::new_raw_string_with_map_seq_two_byte_string);

pub trait NewRawStringWithMap: Sized {
    unsafe fn new_raw_string_with_map(
        &self,
        length: u32,
        map: Tagged<Map>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle<SeqOneByteString>;
}

pub trait RefineAllocationTypeForInPlaceInternalizableString: Sized {
    unsafe fn refine_allocation_type_for_in_place_internalizable_string(
        &self,
        allocation: AllocationType,
        string_map: Tagged<Map>,
    ) -> AllocationType;
}

pub trait NewRawStringWithMap_2: Sized {
    unsafe fn new_raw_string_with_map(
        &self,
        length: u32,
        map: Tagged<Map>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle<SeqTwoByteString>;
}

rt::forward!(FactoryBase<Factory> as NewConsString: new_cons_string(&self, left: Handle_2<String>, right: Handle_2<String>, allocation: AllocationType) -> MaybeHandle<String> = Self::new_cons_string_left_handle);
rt::forward!(FactoryBase<LocalFactory> as NewConsString: new_cons_string(&self, left: Handle_2<String>, right: Handle_2<String>, allocation: AllocationType) -> MaybeHandle<String> = Self::new_cons_string_left_handle);
rt::forward!(FactoryBase<Factory> as NewStringFromOneByte: new_string_from_one_byte(&self, string: Vector<u8>, allocation: AllocationType) -> MaybeHandle<String> = Self::new_string_from_one_byte);
rt::forward!(FactoryBase<LocalFactory> as NewStringFromOneByte: new_string_from_one_byte(&self, string: Vector<u8>, allocation: AllocationType) -> MaybeHandle<String> = Self::new_string_from_one_byte);

#[inline(always)]
pub unsafe fn string_view_to_string<Impl: Copy>(
    factory: Ptr<FactoryBase<Impl>>,
    string: string_view,
    mode: NumberCacheMode,
) -> Handle_2<String>
where
    FactoryBase<Impl>: NewStringFromOneByte,
{
    // We tenure the allocated string since it is referenced from the
    // number-string cache which lives in the old space.
    let type_: AllocationType =
        if matches!(mode, NumberCacheMode::Ignore) { AllocationType::Young } else { AllocationType::Old };
    factory.new_string_from_ascii_checked_string_view(string, type_)
}

pub trait DoubleToString: Sized {
    unsafe fn double_to_string(&self, value: f64, canonicalize: bool, mode: NumberCacheMode) -> Handle_2<String>;
}

pub trait SmiToString: Sized {
    unsafe fn smi_to_string(&self, number: TaggedSmi, mode: NumberCacheMode) -> Handle_2<String>;
}

rt::forward!(FactoryBase<Factory> as DoubleToString: double_to_string(&self, value: f64, canonicalize: bool, mode: NumberCacheMode) -> Handle_2<String> = Self::double_to_string);
rt::forward!(FactoryBase<LocalFactory> as DoubleToString: double_to_string(&self, value: f64, canonicalize: bool, mode: NumberCacheMode) -> Handle_2<String> = Self::double_to_string);
rt::forward!(FactoryBase<Factory> as SmiToString: smi_to_string(&self, number: TaggedSmi, mode: NumberCacheMode) -> Handle_2<String> = Self::smi_to_string);
rt::forward!(FactoryBase<LocalFactory> as SmiToString: smi_to_string(&self, number: TaggedSmi, mode: NumberCacheMode) -> Handle_2<String> = Self::smi_to_string);

pub trait ModuleInfoMap: Sized {
    unsafe fn module_info_map(&self) -> Handle_2<Map>;
}

rt::forward!(FactoryBase<Factory> as NewSharedFunctionInfo: new_shared_function_info(&self, allocation: AllocationType) -> Handle_2<SharedFunctionInfo> = Self::new_shared_function_info);
rt::forward!(FactoryBase<LocalFactory> as NewSharedFunctionInfo: new_shared_function_info(&self, allocation: AllocationType) -> Handle_2<SharedFunctionInfo> = Self::new_shared_function_info);
rt::forward!(FactoryBase<Factory> as AllocateRawOneByteInternalizedString: allocate_raw_one_byte_internalized_string(&self, length: i32, raw_hash_field: u32) -> Handle_2<SeqOneByteString> = Self::allocate_raw_one_byte_internalized_string);
rt::forward!(FactoryBase<LocalFactory> as AllocateRawOneByteInternalizedString: allocate_raw_one_byte_internalized_string(&self, length: i32, raw_hash_field: u32) -> Handle_2<SeqOneByteString> = Self::allocate_raw_one_byte_internalized_string);
rt::forward!(FactoryBase<Factory> as AllocateRawTwoByteInternalizedString: allocate_raw_two_byte_internalized_string(&self, length: i32, raw_hash_field: u32) -> Handle_2<SeqTwoByteString> = Self::allocate_raw_two_byte_internalized_string);
rt::forward!(FactoryBase<LocalFactory> as AllocateRawTwoByteInternalizedString: allocate_raw_two_byte_internalized_string(&self, length: i32, raw_hash_field: u32) -> Handle_2<SeqTwoByteString> = Self::allocate_raw_two_byte_internalized_string);
rt::forward!(FactoryBase<Factory> as AllocateRawArray: allocate_raw_array(&self, size: i32, allocation: AllocationType, hint: AllocationHint, alignment: AllocationAlignment) -> TaggedHeapObject = Self::allocate_raw_array);
rt::forward!(FactoryBase<LocalFactory> as AllocateRawArray: allocate_raw_array(&self, size: i32, allocation: AllocationType, hint: AllocationHint, alignment: AllocationAlignment) -> TaggedHeapObject = Self::allocate_raw_array);
rt::forward!(FactoryBase<Factory> as AllocateRawWithImmortalMap: allocate_raw_with_immortal_map(&self, size: i32, allocation: AllocationType, map: Tagged<Map>, alignment: AllocationAlignment, hint: AllocationHint) -> TaggedHeapObject = Self::allocate_raw_with_immortal_map);
rt::forward!(FactoryBase<LocalFactory> as AllocateRawWithImmortalMap: allocate_raw_with_immortal_map(&self, size: i32, allocation: AllocationType, map: Tagged<Map>, alignment: AllocationAlignment, hint: AllocationHint) -> TaggedHeapObject = Self::allocate_raw_with_immortal_map);

pub trait AllocateRaw: Sized {
    unsafe fn allocate_raw(
        &self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject;
}

rt::forward!(FactoryBase<Factory> as AllocateRaw: allocate_raw(&self, size: i32, allocation: AllocationType, alignment: AllocationAlignment, hint: AllocationHint) -> TaggedHeapObject = Self::allocate_raw);
rt::forward!(FactoryBase<LocalFactory> as AllocateRaw: allocate_raw(&self, size: i32, allocation: AllocationType, alignment: AllocationAlignment, hint: AllocationHint) -> TaggedHeapObject = Self::allocate_raw);

pub trait EmptySwissPropertyDictionary: Sized {
    unsafe fn empty_swiss_property_dictionary(&self) -> Handle_2<SwissNameDictionary>;
}

pub trait NewByteArray: Sized {
    unsafe fn new_byte_array(
        &self,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_2<ByteArray>;
}

pub trait ExternalInternalizedOneByteStringMap: Sized {
    unsafe fn external_internalized_one_byte_string_map(&self) -> Handle_2<Map>;
}

pub trait ExternalInternalizedTwoByteStringMap: Sized {
    unsafe fn external_internalized_two_byte_string_map(&self) -> Handle_2<Map>;
}

pub trait InternalizedOneByteStringMap: Sized {
    unsafe fn internalized_one_byte_string_map(&self) -> Handle_2<Map>;
}

pub trait InternalizedTwoByteStringMap: Sized {
    unsafe fn internalized_two_byte_string_map(&self) -> Handle_2<Map>;
}

rt::forward!(FactoryBase<Factory> as RefineAllocationTypeForInPlaceInternalizableString: refine_allocation_type_for_in_place_internalizable_string(&self, allocation: AllocationType, string_map: Tagged<Map>) -> AllocationType = Self::refine_allocation_type_for_in_place_internalizable_string);
rt::forward!(FactoryBase<LocalFactory> as RefineAllocationTypeForInPlaceInternalizableString: refine_allocation_type_for_in_place_internalizable_string(&self, allocation: AllocationType, string_map: Tagged<Map>) -> AllocationType = Self::refine_allocation_type_for_in_place_internalizable_string);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewJSDispatchHandleClosure<Impl> {
    pub result: Ptr<optional_3<JSDispatchHandle>>,
    pub jdt: Ptr<JSDispatchTable>,
    pub space: Ptr<Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>>>,
    pub parameter_count: Ptr<u16>,
    pub code: Ptr<handles::DirectHandle<Code>>,
    pub _of: PhantomData<Impl>,
}

impl<Impl: Copy> NewJSDispatchHandleClosure<Impl> {
    #[inline]
    pub unsafe fn call(&self) -> bool {
        *self.result.m() =
            self.jdt.try_allocate_and_initialize_entry(*self.space, *self.parameter_count, (*self.code).deref());
        self.result.base.has_value()
    }
}
