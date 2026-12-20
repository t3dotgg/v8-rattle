// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-run-utils.cc, test/common/wasm/wasm-run-utils.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::fill::fill_u8_ptr_i32;
use crate::lib::__memory::shared_ptr::{
    make_shared_WasmModule_0, shared_ptr_NativeModule, shared_ptr_WasmModule, shared_ptr_WasmWrapperHandle,
    shared_ptr_WireBytesStorage, shared_ptr_const_WasmModule,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{CmpEQImpl_i32_usize, V8_Fatal};
use crate::src::base::macros::{RoundUp_usize, bit_cast_usize_f64};
use crate::src::base::memory::{
    WriteUnalignedValue_Simd128, WriteUnalignedValue_f32, WriteUnalignedValue_f64, WriteUnalignedValue_i32,
    WriteUnalignedValue_isize,
};
use crate::src::base::strong_alias::{SafeHeapObjectSize, SharedFlag};
use crate::src::base::unique_array::{UniqueArray_const_u8, UniqueArray_u8};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{
    OneByteVector, VectorOf_u8, Vector_MachineType, Vector_const_DirectHandle_Object, Vector_const_i32, Vector_const_u8,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::{FunctionSig, SignatureBuilder_FunctionSig_ValueType, Signature_CanonicalValueType};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, WasmCodePointer, allocation_type, kTaggedAligned};
use crate::src::copies::base::logging::{CmpEQImpl_i32_u32, CmpEQImpl_u32_u32, CmpGTImpl_i32_usize, CmpLTImpl_u32_u32};
use crate::src::copies::base::macros::{RoundUp_u32, bit_cast_u32_f32};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_DebugSideTable;
use crate::src::copies::lib::__optional::optional::optional_shared_ptr_WasmWrapperHandle;
use crate::src::copies::lib::__vector::vector::{
    vector_TypeDefinition, vector_WasmDataSegment, vector_WasmFunction, vector_WasmGlobal, vector_WasmMemory,
    vector_WasmTable, vector_WasmTag,
};
use crate::src::copies::lib::initializer_list::initializer_list_const_u8;
use crate::src::execution::execution::{Execution, execution_message_handling};
use crate::src::execution::isolate::{Isolate, SaveContext};
use crate::src::flags::flags::{FlagValue_bool, FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_ByteArray, DirectHandle_FixedArray, DirectHandle_HeapObject, DirectHandle_JSFunction,
    DirectHandle_JSReceiver, DirectHandle_Object, DirectHandle_ProtectedFixedArray, DirectHandle_TrustedFixedArray,
    DirectHandle_TrustedObject, DirectHandle_WasmDispatchTable, DirectHandle_WasmInstanceObject,
    DirectHandle_WasmInternalFunction, DirectHandle_WasmMemoryObject, DirectHandle_WasmTrustedInstanceData,
    HandleScope, direct_handle_TrustedObject, direct_handle_WasmTrustedInstanceData,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Map, MaybeDirectHandle_Object};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::{
    Cast_HeapNumber_Object_Tagged, Cast_JSFunction_d281, Cast_String__Object_Tagged, TrustedCast_5447,
    TrustedCast_TrustedObject_Object_Tagged, TrustedCast_WasmDispatchTable_Object_Tagged,
    TrustedCast_WasmImportData_bf6c,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{TaggedArrayBase_FixedArray_Object, TaggedArrayBase_a8fc, TaggedArrayBase_bb52};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase_ByteArray_u8, TrustedFixedAddressArray};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::IsHeapNumber;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::managed::{CppGCManaged_BackingStore_Ptr, TrustedManaged_BackingStore};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::pod_array::{PodArrayBase_WireBytesRef_TrustedByteArray, TrustedPodArray_WireBytesRef};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_FixedArray, Tagged_Object, Tagged_Union_Smi_TrustedObject, Tagged_WasmDispatchTable,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::baseline::liftoff_compiler::{ExecuteLiftoffCompilation, LiftoffOptions, location_kind_for_deopt};
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::compilation_environment::{CompilationEnv, CompilationState};
use crate::src::wasm::constant_expression::ConstantExpression;
use crate::src::wasm::function_body_decoder::{FunctionBody, ValidateFunctionBody};
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit, kAlreadyValidated};
use crate::src::wasm::local_decl_encoder::LocalDeclEncoder;
use crate::src::wasm::module_instantiate::{
    CreateMapForType, ResolvedWasmImport, import_call_kind, kNoSuspend, kPrecreateExternal,
};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalValueType, ModuleTypeIndex, TypeIndex, ValueType, kF32, kF64, kI32, kI64, kNoSuperType,
    kS128, ref_type_kind,
};
use crate::src::wasm::wasm_code_manager::{
    NativeModule, WasmCode, WasmCodeManager, WasmCodeRefScope, native_module_remove_filter,
};
use crate::src::wasm::wasm_constants::kWasmPageSize;
use crate::src::wasm::wasm_debug::DebugInfo;
use crate::src::wasm::wasm_engine::{GetWasmEngine, GetWasmImportWrapperCache, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_js::WasmJs;
use crate::src::wasm::wasm_module::{
    AddressType, LazilyGeneratedNames, UpdateComputedInformation, WasmDataSegment, WasmFunction, WasmGlobal,
    WasmModule, WasmTable, WireBytesRef, address_type,
};
use crate::src::wasm::wasm_objects::{
    ImportedFunctionEntry, WasmDispatchTable, WasmDispatchTableForImports, WasmExceptionTag, WasmFuncRef,
    WasmInstanceObject, WasmInternalFunction, WasmMemoryObject, WasmModuleObject, WasmTableObject,
    WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_opcodes::kExprEnd;
use crate::src::wasm::wasm_result::{VoidResult, WasmError};
use crate::src::wasm::wasm_tier::{
    ExecutionTier, ForDebugging, execution_tier, kDebugging, kForDebugging, kNotForDebugging,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperCache_ImportWrapperCacheKey;
use crate::src::wasm::well_known_imports::{WellKnownImportsList, well_known_import};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::lib::__optional::optional::{
    __optional_storage_base_DirectHandleVector_JSFunction, optional_DirectHandleVector_JSFunction,
    optional_WasmCompilationResult,
};
use crate::test_::common::copies::lib::__vector::vector::vector_unique_ptr_WasmFunctionCompiler;
use crate::test_::common::copies::src::base::logging::CmpNEImpl_MachineType_ref_MachineType_ref;
use crate::test_::common::copies::src::handles::handles::DirectHandleVector_JSFunction;
use crate::test_::common::copies::src::objects::casting::{Cast_HeapObject_Null_Handle, Cast_HeapObject_WasmNull_Handle};
#[cfg(feature = "tests")]
use crate::test_::shared::copies::src::base::logging::{CmpEQImpl_f64_f64, CmpEQImpl_f64_i32};
#[cfg(feature = "tests")]
use crate::test_::shared::copies::src::base::vector::VectorOf_const_u8;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_e87b;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::test_::common::value_helper::FloatCompareWrapper_f64;

// Helper Functions.
pub unsafe fn IsSameNan_u16(expected: u16, actual: u16) -> bool {
    // Sign is non-deterministic.
    let expected_bits: u16 = expected & !0x8000;
    let actual_bits: u16 = actual & !0x8000;
    expected_bits == actual_bits
}

pub unsafe fn IsSameNan(expected: f32, actual: f32) -> bool {
    // Sign is non-deterministic.
    let expected_bits: u32 = bit_cast_u32_f32(&raw const expected) & !0x80000000;
    let actual_bits: u32 = bit_cast_u32_f32(&raw const actual) & !0x80000000;
    // Some implementations convert signaling NaNs to quiet NaNs.
    expected_bits == actual_bits || (expected_bits | 0x00400000) == actual_bits
}

pub unsafe fn IsSameNan_f64(expected: f64, actual: f64) -> bool {
    // Sign is non-deterministic.
    let expected_bits: usize = bit_cast_usize_f64(&raw const expected) & !0x8000000000000000;
    let actual_bits: usize = bit_cast_usize_f64(&raw const actual) & !0x8000000000000000;
    // Some implementations convert signaling NaNs to quiet NaNs.
    expected_bits == actual_bits || (expected_bits | 0x0008000000000000) == actual_bits
}

pub unsafe fn GetDispatchTable(
    instance: DirectHandle_WasmTrustedInstanceData,
    table_index: u32,
) -> Tagged_WasmDispatchTable {
    let table = TaggedArrayBase_a8fc::get(
        WasmTrustedInstanceData::dispatch_tables(instance.op_arrow().op_arrow().op_arrow()).op_arrow()
            as *const TaggedArrayBase_a8fc,
        table_index,
    )
    .base;
    TrustedCast_WasmDispatchTable_Object_Tagged(table, SourceLocation::CurrentIfDebug())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTargetAndImplicitArg {
    pub implicit_arg_: DirectHandle_TrustedObject,
    pub call_target_: WasmCodePointer,
}

impl FunctionTargetAndImplicitArg {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        target_instance_data: DirectHandle_WasmTrustedInstanceData,
        target_func_index: i32,
    ) -> Self {
        let mut this = Self { implicit_arg_: DirectHandle_TrustedObject::new(), call_target_: WasmCodePointer::new() };
        this.implicit_arg_ = DirectHandle_TrustedObject::new_WasmTrustedInstanceData(target_instance_data);
        if target_func_index
            < (*WasmTrustedInstanceData::module(target_instance_data.op_arrow().op_arrow().op_arrow()))
                .num_imported_functions as i32
        {
            // The function in the target instance was imported. Load the ref from the
            // dispatch table for imports.
            this.implicit_arg_ = direct_handle_TrustedObject(
                TrustedCast_TrustedObject_Object_Tagged(
                    WasmDispatchTableForImports::implicit_arg(
                        WasmTrustedInstanceData::dispatch_table_for_imports(
                            target_instance_data.op_arrow().op_arrow().op_arrow(),
                        )
                        .op_arrow(),
                        target_func_index,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
        }
        this.call_target_ = WasmTrustedInstanceData::GetCallTarget(
            target_instance_data.op_arrow().op_arrow().op_arrow(),
            target_func_index as u32,
        );
        this
    }

    // The "implicit_arg" will be a WasmTrustedInstanceData or a WasmImportData.
    #[inline]
    pub unsafe fn implicit_arg(this: *mut Self) -> DirectHandle_TrustedObject { (*this).implicit_arg_ }

    #[inline]
    pub unsafe fn call_target(this: *mut Self) -> WasmCodePointer { (*this).call_target_ }
}

impl TestingModuleBuilder {
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        maybe_import: *mut ManuallyImportedJSFunction,
        tier: TestExecutionTier,
        isolate: *mut Isolate,
    ) {
        (*this).module_ = make_shared_WasmModule_0();
        (*this).isolate_ = isolate;
        (*this).enabled_features_ = WasmEnabledFeatures::FromIsolate((*this).isolate_);
        (*this).global_offset_ = 0;
        (*this).mem0_start_ = std::ptr::null_mut::<u8>();
        (*this).mem0_size_ = 0;
        (*this).execution_tier_ = tier;
        (*this).instance_object_ = DirectHandle_WasmInstanceObject::new();
        (*this).trusted_instance_data_ = DirectHandle_WasmTrustedInstanceData::new();
        (*this).native_module_ = std::ptr::null_mut::<NativeModule>();
        (*this).max_steps_ = kMaxNumSteps;
        // In this test setup, the NativeModule gets allocated before functions get
        // added. The tiering budget array, which gets allocated in the NativeModule
        // constructor, therefore does not have slots for functions that get added
        // later. By disabling dynamic tiering, the tiering budget does not get
        // accessed by generated code.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).wasm_dynamic_tiering, false);
        WasmJs::Install((*this).isolate_);
        (*(*this).module_.op_arrow()).untagged_globals_buffer_size = kMaxGlobalsSize;
        let mut maybe_import_index: u32 = 0;
        if !maybe_import.is_null() {
            // Manually add an imported function before any other functions.
            // This must happen before the instance object is created, since the
            // instance object allocates import entries.
            maybe_import_index = Self::AddFunction(this, (*maybe_import).sig, std::ptr::null::<i8>(), Self::kImport);
        }
        (*this).instance_object_ = Self::InitInstanceObject(this);
        (*this).trusted_instance_data_ = direct_handle_WasmTrustedInstanceData(
            WasmInstanceObject::trusted_data(
                (*this).instance_object_.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate((*this).isolate_),
            ),
            (*this).isolate_,
        );
        WasmTrustedInstanceData::set_tables(
            (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
            Tagged_FixedArray::new_ReadOnly_FixedArray(
                ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).empty_fixed_array(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        if !maybe_import.is_null() {
            let mut code_ref_scope = rt::room!(WasmCodeRefScope);
            WasmCodeRefScope::ctor(&raw mut code_ref_scope);
            let _code_ref_scope = rt::guard(&raw mut code_ref_scope);
            // Manually compile an import wrapper and insert it into the instance.
            let sig_index = TypeCanonicalizer::AddRecursiveGroup(GetTypeCanonicalizer(), (*maybe_import).sig);
            let sig = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), sig_index);
            let type_ = CanonicalValueType::Ref(
                sig_index,
                SharedFlag::base_new_bool_ref_758fd(false),
                ref_type_kind::kFunction,
            );
            let mut resolved = rt::room!(ResolvedWasmImport);
            ResolvedWasmImport::ctor(
                &raw mut resolved,
                DirectHandle_WasmTrustedInstanceData::new(),
                -1,
                DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction((*maybe_import).js_function),
                type_,
                sig,
                well_known_import::kUninstantiated,
            );
            let kind = ResolvedWasmImport::kind(&raw const resolved);
            let callable = ResolvedWasmImport::callable(&raw const resolved);
            let mut expected_arity =
                Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) as i32;
            if kind == import_call_kind::kJSFunction {
                expected_arity = SharedFunctionInfo::internal_formal_parameter_count_without_receiver(
                    JSFunction::shared(
                        Cast_JSFunction_d281(callable, SourceLocation::CurrentIfDebug())
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                    )
                    .op_arrow(),
                ) as i32;
            }
            let mut wrapper_handle = WasmWrapperCache_ImportWrapperCacheKey::GetCompiled(
                GetWasmImportWrapperCache() as *mut WasmWrapperCache_ImportWrapperCacheKey,
                isolate,
                ImportWrapperCacheKey::new(kind, sig, expected_arity, kNoSuspend),
            );
            let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
            ImportedFunctionEntry::SetWasmToWrapper(
                &mut ImportedFunctionEntry::new((*this).trusted_instance_data_, maybe_import_index as i32),
                (*this).isolate_,
                callable,
                shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(&raw mut wrapper_handle),
                ResolvedWasmImport::suspend(&raw const resolved),
                sig,
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        if NativeModule::HasDebugInfo((*this).native_module_) {
            DebugInfo::RemoveIsolate(NativeModule::GetDebugInfo((*this).native_module_), (*this).isolate_);
        }
        // When the native module dies and is erased from the cache, it is expected to
        // have either valid bytes or no bytes at all.
        NativeModule::SetWireBytes((*this).native_module_, &mut rt::scoped(UniqueArray_const_u8::new()).0);
        shared_ptr_WasmModule::dtor(&raw mut (*this).module_);
    }

    pub unsafe fn AddMemory(
        this: *mut Self,
        size: u32,
        mut shared: SharedFlag,
        address_type: AddressType,
        mut max_size: optional_usize,
    ) -> *mut u8 {
        let _cmp = CmpEQImpl_i32_usize(0, vector_WasmMemory::size(&raw const (*(*this).module_.op_arrow()).memories));
        rt::check!(_cmp, V8_Fatal, c"0 == module_->memories.size()");
        rt::check!((*this).mem0_start_.is_null(), V8_Fatal, c"(mem0_start_) == nullptr");
        let _cmp = CmpEQImpl_i32_u32(0, (*this).mem0_size_);
        rt::check!(_cmp, V8_Fatal, c"0 == mem0_size_");
        let _cmp = CmpEQImpl_u32_u32(
            0,
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
                &raw const (*WasmTrustedInstanceData::memory_objects(
                    (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
                )
                .op_arrow())
                .base
                .base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0u == trusted_instance_data_->memory_objects()->length().value()");
        let initial_pages = (RoundUp_u32(size, kWasmPageSize as isize) as usize / kWasmPageSize) as u32;
        let maximum_pages: u32 = if max_size.base.base.base.base.base.__Cr_has_value_const_914d6() {
            (RoundUp_usize(*optional_usize::value(&raw mut max_size), kWasmPageSize as isize) / kWasmPageSize) as u32
        } else {
            initial_pages
        };
        // Allocate heap objects before resizing module_->memories so heap
        // verification sees consistent array lengths if GC triggers during
        // allocation.
        let memory_object: DirectHandle_WasmMemoryObject = WasmMemoryObject::New(
            (*this).isolate_,
            initial_pages as i32,
            maximum_pages as i32,
            shared,
            address_type,
            MaybeDirectHandle_Map::new(),
        )
        .ToHandleChecked();
        let memory_objects = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            1,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        TaggedArrayBase_FixedArray_Object::set(
            memory_objects.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            0,
            Tagged_Object::new_TaggedImpl_1_usize(memory_object.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        let memory_bases_and_sizes = TrustedFixedAddressArray::New((*this).isolate_, 2);
        let shared_memory_backing_stores = DirectHandle_ProtectedFixedArray::new_ProtectedFixedArray(
            if *SharedFlag::base_value_a8cdf(&raw mut shared) {
                FactoryBase_Factory::NewProtectedFixedArray(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                    1,
                )
            } else {
                Factory::empty_protected_fixed_array(Isolate::factory((*this).isolate_))
            },
        );
        vector_WasmMemory::resize(&raw mut (*(*this).module_.op_arrow()).memories, 1);
        let memory = vector_WasmMemory::op_index(&raw mut (*(*this).module_.op_arrow()).memories, 0);
        (*memory).initial_pages = initial_pages;
        (*memory).maximum_pages = maximum_pages as usize;
        (*memory).address_type = address_type;
        (*memory).is_shared = shared;
        UpdateComputedInformation(memory);
        WasmTrustedInstanceData::set_memory_objects(
            (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
            memory_objects.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        WasmTrustedInstanceData::set_memory_bases_and_sizes(
            (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
            memory_bases_and_sizes.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        WasmTrustedInstanceData::set_shared_memory_backing_stores(
            (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
            shared_memory_backing_stores.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        (*this).mem0_start_ = BackingStore::buffer_start(CppGCManaged_BackingStore_Ptr::op_arrow(
            &mut rt::scoped(WasmMemoryObject::backing_store(memory_object.op_arrow().op_arrow().op_arrow())).0,
        )) as *mut u8;
        (*this).mem0_size_ = size;
        rt::check!(size == 0 || !(*this).mem0_start_.is_null(), V8_Fatal, c"size == 0 || mem0_start_");
        // Keep memory_bases_and_sizes zero-initialized until UseInInstance populates
        // shared_memory_backing_stores and calls SetRawMemory, so heap verification
        // succeeds if GC triggers inside UseInInstance.
        WasmMemoryObject::UseInInstance((*this).isolate_, memory_object, (*this).trusted_instance_data_, 0);
        if !*SharedFlag::base_value_a8cdf(&raw mut shared) {
            // TODO(wasm): Delete the following line when test-run-wasm will use a
            // multiple of kPageSize as memory size. At the moment, this is used to
            // shrink non-shared memory to a sub-page size for testing purposes.
            WasmTrustedInstanceData::SetRawMemory(
                (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
                0,
                (*this).mem0_start_,
                (*this).mem0_size_ as usize,
            );
        }
        (*this).mem0_start_
    }

    pub unsafe fn AddFunction(
        this: *mut Self,
        sig: *const FunctionSig,
        name: *const i8,
        type_: TestingModuleBuilder_FunctionType,
    ) -> u32 {
        if vector_WasmFunction::size(&raw const (*(*this).module_.op_arrow()).functions) == 0 {
            // TODO(titzer): Reserving space here to avoid the underlying WasmFunction
            // structs from moving.
            vector_WasmFunction::reserve(&raw mut (*(*this).module_.op_arrow()).functions, kMaxFunctions as usize);
            WellKnownImportsList::Initialize(
                &raw mut (*(*this).module_.op_arrow()).type_feedback.well_known_imports,
                kMaxFunctions as i32,
            );
        }
        let index = vector_WasmFunction::size(&raw const (*(*this).module_.op_arrow()).functions) as u32;
        vector_WasmFunction::push_back(
            &raw mut (*(*this).module_.op_arrow()).functions,
            &mut WasmFunction {
                sig,
                func_index: index,
                sig_index: ModuleTypeIndex { base: TypeIndex { index: 0 } },
                code: WireBytesRef::new_u32(0, 0),
                imported: false,
                exported: false,
                declared: false,
                exact: false,
            },
        );
        if type_ as i32 == Self::kImport as i32 {
            let p_1 = &raw mut (*(*this).module_.op_arrow()).num_imported_functions;
            *p_1 = (*p_1).wrapping_add(1);
            (*vector_WasmFunction::back(&raw mut (*(*this).module_.op_arrow()).functions)).imported = true;
        } else {
            let p_2 = &raw mut (*(*this).module_.op_arrow()).num_declared_functions;
            *p_2 = (*p_2).wrapping_add(1);
        }
        if !name.is_null() {
            let name_vec = OneByteVector(name);
            LazilyGeneratedNames::AddForTesting(
                &raw mut (*(*this).module_.op_arrow()).lazily_generated_names,
                index as i32,
                WireBytesRef::new_u32(Self::AddBytes(this, name_vec), name_vec.size() as u32),
            );
        }
        if !(*this).trusted_instance_data_.is_null() {
            let func_refs = FactoryBase_Factory::NewFixedArrayWithZeroes(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                vector_WasmFunction::size(&raw const (*(*this).module_.op_arrow()).functions) as u32,
                allocation_type::kYoung,
            );
            WasmTrustedInstanceData::set_func_refs(
                (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
                func_refs.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        index
    }

    pub unsafe fn InitializeWrapperCache(this: *mut Self) {
        TypeCanonicalizer::PrepareForCanonicalTypeId(
            (*this).isolate_,
            WasmModule::MaxCanonicalTypeIndex((*this).module_.op_arrow()),
            SharedFlag::base_new_bool_ref_a8397((*(*this).module_.op_arrow()).has_shared_part),
        );
        let maps = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            vector_TypeDefinition::size(&raw const (*(*this).module_.op_arrow()).types) as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let mut index: u32 = 0;
        while (index as usize) < vector_TypeDefinition::size(&raw const (*(*this).module_.op_arrow()).types) {
            CreateMapForType(
                (*this).isolate_,
                (*this).module_.get(),
                ModuleTypeIndex { base: TypeIndex { index } },
                maps,
            );
            index = index.wrapping_add(1);
        }
        WasmTrustedInstanceData::set_managed_object_maps(
            (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
            maps.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn WrapCode(this: *mut Self, index: u32) -> DirectHandle_JSFunction {
        Self::InitializeWrapperCache(this);
        let func_ref = WasmTrustedInstanceData::GetOrCreateFuncRef(
            (*this).isolate_,
            (*this).trusted_instance_data_,
            index as i32,
            kPrecreateExternal,
        );
        let internal = DirectHandle_WasmInternalFunction::new(
            WasmFuncRef::internal(
                func_ref.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate((*this).isolate_),
            ),
            (*this).isolate_,
        );
        WasmInternalFunction::GetOrCreateExternal(internal)
    }

    pub unsafe fn AddIndirectFunctionTable(
        this: *mut Self,
        function_indexes: *const u16,
        table_size: u32,
        table_type: ValueType,
    ) {
        let table_index = vector_WasmTable::size(&raw const (*(*this).module_.op_arrow()).tables) as u32;
        vector_WasmTable::emplace_back(&raw mut (*(*this).module_.op_arrow()).tables);
        let table: *mut WasmTable = vector_WasmTable::back(&raw mut (*(*this).module_.op_arrow()).tables);
        (*table).initial_size = table_size;
        (*table).maximum_size = table_size as usize;
        (*table).has_maximum_size = true;
        (*table).type_ = table_type;
        let value = DirectHandle_HeapObject::new_HeapObject(if (*table).type_.base.use_wasm_null() {
            Cast_HeapObject_WasmNull_Handle(
                FactoryBase_Factory::wasm_null(Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory),
                SourceLocation::CurrentIfDebug(),
            )
        } else {
            Cast_HeapObject_Null_Handle(
                FactoryBase_Factory::null_value(Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory),
                SourceLocation::CurrentIfDebug(),
            )
        });
        let canonical_type = WasmModule::canonical_type((*this).module_.op_arrow(), (*table).type_);
        let mut dispatch_table = DirectHandle_WasmDispatchTable::new();
        let table_obj = WasmTableObject::New(
            (*this).isolate_,
            direct_handle_WasmTrustedInstanceData(
                WasmInstanceObject::trusted_data(
                    (*this).instance_object_.op_arrow().op_arrow().op_arrow(),
                    IsolateForSandbox::new_Isolate((*this).isolate_),
                ),
                (*this).isolate_,
            ),
            (*table).type_,
            canonical_type,
            (*table).initial_size,
            (*table).has_maximum_size,
            (*table).maximum_size,
            DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(value),
            address_type::kI32,
            &raw mut dispatch_table,
            MaybeDirectHandle_Map::new(),
        );
        WasmDispatchTable::AddUse((*this).isolate_, dispatch_table, (*this).trusted_instance_data_, table_index as i32);
        // Store the shortcut to the dispatch table.
        let old_dispatch_tables = DirectHandle_ProtectedFixedArray::new(
            WasmTrustedInstanceData::dispatch_tables((*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        let old_dispatch_tables_len = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*old_dispatch_tables.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let new_dispatch_tables =
            DirectHandle_ProtectedFixedArray::new_ProtectedFixedArray(FactoryBase_Factory::NewProtectedFixedArray(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                table_index.wrapping_add(1),
            ));
        for i in 0..old_dispatch_tables_len {
            TaggedArrayBase_a8fc::set(
                new_dispatch_tables.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_a8fc,
                i,
                TaggedArrayBase_a8fc::get(
                    old_dispatch_tables.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_a8fc,
                    i,
                ),
                TaggedArrayBase_a8fc::kDefaultMode,
            );
        }
        TaggedArrayBase_a8fc::set(
            new_dispatch_tables.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_a8fc,
            table_index,
            Tagged_Union_Smi_TrustedObject::new_WasmDispatchTable(dispatch_table.op_deref()),
            TaggedArrayBase_a8fc::kDefaultMode,
        );
        if table_index == 0 {
            WasmTrustedInstanceData::set_dispatch_table0(
                (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
                dispatch_table.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        WasmTrustedInstanceData::set_dispatch_tables(
            (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
            new_dispatch_tables.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        if !function_indexes.is_null() {
            let mut code_ref_scope = rt::room!(WasmCodeRefScope);
            WasmCodeRefScope::ctor(&raw mut code_ref_scope);
            let _code_ref_scope = rt::guard(&raw mut code_ref_scope);
            for i in 0..table_size {
                let function_index = *function_indexes.offset(i as isize) as u32;
                let function: *mut WasmFunction = vector_WasmFunction::op_index(
                    &raw mut (*(*this).module_.op_arrow()).functions,
                    function_index as usize,
                );
                let sig_id = WasmModule::canonical_sig_id((*this).module_.op_arrow(), (*function).sig_index);
                let mut entry = FunctionTargetAndImplicitArg::new(
                    (*this).isolate_,
                    (*this).trusted_instance_data_,
                    (*function).func_index as i32,
                );
                let mut maybe_wrapper = rt::room!(optional_shared_ptr_WasmWrapperHandle);
                if function_index < (*(*this).module_.op_arrow()).num_imported_functions {
                    WasmDispatchTableForImports::MaybeGetWrapperHandle(
                        &raw mut maybe_wrapper,
                        WasmTrustedInstanceData::dispatch_table_for_imports(
                            (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
                        )
                        .op_arrow(),
                        function_index as i32,
                    );
                } else {
                    maybe_wrapper = optional_shared_ptr_WasmWrapperHandle::new(nullopt);
                }
                let _maybe_wrapper = rt::guard(&raw mut maybe_wrapper);
                if optional_shared_ptr_WasmWrapperHandle::to_bool(&raw const maybe_wrapper) {
                    WasmDispatchTable::SetForWrapper(
                        GetDispatchTable((*this).trusted_instance_data_, table_index).op_arrow(),
                        i as i32,
                        TrustedCast_WasmImportData_bf6c(
                            FunctionTargetAndImplicitArg::implicit_arg(&raw mut entry).op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(
                            optional_shared_ptr_WasmWrapperHandle::__Cr_op_deref_97e31(&raw mut maybe_wrapper),
                        ),
                        sig_id,
                        WasmDispatchTable::kNewEntry,
                    );
                } else {
                    WasmDispatchTable::SetForNonWrapper(
                        GetDispatchTable((*this).trusted_instance_data_, table_index).op_arrow(),
                        i as i32,
                        TrustedCast_5447(
                            FunctionTargetAndImplicitArg::implicit_arg(&raw mut entry).op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        FunctionTargetAndImplicitArg::call_target(&raw mut entry),
                        sig_id,
                        WasmDispatchTable::kNewEntry,
                    );
                }
                WasmTableObject::SetFunctionTablePlaceholder(
                    (*this).isolate_,
                    table_obj,
                    i as i32,
                    (*this).trusted_instance_data_,
                    *function_indexes.offset(i as isize) as i32,
                );
            }
        }
        let old_tables = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            WasmTrustedInstanceData::tables((*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        let new_tables = DirectHandle_FixedArray::new_FixedArray(Factory::CopyFixedArrayAndGrow(
            Isolate::factory((*this).isolate_),
            old_tables,
            1,
            allocation_type::kYoung,
        ));
        TaggedArrayBase_FixedArray_Object::set(
            new_tables.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
                &raw const (*old_tables.op_arrow().op_arrow().op_arrow()).base.base,
            )),
            Tagged_Object::new_TaggedImpl_1_usize(table_obj.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        WasmTrustedInstanceData::set_tables(
            (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
            new_tables.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn AddBytes(this: *mut Self, bytes: Vector_const_u8) -> u32 {
        let old_bytes = NativeModule::wire_bytes((*this).native_module_);
        let old_size = old_bytes.size() as u32;
        // Avoid placing strings at offset 0, this might be interpreted as "not
        // set", e.g. for function names.
        let bytes_offset: u32 = if old_size != 0 { old_size } else { 1 };
        let new_size: usize = (bytes_offset as usize).wrapping_add(bytes.size());
        let mut new_bytes = rt::room!(UniqueArray_u8);
        UniqueArray_u8::New(&raw mut new_bytes, new_size);
        let _new_bytes = rt::guard(&raw mut new_bytes);
        if old_size > 0 {
            rt::memcpy(
                UniqueArray_u8::begin(&raw const new_bytes) as *mut rt::c_void,
                old_bytes.begin() as *const rt::c_void,
                old_size as usize,
            );
        } else {
            // Set the unused byte. It is never decoded, but the bytes are used as the
            // key in the native module cache.
            *UniqueArray_u8::op_index(&raw const new_bytes, 0) = 0;
        }
        rt::memcpy(
            UniqueArray_u8::begin(&raw const new_bytes).offset(bytes_offset as isize) as *mut rt::c_void,
            bytes.begin() as *const rt::c_void,
            bytes.size(),
        );
        {
            rt::temp!(t_1, UniqueArray_const_u8);
            NativeModule::SetWireBytes((*this).native_module_, {
                UniqueArray_const_u8::ctor_u8(t_1.p(), &raw mut new_bytes);
                t_1.live()
            });
        }
        bytes_offset
    }

    pub unsafe fn AddException(this: *mut Self, mut sig: *const FunctionSig) -> u32 {
        let index = vector_WasmTag::size(&raw const (*(*this).module_.op_arrow()).tags) as u32;
        vector_WasmTag::emplace_back_aec5(
            &raw mut (*(*this).module_.op_arrow()).tags,
            &raw mut sig,
            &mut Self::AddSignature(this, sig),
        );
        let tag = WasmExceptionTag::New((*this).isolate_, index as i32);
        let mut table = DirectHandle_TrustedFixedArray::new_Tagged_TrustedFixedArray(
            WasmTrustedInstanceData::tags_table((*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        table = DirectHandle_TrustedFixedArray::new_TrustedFixedArray(Factory::CopyTrustedFixedArrayAndGrow(
            Isolate::factory((*this).isolate_),
            table,
            1,
            allocation_type::kTrusted,
        ));
        WasmTrustedInstanceData::set_tags_table(
            (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
            table.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        TaggedArrayBase_bb52::set(
            table.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_bb52,
            index,
            Tagged_Object::new_TaggedImpl_1_usize(tag.op_deref().base.base),
            TaggedArrayBase_bb52::kDefaultMode,
        );
        index
    }

    pub unsafe fn AddPassiveDataSegment(this: *mut Self, bytes: Vector_const_u8) -> u32 {
        let index = vector_WasmDataSegment::size(&raw const (*(*this).module_.op_arrow()).data_segments) as u32;
        // Add a passive data segment. This isn't used by function compilation, but
        // but it keeps the index in sync. The data segment's source will not be
        // correct, since we don't store data in the module wire bytes.
        vector_WasmDataSegment::push_back(
            &raw mut (*(*this).module_.op_arrow()).data_segments,
            &mut WasmDataSegment::PassiveForTesting(),
        );
        // The num_declared_data_segments (from the DataCount section) is used
        // to validate the segment index, during function compilation.
        (*(*this).module_.op_arrow()).num_declared_data_segments = index.wrapping_add(1);
        let new_data_segments = TrustedPodArray_WireBytesRef::New((*this).isolate_, index.wrapping_add(1));
        for i in 0..index {
            PodArrayBase_WireBytesRef_TrustedByteArray::set(
                new_data_segments.op_arrow().op_arrow().op_arrow() as *mut PodArrayBase_WireBytesRef_TrustedByteArray,
                i,
                &PodArrayBase_WireBytesRef_TrustedByteArray::get(
                    WasmTrustedInstanceData::data_segments(
                        (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
                    )
                    .op_arrow() as *mut PodArrayBase_WireBytesRef_TrustedByteArray,
                    i,
                ),
            );
        }
        let new_segment_offset = Self::AddBytes(this, bytes);
        PodArrayBase_WireBytesRef_TrustedByteArray::set(
            new_data_segments.op_arrow().op_arrow().op_arrow() as *mut PodArrayBase_WireBytesRef_TrustedByteArray,
            index,
            &WireBytesRef::new_u32(new_segment_offset, bytes.size() as u32),
        );
        WasmTrustedInstanceData::set_data_segments(
            (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
            new_data_segments.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        index
    }

    pub unsafe fn AddGlobal(this: *mut Self, type_: ValueType) -> *const WasmGlobal {
        let size: u8 = type_.base.value_kind_size();
        (*this).global_offset_ = RoundUp_u32((*this).global_offset_, size as isize);
        // Make sure that the returned pointer stays valid by pre-reserving enough
        // space.
        vector_WasmGlobal::reserve(&raw mut (*(*this).module_.op_arrow()).globals, kMaxGlobalsSize as usize);
        vector_WasmGlobal::push_back(
            &raw mut (*(*this).module_.op_arrow()).globals,
            &mut WasmGlobal {
                type_,
                mutability: true,
                init: ConstantExpression::new(),
                mutable_imported_global_index: (*this).global_offset_,
                shared: SharedFlag::base_new_bool_ref_758fd(false),
                imported: false,
                exported: false,
                initializer_ends_with_struct_new: false,
            },
        );
        (*this).global_offset_ = (*this).global_offset_.wrapping_add(size as u32);
        let _cmp = CmpLTImpl_u32_u32((*this).global_offset_, kMaxGlobalsSize);
        rt::check!(_cmp, V8_Fatal, c"global_offset_ < kMaxGlobalsSize");
        vector_WasmGlobal::back(&raw mut (*(*this).module_.op_arrow()).globals)
    }

    pub unsafe fn InitInstanceObject(this: *mut Self) -> DirectHandle_WasmInstanceObject {
        // Compute the estimate based on {kMaxFunctions} because we might still add
        // functions later. Assume 1k of code per function.
        let estimated_code_section_length = (kMaxFunctions * 1024) as i32;
        (*(*this).module_.op_arrow()).num_declared_functions = kMaxFunctions;
        let code_size_estimate = WasmCodeManager::EstimateNativeModuleCodeSize_i32(
            kMaxFunctions as i32,
            estimated_code_section_length as usize,
        );
        let mut native_module: shared_ptr_NativeModule = {
            rt::temp!(t_1, CompileTimeImports);
            WasmEngine::NewNativeModule(
                GetWasmEngine(),
                (*this).isolate_,
                (*this).enabled_features_,
                WasmDetectedFeatures::new(),
                {
                    CompileTimeImports::ctor(t_1.p());
                    t_1.live()
                },
                shared_ptr_const_WasmModule::new_WasmModule_0((*this).module_),
                code_size_estimate,
            )
        };
        let _native_module = rt::guard(&raw mut native_module);
        // Reset the declared functions; functions will be added later in the test.
        (*(*this).module_.op_arrow()).num_declared_functions = 0;
        NativeModule::SetWireBytes(native_module.op_arrow(), &mut rt::scoped(UniqueArray_const_u8::new()).0);
        CompilationState::set_compilation_id(NativeModule::compilation_state(native_module.op_arrow()), 0);
        let script = WasmEngine::GetOrCreateScript(
            GetWasmEngine(),
            (*this).isolate_,
            &raw const native_module,
            *TestingModuleBuilder_InitInstanceObject_kNoSourceUrl.p(),
        );
        let globals_buffer = DirectHandle_ByteArray::new_ByteArray(FactoryBase_Factory::NewByteArray(
            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            kMaxGlobalsSize,
            allocation_type::kYoung,
            kTaggedAligned,
        ));
        fill_u8_ptr_i32(
            PrimitiveArrayBase_ByteArray_u8::begin(
                globals_buffer.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8
            ),
            PrimitiveArrayBase_ByteArray_u8::end(
                globals_buffer.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8
            ),
            &0,
        );
        let module_object = WasmModuleObject::New((*this).isolate_, script, MaybeDirectHandle_Map::new());
        (*this).native_module_ = native_module.get();
        let trusted_data = WasmTrustedInstanceData::New(
            (*this).isolate_,
            module_object,
            shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_83802(&raw mut native_module),
            MaybeDirectHandle_Map::new(),
        );
        rt::check!(
            WasmTrustedInstanceData::has_instance_object(trusted_data.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"trusted_data->has_instance_object()"
        );
        let instance_object = DirectHandle_WasmInstanceObject::new_Tagged_WasmInstanceObject(
            WasmTrustedInstanceData::instance_object(trusted_data.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        WasmTrustedInstanceData::set_tags_table(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            Factory::empty_trusted_fixed_array(Isolate::factory((*this).isolate_)).op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        WasmTrustedInstanceData::set_untagged_globals_buffer(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            globals_buffer.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        let feedback_vector = FactoryBase_Factory::NewFixedArrayWithZeroes(
            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            kMaxFunctions,
            allocation_type::kYoung,
        );
        WasmTrustedInstanceData::set_feedback_vectors(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            feedback_vector.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        instance_object
    }
}

pub static TestingModuleBuilder_InitInstanceObject_kNoSourceUrl: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 });

impl WasmFunctionCompiler {
    pub unsafe fn Build(this: *mut Self, mut bytes: Vector_const_u8) {
        let locals_size = LocalDeclEncoder::Size(&raw const (*this).local_decls_);
        let total_size: usize = bytes.size().wrapping_add(locals_size).wrapping_add(1);
        let buffer = Zone::AllocateArray_u8_WasmFunctionCompilerBuffer((*this).zone_, total_size);
        // Prepend the local decls to the code.
        LocalDeclEncoder::Emit(&raw const (*this).local_decls_, buffer);
        // Emit the code.
        rt::memcpy(buffer.add(locals_size) as *mut rt::c_void, bytes.begin() as *const rt::c_void, bytes.size());
        // Append an extra end opcode.
        *buffer.add(total_size.wrapping_sub(1)) = kExprEnd as u8;
        bytes = VectorOf_u8(buffer, total_size).to_Vector_const_u8_u8();
        (*(*this).function_).code =
            WireBytesRef::new_u32(TestingModuleBuilder::AddBytes((*this).builder_, bytes), bytes.size() as u32);
        let native_module = WasmTrustedInstanceData::native_module(
            TestingModuleBuilder::trusted_instance_data((*this).builder_).op_arrow().op_arrow().op_arrow(),
        );
        let wire_bytes = NativeModule::wire_bytes(native_module);
        let mut env = CompilationEnv::ForModule(native_module);
        let _env = rt::guard(&raw mut env);
        let mut func_wire_bytes = rt::room!(UniqueArray_u8);
        UniqueArray_u8::NewForOverwrite(&raw mut func_wire_bytes, (*(*this).function_).code.length() as usize);
        let _func_wire_bytes = rt::guard(&raw mut func_wire_bytes);
        rt::memcpy(
            UniqueArray_u8::begin(&raw const func_wire_bytes) as *mut rt::c_void,
            wire_bytes.begin().offset((*(*this).function_).code.offset() as isize) as *const rt::c_void,
            UniqueArray_u8::size(&raw const func_wire_bytes),
        );
        let func_body = FunctionBody::new(
            (*(*this).function_).sig,
            (*(*this).function_).code.offset(),
            UniqueArray_u8::begin(&raw const func_wire_bytes),
            UniqueArray_u8::end(&raw const func_wire_bytes),
        );
        let for_debugging: ForDebugging =
            if NativeModule::IsInDebugState(native_module) { kForDebugging } else { kNotForDebugging };
        let mut unused_detected_features = WasmDetectedFeatures::new();
        let mut validation_result = rt::room!(VoidResult);
        ValidateFunctionBody(
            &raw mut validation_result,
            (*this).zone_,
            env.enabled_features,
            env.module,
            &raw mut unused_detected_features,
            &raw const func_body,
        );
        let _validation_result = rt::guard(&raw mut validation_result);
        if VoidResult::failed(&raw const validation_result) {
            V8_Fatal(
                c"Validation failed: %s".as_ptr(),
                rt::va!(string::c_str(WasmError::message(VoidResult::error_const(&raw const validation_result)))),
            );
        }
        if FlagValues::wasm_jitless.to_bool() {
            return;
        }
        rt::large!(result, optional_WasmCompilationResult);
        optional_WasmCompilationResult::ctor(result);
        let _result = rt::guard(result);
        if TestingModuleBuilder::test_execution_tier((*this).builder_) == test_execution_tier::kLiftoffForFuzzing {
            {
                let mut t_2 = rt::room!(LiftoffOptions);
                rt::large_temp!(t_1, WasmCompilationResult);
                ExecuteLiftoffCompilation(t_1.p(), &raw mut env, &raw const func_body, {
                    t_2 = LiftoffOptions {
                        func_index: (*(*this).function_).func_index as i32,
                        for_debugging: kForDebugging,
                        counter_updates: NativeModule::counter_updates(native_module),
                        detected_features: std::ptr::null_mut::<WasmDetectedFeatures>(),
                        breakpoints: Vector_const_i32::new(),
                        dead_breakpoints: Vector_const_i32::new(),
                        debug_sidetable: std::ptr::null_mut::<unique_ptr_DebugSideTable>(),
                        max_steps: TestingModuleBuilder::max_steps_ptr((*this).builder_),
                        deopt_info_bytecode_offset: u32::MAX,
                        deopt_location_kind: location_kind_for_deopt::kNone,
                    };
                    &raw const t_2
                });
                optional_WasmCompilationResult::emplace_WasmCompilationResult_0(result, t_1.live())
            };
        } else {
            let mut unit = WasmCompilationUnit::new(
                (*(*this).function_).func_index as i32,
                TestingModuleBuilder::execution_tier((*this).builder_),
                for_debugging,
                kAlreadyValidated,
            );
            {
                rt::temp!(t_4, shared_ptr_WireBytesStorage);
                rt::large_temp!(t_3, WasmCompilationResult);
                WasmCompilationUnit::ExecuteCompilation(
                    t_3.p(),
                    &raw mut unit,
                    &raw mut env,
                    (*{
                        *t_4.p() =
                            CompilationState::GetWireBytesStorage(NativeModule::compilation_state(native_module));
                        t_4.live()
                    })
                    .get(),
                    NativeModule::counter_updates(native_module),
                    &raw mut unused_detected_features,
                );
                optional_WasmCompilationResult::emplace_WasmCompilationResult_0(result, t_3.live())
            };
        }
        rt::check!(
            WasmCompilationResult::succeeded(optional_WasmCompilationResult::op_arrow(result)),
            V8_Fatal,
            c"result->succeeded()"
        );
        let code = NativeModule::PublishCode(
            native_module,
            NativeModule::AddCompiledCode(native_module, optional_WasmCompilationResult::op_deref(result)),
        );
        let script = WasmModuleObject::script(
            WasmInstanceObject::module_object(
                TestingModuleBuilder::instance_object((*this).builder_).op_arrow().op_arrow().op_arrow(),
            )
            .op_arrow(),
        );
        let mut source_url = String_::ToCString(
            Cast_String__Object_Tagged(Script::name(script.op_arrow()), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<usize>(),
        );
        let _source_url = rt::guard(&raw mut source_url);
        if WasmCode::ShouldBeLogged(Self::isolate(this)) {
            WasmCode::LogCode(code, Self::isolate(this), source_url.get(), Script::id(script.op_arrow()));
        }
    }

    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        sig: *const FunctionSig,
        builder: *mut TestingModuleBuilder,
        name: *const i8,
    ) {
        (*this).zone_ = zone;
        (*this).builder_ = builder;
        (*this).local_decls_ = LocalDeclEncoder::new(zone, sig);
        // Get a new function from the testing module.
        let index = TestingModuleBuilder::AddFunction(builder, sig, name, TestingModuleBuilder::kWasm) as i32;
        (*this).function_ = TestingModuleBuilder::GetFunctionAt((*this).builder_, index);
    }

    pub unsafe fn dtor(this: *mut Self) {}
}

impl WasmRunnerBase {
    pub unsafe fn CreateSig(
        this: *mut Self,
        return_type: MachineType,
        param_types: Vector_MachineType,
    ) -> *mut FunctionSig {
        let return_count = if return_type.IsNone() { 0i32 } else { 1i32 } as usize;
        let param_count: usize = param_types.size();
        let mut sig_builder = SignatureBuilder_FunctionSig_ValueType::new_WasmModuleSignatureStorage(
            &raw mut (*TestingModuleBuilder::module(&raw const (*this).builder_)).signature_storage,
            return_count,
            param_count,
        );
        // Convert machine types to local types, and check that there are no
        // MachineType::None()'s in the parameters.
        if return_count != 0 {
            SignatureBuilder_FunctionSig_ValueType::AddReturn(&raw mut sig_builder, ValueType::For(return_type));
        }
        for param in rt::values(param_types.begin(), param_types.end()) {
            let _cmp = CmpNEImpl_MachineType_ref_MachineType_ref(MachineType::None_(), param);
            rt::check!(_cmp, V8_Fatal, c"MachineType::None() != param");
            SignatureBuilder_FunctionSig_ValueType::AddParam(&raw mut sig_builder, ValueType::For(param));
        }
        SignatureBuilder_FunctionSig_ValueType::Get(&raw const sig_builder)
    }
}

pub type TestExecutionTier = i8;
pub mod test_execution_tier {
    pub const kLiftoff: i8 = 1;
    pub const kTurbofan: i8 = 2;
    pub const kLiftoffForFuzzing: i8 = 3;
}

pub const kMaxFunctions: u32 = 10;

pub const kMaxGlobalsSize: u32 = 128;

// Don't execute more than 16k steps.
pub const kMaxNumSteps: i32 = 16 * 1024;

// For tests that must manually import a JSFunction with source code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManuallyImportedJSFunction {
    pub sig: *const FunctionSig,
    pub js_function: DirectHandle_JSFunction,
}

// A Wasm module builder. Globals are pre-set, however, memory and code may be
// progressively added by a test. In turn, we piecemeal update the runtime
// objects, i.e. {WasmInstanceObject} and {WasmModuleObject}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingModuleBuilder {
    pub module_: shared_ptr_WasmModule,
    pub isolate_: *mut Isolate,
    pub enabled_features_: WasmEnabledFeatures,
    pub global_offset_: u32,
    // The TestingModuleBuilder only supports one memory currently.
    pub mem0_start_: *mut u8,
    pub mem0_size_: u32,
    pub execution_tier_: TestExecutionTier,
    pub instance_object_: DirectHandle_WasmInstanceObject,
    pub trusted_instance_data_: DirectHandle_WasmTrustedInstanceData,
    pub native_module_: *mut NativeModule,
    pub max_steps_: i32,
}

impl TestingModuleBuilder {
    #[inline]
    pub unsafe fn module(this: *const Self) -> *mut WasmModule { (*this).module_.get() }

    #[inline]
    pub unsafe fn ReadGlobal(this: *const Self, g: *const WasmGlobal) -> WasmValue {
        WasmTrustedInstanceData::GetGlobalValue(
            (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
            (*this).isolate_,
            g,
        )
    }

    #[inline]
    pub unsafe fn WriteGlobal(this: *const Self, g: *const WasmGlobal, value: WasmValue) {
        let no_gc = DisallowGarbageCollection::new();
        let storage = WasmTrustedInstanceData::GetGlobalStorage(
            (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
            g,
            &raw const no_gc,
        );
        match (*g).type_.base.kind() {
            kI32 => {
                WriteUnalignedValue_i32(storage, WasmValue::to_i32_203(&raw const value));
            }
            kI64 => {
                WriteUnalignedValue_isize(storage, WasmValue::to_isize(&raw const value));
            }
            kF32 => {
                WriteUnalignedValue_f32(storage, WasmValue::to_f32_203(&raw const value));
            }
            kF64 => {
                WriteUnalignedValue_f64(storage, WasmValue::to_f64_203(&raw const value));
            }
            kS128 => {
                WriteUnalignedValue_Simd128(storage, WasmValue::to_Simd128(&raw const value));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    // TODO(14034): Allow selecting type finality.
    #[inline]
    pub unsafe fn AddSignature(this: *mut Self, sig: *const FunctionSig) -> ModuleTypeIndex {
        let is_final: bool = true;
        WasmModule::AddSignatureForTesting(
            (*this).module_.op_arrow(),
            sig,
            kNoSuperType,
            is_final,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        TypeCanonicalizer::AddRecursiveGroup_WasmModule_ptr(GetTypeCanonicalizer(), (*this).module_.get(), 1);
        let size = vector_TypeDefinition::size(&raw const (*(*this).module_.op_arrow()).types);
        let _cmp = CmpGTImpl_i32_usize(127, size);
        rt::check!(_cmp, V8_Fatal, c"127 > size");
        ModuleTypeIndex { base: TypeIndex { index: size.wrapping_sub(1) as u32 } }
    }

    #[inline]
    pub unsafe fn mem_size(this: *const Self) -> u32 {
        let _cmp = CmpEQImpl_i32_usize(1, vector_WasmMemory::size(&raw const (*(*this).module_.op_arrow()).memories));
        rt::check!(_cmp, V8_Fatal, c"1 == module_->memories.size()");
        (*this).mem0_size_
    }

    // Zero-initialize the memory.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn BlankMemory(this: *mut Self) {
        let raw = Self::raw_mem_start_u8(this);
        rt::memset(raw as *mut rt::c_void, 0i32, (*this).mem0_size_ as usize);
    }

    // Pseudo-randomly initialize the memory.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn RandomizeMemory(this: *mut Self, seed: u32) {
        let raw = Self::raw_mem_start_u8(this);
        let end = Self::raw_mem_end_u8(this);
        let mut rng = rt::room!(RandomNumberGenerator);
        RandomNumberGenerator::ctor(&raw mut rng);
        RandomNumberGenerator::SetSeed(&raw mut rng, seed as isize);
        RandomNumberGenerator::NextBytes(&raw mut rng, raw as *mut rt::c_void, rt::ptr_diff(end, raw) as usize);
    }

    #[inline]
    pub unsafe fn SetMemoryShared(this: *mut Self) {
        let _cmp = CmpEQImpl_i32_usize(1, vector_WasmMemory::size(&raw const (*(*this).module_.op_arrow()).memories));
        rt::check!(_cmp, V8_Fatal, c"1 == module_->memories.size()");
        // Populate shared_memory_backing_stores before setting is_shared and
        // calling SetRawMemory, since the memory was initially added as non-shared
        // in AddMemory.
        let mem_obj = DirectHandle_WasmMemoryObject::new_Tagged_WasmMemoryObject(
            WasmTrustedInstanceData::memory_object((*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(), 0),
            (*this).isolate_,
        );
        let shared_backing_stores =
            DirectHandle_ProtectedFixedArray::new_ProtectedFixedArray(FactoryBase_Factory::NewProtectedFixedArray(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                1,
            ));
        let managed_backing_store = TrustedManaged_BackingStore::From(
            (*this).isolate_,
            0,
            CppGCManaged_BackingStore_Ptr::internal_as_shared_ptr_84054(
                &mut rt::scoped(WasmMemoryObject::backing_store(mem_obj.op_arrow().op_arrow().op_arrow())).0,
            ),
        );
        TaggedArrayBase_a8fc::set(
            shared_backing_stores.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_a8fc,
            0,
            Tagged_Union_Smi_TrustedObject::new_TrustedManaged_BackingStore(managed_backing_store.op_deref()),
            TaggedArrayBase_a8fc::kDefaultMode,
        );
        WasmTrustedInstanceData::set_shared_memory_backing_stores(
            (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
            shared_backing_stores.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        (*vector_WasmMemory::op_index(&raw mut (*(*this).module_.op_arrow()).memories, 0)).is_shared =
            SharedFlag::base_new_bool_ref_758fd(true);
        let size_or_address = BackingStore::byte_length_address(CppGCManaged_BackingStore_Ptr::op_arrow(
            &mut rt::scoped(WasmMemoryObject::backing_store(mem_obj.op_arrow().op_arrow().op_arrow())).0,
        )) as usize;
        WasmTrustedInstanceData::SetRawMemory(
            (*this).trusted_instance_data_.op_arrow().op_arrow().op_arrow(),
            0,
            (*this).mem0_start_,
            size_or_address,
        );
    }
}

pub type TestingModuleBuilder_FunctionType = u32;
impl TestingModuleBuilder {
    pub const kImport: TestingModuleBuilder_FunctionType = 0;
    pub const kWasm: TestingModuleBuilder_FunctionType = 1;

    #[inline]
    pub unsafe fn GetFunctionAt(this: *mut Self, index: i32) -> *mut WasmFunction {
        vector_WasmFunction::op_index(&raw mut (*(*this).module_.op_arrow()).functions, index as usize)
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn instance_object(this: *const Self) -> DirectHandle_WasmInstanceObject { (*this).instance_object_ }

    #[inline]
    pub unsafe fn trusted_instance_data(this: *const Self) -> DirectHandle_WasmTrustedInstanceData {
        (*this).trusted_instance_data_
    }

    #[inline]
    pub unsafe fn GetFunctionCode(this: *const Self, index: u32) -> *mut WasmCode {
        NativeModule::GetCode((*this).native_module_, index)
    }

    #[inline]
    pub unsafe fn SetDebugState(this: *mut Self) {
        NativeModule::SetDebugState((*this).native_module_, kDebugging);
        (*this).execution_tier_ = test_execution_tier::kLiftoff;
    }

    #[inline]
    pub unsafe fn SwitchToDebug(this: *mut Self) {
        Self::SetDebugState(this);
        let mut ref_scope = rt::room!(WasmCodeRefScope);
        WasmCodeRefScope::ctor(&raw mut ref_scope);
        let _ref_scope = rt::guard(&raw mut ref_scope);
        NativeModule::RemoveCompiledCode((*this).native_module_, native_module_remove_filter::kRemoveNonDebugCode);
    }

    #[inline]
    pub unsafe fn test_execution_tier(this: *const Self) -> TestExecutionTier { (*this).execution_tier_ }

    #[inline]
    pub unsafe fn execution_tier(this: *const Self) -> ExecutionTier {
        match (*this).execution_tier_ {
            test_execution_tier::kTurbofan => execution_tier::kTurbofan,
            test_execution_tier::kLiftoff => execution_tier::kLiftoff,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn set_max_steps(this: *mut Self, n: i32) { (*this).max_steps_ = n; }

    #[inline]
    pub unsafe fn max_steps_ptr(this: *mut Self) -> *mut i32 { &raw mut (*this).max_steps_ }
}

// A helper for compiling wasm functions for testing.
// It contains the internal state for compilation (i.e. TurboFan graph).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionCompiler {
    pub zone_: *mut Zone,
    pub builder_: *mut TestingModuleBuilder,
    pub function_: *mut WasmFunction,
    pub local_decls_: LocalDeclEncoder,
}

impl WasmFunctionCompiler {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { TestingModuleBuilder::isolate((*this).builder_) }

    #[inline]
    pub unsafe fn function_index(this: *mut Self) -> u32 { (*(*this).function_).func_index }

    #[inline]
    pub unsafe fn sig_index(this: *mut Self) -> ModuleTypeIndex { (*(*this).function_).sig_index }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn Build_initializer_list_const_u8(this: *mut Self, bytes: initializer_list_const_u8) {
        Self::Build(this, VectorOf_const_u8(bytes));
    }

    #[inline]
    pub unsafe fn AllocateLocals(this: *mut Self, count: u32, type_: ValueType) -> u8 {
        let index = LocalDeclEncoder::AddLocals(&raw mut (*this).local_decls_, count, type_);
        let result = index as u8;
        result
    }

    #[inline]
    pub unsafe fn AllocateLocal(this: *mut Self, type_: ValueType) -> u8 { Self::AllocateLocals(this, 1, type_) }

    #[inline]
    pub unsafe fn SetSigIndex(this: *mut Self, sig_index: ModuleTypeIndex) {
        (*(*this).function_).sig_index = sig_index;
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }
}

// A helper class to build a module around Wasm bytecode, generate machine
// code, and run that code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunnerBase {
    pub code_ref_scope_: WasmCodeRefScope,
    pub jsfuncs_: optional_DirectHandleVector_JSFunction,
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
    pub handle_scope_: HandleScope,
    pub builder_: TestingModuleBuilder,
    pub functions_: vector_unique_ptr_WasmFunctionCompiler,
    pub compiled_: bool,
    pub possible_nondeterminism_: bool,
    pub main_fn_index_: i32,
}

impl WasmRunnerBase {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_WasmFunctionCompiler::dtor(&raw mut (*this).functions_);
        TestingModuleBuilder::dtor(&raw mut (*this).builder_);
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        optional_DirectHandleVector_JSFunction::dtor(&raw mut (*this).jsfuncs_);
        WasmCodeRefScope::dtor(&raw mut (*this).code_ref_scope_);
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        maybe_import: *mut ManuallyImportedJSFunction,
        execution_tier: TestExecutionTier,
        num_params: i32,
        isolate: *mut Isolate,
    ) {
        WasmCodeRefScope::ctor(&raw mut (*this).code_ref_scope_);
        (*this).jsfuncs_ = optional_DirectHandleVector_JSFunction::new();
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WasmRunnerBase".as_ptr());
        (*this).handle_scope_ = HandleScope::new(isolate);
        TestingModuleBuilder::ctor(
            &raw mut (*this).builder_,
            &raw mut (*this).zone_,
            maybe_import,
            execution_tier,
            isolate,
        );
        (*this).functions_ = vector_unique_ptr_WasmFunctionCompiler::new();
        (*this).compiled_ = false;
        (*this).possible_nondeterminism_ = false;
        (*this).main_fn_index_ = 0;
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { HandleScope::isolate(&raw const (*this).handle_scope_) }

    // Builds a graph from the given Wasm code and generates the machine
    // code and call wrapper for that graph. This method must not be called
    // more than once.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Build_u8_ptr(this: *mut Self, start: *const u8, end: *const u8) {
        Self::Build(this, crate::src::base::vector::VectorOf_const_u8(start, rt::ptr_diff(end, start) as usize));
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn Build_initializer_list_const_u8(this: *mut Self, bytes: initializer_list_const_u8) {
        Self::Build(this, VectorOf_const_u8(bytes));
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn Build(this: *mut Self, bytes: Vector_const_u8) {
        rt::check!(!(*this).compiled_, V8_Fatal, c"!compiled_");
        (*this).compiled_ = true;
        WasmFunctionCompiler::Build(
            (*vector_unique_ptr_WasmFunctionCompiler::op_index(&raw mut (*this).functions_, 0)).op_arrow(),
            bytes,
        );
    }

    // Resets the state for building the next function.
    // The main function called will be the last generated function.
    // Returns the index of the previously built function.
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn NewFunction(this: *mut Self, sig: *const FunctionSig, name: *const i8) -> *mut WasmFunctionCompiler {
        let p_1 = rt::operator_new(size_of::<WasmFunctionCompiler>()) as *mut WasmFunctionCompiler;
        WasmFunctionCompiler::ctor(p_1, &raw mut (*this).zone_, sig, &raw mut (*this).builder_, name);
        vector_unique_ptr_WasmFunctionCompiler::emplace_back_WasmFunctionCompiler_ptr(
            &raw mut (*this).functions_,
            &mut { p_1 },
        );
        let sig_index = TestingModuleBuilder::AddSignature(Self::builder(this), sig);
        WasmFunctionCompiler::SetSigIndex(
            (*vector_unique_ptr_WasmFunctionCompiler::back(&raw mut (*this).functions_)).op_arrow(),
            sig_index,
        );
        (*vector_unique_ptr_WasmFunctionCompiler::back(&raw mut (*this).functions_))
            .op_deref_WasmFunctionCompiler_ptr_0()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn AllocateLocal(this: *mut Self, type_: ValueType) -> u8 {
        WasmFunctionCompiler::AllocateLocal(
            (*vector_unique_ptr_WasmFunctionCompiler::op_index(&raw mut (*this).functions_, 0)).op_arrow(),
            type_,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn AllocateLocals(this: *mut Self, count: u32, type_: ValueType) -> u8 {
        WasmFunctionCompiler::AllocateLocals(
            (*vector_unique_ptr_WasmFunctionCompiler::op_index(&raw mut (*this).functions_, 0)).op_arrow(),
            count,
            type_,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn function_index(this: *mut Self) -> u32 {
        WasmFunctionCompiler::function_index(
            (*vector_unique_ptr_WasmFunctionCompiler::op_index(&raw mut (*this).functions_, 0)).op_arrow(),
        )
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn function(this: *mut Self) -> *mut WasmFunction {
        (*(*vector_unique_ptr_WasmFunctionCompiler::op_index(&raw mut (*this).functions_, 0)).op_arrow()).function_
    }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut TestingModuleBuilder { &raw mut (*this).builder_ }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone_ }

    #[inline]
    pub unsafe fn SwitchToDebug(this: *mut Self) { TestingModuleBuilder::SwitchToDebug(&raw mut (*this).builder_); }

    #[inline]
    pub unsafe fn CanonicalizeSig(sig: *const FunctionSig) -> *const CanonicalSig {
        // TODO(clemensb): Make this a single function call.
        let sig_id = TypeCanonicalizer::AddRecursiveGroup(GetTypeCanonicalizer(), sig);
        TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), sig_id)
    }

    // TODO(clemensb): Remove, use {CallViaJS} directly.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn CheckCallApplyViaJS(
        this: *mut Self,
        expected: f64,
        function_index: u32,
        args: Vector_const_DirectHandle_Object,
    ) {
        let retval = Self::CallViaJS(this, function_index, args);
        if retval.is_null() {
            let _cmp = CmpEQImpl_f64_f64(expected, 3735928559.0);
            rt::check!(_cmp, V8_Fatal, c"expected == static_cast<double>(0xDEADBEEF)");
        } else {
            let result: DirectHandle_Object = retval.ToHandleChecked();
            if IsSmi_Tagged_Object(result.op_deref()) {
                let _cmp = CmpEQImpl_f64_i32(expected, Smi::ToInt(result.op_deref()));
                rt::check!(_cmp, V8_Fatal, c"expected == Smi::ToInt(*result)");
            } else {
                rt::check!(IsHeapNumber(result.op_deref()), V8_Fatal, c"IsHeapNumber(*result)");
                let _cmp = CmpEQImpl_e87b(
                    FloatCompareWrapper_f64::new(expected),
                    FloatCompareWrapper_f64::new(HeapNumber::value(
                        Cast_HeapNumber_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                    )),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"DoubleWrapper(expected) == DoubleWrapper(Cast<HeapNumber>(*result)->value())"
                );
            }
        }
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn CallViaJS(
        this: *mut Self,
        function_index: u32,
        parameters: Vector_const_DirectHandle_Object,
    ) -> MaybeDirectHandle_Object {
        // Save the original context, because CEntry (for runtime calls) will
        // reset / invalidate it when returning.
        let mut save_context = rt::room!(SaveContext);
        SaveContext::ctor(&raw mut save_context, Self::isolate(this));
        let _save_context = rt::guard(&raw mut save_context);
        if !__optional_storage_base_DirectHandleVector_JSFunction::has_value(
            &raw const (*this).jsfuncs_.base.base.base.base.base,
        ) {
            optional_DirectHandleVector_JSFunction::emplace_Isolate_ptr_0(
                &raw mut (*this).jsfuncs_,
                &mut Self::isolate(this),
            );
        }
        if DirectHandleVector_JSFunction::size(optional_DirectHandleVector_JSFunction::op_arrow(
            &raw mut (*this).jsfuncs_,
        )) <= function_index as usize
        {
            DirectHandleVector_JSFunction::resize(
                optional_DirectHandleVector_JSFunction::op_arrow(&raw mut (*this).jsfuncs_),
                function_index.wrapping_add(1) as usize,
            );
        }
        if (*DirectHandleVector_JSFunction::op_index(
            optional_DirectHandleVector_JSFunction::op_deref(&raw mut (*this).jsfuncs_),
            function_index as usize,
        ))
        .is_null()
        {
            *DirectHandleVector_JSFunction::op_index(
                optional_DirectHandleVector_JSFunction::op_deref(&raw mut (*this).jsfuncs_),
                function_index as usize,
            ) = TestingModuleBuilder::WrapCode(&raw mut (*this).builder_, function_index);
        }
        let jsfunc = *DirectHandleVector_JSFunction::op_index(
            optional_DirectHandleVector_JSFunction::op_deref(&raw mut (*this).jsfuncs_),
            function_index as usize,
        );
        let global = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::global_object(Isolate::context(Self::isolate(this)).op_arrow()).base.base,
            ),
            Self::isolate(this),
        );
        Execution::TryCall(
            Self::isolate(this),
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(jsfunc),
            global,
            parameters,
            execution_message_handling::kReport,
            std::ptr::null_mut::<MaybeDirectHandle_Object>(),
        )
    }
}
