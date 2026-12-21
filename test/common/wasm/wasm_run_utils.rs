// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-run-utils.cc, test/common/wasm/wasm-run-utils.h

use std::marker::PhantomData;
use crate::lib::array::{array_1, array_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, make_shared, shared_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseJSFunctionDirectHandleVector, OptionalMoveBaseWasmWrapperHandle,
    OptionalStorageBaseJSFunctionDirectHandleVector, OptionalWasmCompilationResult, optional, optional_2,
};
use crate::lib::string_view::string_view;
use crate::lib::vector::VectorWasmFunctionCompiler;
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_4, check_ne_3, check_null, cmp_gt_impl, fatal, unreachable, v8_fatal,
};
use crate::src::base::macros::{bit_cast, round_up_usize};
use crate::src::base::memory::{
    read_little_endian_value, write_little_endian_value, write_unaligned_value, write_unaligned_value_2,
};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{
    Vector, one_byte_vector, vector_of_array, vector_of_initializer_list, vector_of_object, vector_of_with_size,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::{FunctionSig, SignatureBuilder};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationAlignment, AllocationHint, AllocationType, WasmCodePointer};
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::macros::round_up_value_u32;
use crate::src::copies::lib::algorithm::fill_u8;
use crate::src::execution::execution::{Execution, MessageHandling};
use crate::src::execution::isolate::{Isolate, SaveContext};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, ProtectedFixedArray, TrustedFixedArray};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedFixedAddressArray};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_bigint, is_heap_number};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::managed::TrustedManaged;
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Null;
use crate::src::objects::pod_array::TrustedPodArray;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::Number;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::baseline::liftoff_compiler::{LiftoffOptions, LocationKindForDeopt, execute_liftoff_compilation};
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::compilation_environment::{CompilationEnv, WireBytesStorage};
use crate::src::wasm::constant_expression::ConstantExpression;
use crate::src::wasm::function_body_decoder::{FunctionBody, validate_function_body};
use crate::src::wasm::function_compiler::{ALREADY_VALIDATED, WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::local_decl_encoder::LocalDeclEncoder;
use crate::src::wasm::module_instantiate::{
    ImportCallKind, PrecreateExternal, ResolvedWasmImport, Suspend, create_map_for_type,
};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalValueType, ModuleTypeIndex, NO_SUPER_TYPE, RefTypeKind, TypeIndex, ValueKind, ValueType,
};
use crate::src::wasm::wasm_code_manager::{NativeModule, RemoveFilter, WasmCode, WasmCodeManager, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::WASM_PAGE_SIZE;
use crate::src::wasm::wasm_engine::{get_wasm_engine, get_wasm_import_wrapper_cache};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_js::WasmJs;
use crate::src::wasm::wasm_module::{
    AddressType, WasmDataSegment, WasmFunction, WasmGlobal, WasmModule, WireBytesRef, update_computed_information,
};
use crate::src::wasm::wasm_objects::{
    ImportedFunctionEntry, NewOrExistingEntry, WasmDispatchTable, WasmExceptionTag, WasmImportData, WasmInstanceObject,
    WasmInternalFunction, WasmMemoryObject, WasmModuleObject, WasmNull, WasmTableObject, WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_opcodes::EXPR_END;
use crate::src::wasm::wasm_result::VoidResult;
use crate::src::wasm::wasm_tier::{DebugState, ExecutionTier, ForDebugging};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
#[cfg(feature = "tests")]
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::{
    Call, CallWith2Values, CallWithF64, Construct,
};
#[cfg(feature = "unittests")]
use crate::lib::array::array_3;
#[cfg(feature = "unittests")]
use crate::test_::common::value_helper::check_double_eq;
use rt::{Place as _, Ptr, Text as _};

pub type TestExecutionTier = i8;
pub mod test_execution_tier {
    pub const LIFTOFF: i8 = super::ExecutionTier::Liftoff as i8;
    pub const TURBOFAN: i8 = super::ExecutionTier::Turbofan as i8;
    pub const LIFTOFF_FOR_FUZZING: i8 = TURBOFAN + 1;
}

pub const MAX_FUNCTIONS: u32 = 10;

pub const MAX_GLOBALS_SIZE: u32 = 128;

/// Don't execute more than 16k steps.
pub const MAX_NUM_STEPS: i32 = 16 * 1024;

// TODO(titzer): check traps more robustly in tests.
// Currently, in tests, we just return 0xDEADBEEF from the function in which
// the trap occurs if the runtime context is not available to throw a JavaScript
// exception.
macro_rules! check_trap32 {
    ($x:expr, $text:literal) => {
        let _cmp = 0xDEADBEEF == (crate::src::base::macros::bit_cast::<u32, _>($x) & 0xFFFFFFFF);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_trap32;

macro_rules! check_trap64 {
    ($x:expr, $text:literal) => {
        let _cmp = 0xDEADBEEFDEADBEEF == (crate::src::base::macros::bit_cast::<usize, _>($x) & 0xFFFFFFFFFFFFFFFF);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_trap64;

macro_rules! check_trap64_2 {
    ($x:expr, $text:literal) => {
        let _cmp = 0xDEADBEEFDEADBEEF == (crate::src::base::macros::bit_cast_2($x) & 0xFFFFFFFFFFFFFFFF);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_trap64_2;

macro_rules! check_trap {
    ($x:expr, $text:literal) => {
        let _cmp = 0xDEADBEEF == (crate::src::base::macros::bit_cast::<u32, _>($x) & 0xFFFFFFFF);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_trap;

macro_rules! check_trap_2 {
    ($x:expr, $text:literal) => {
        let _cmp = 0xDEADBEEF == (crate::src::base::macros::bit_cast_2($x) & 0xFFFFFFFF);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_trap_2;

macro_rules! add_code {
    ($vec:expr, $a:expr, $a_2:expr) => {{
        let mut buf: [u8; 2] = [$a, $a_2];
        for __i in 0..rt::len(buf.p()) {
            $vec.push_back_copy(*buf.p().cast::<u8>().add(__i));
        }
    }};
    ($vec:expr, $a:expr, $a_2:expr, $a_3:expr) => {{
        let mut buf: [u8; 3] = [$a, $a_2, $a_3];
        for __i in 0..rt::len(buf.p()) {
            $vec.push_back_copy(*buf.p().cast::<u8>().add(__i));
        }
    }};
}
pub(crate) use add_code;

/// For tests that must manually import a JSFunction with source code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManuallyImportedJSFunction {
    pub sig: Ptr<FunctionSig>,
    pub js_function: DirectHandle<JSFunction>,
}

/// A Wasm module builder. Globals are pre-set, however, memory and code may be
/// progressively added by a test. In turn, we piecemeal update the runtime
/// objects, i.e. {WasmInstanceObject} and {WasmModuleObject}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingModuleBuilder {
    pub module: shared_ptr<WasmModule>,
    pub isolate: Ptr<Isolate>,
    pub enabled_features: WasmEnabledFeatures,
    pub global_offset: u32,
    /// The TestingModuleBuilder only supports one memory currently.
    pub mem0_start: Ptr<u8>,
    pub mem0_size: u32,
    pub execution_tier: TestExecutionTier,
    pub instance_object: DirectHandle<WasmInstanceObject>,
    pub trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    pub native_module: Ptr<NativeModule>,
    pub max_steps: i32,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestingModuleBuilderFunctionType {
    Import,
    Wasm,
}

impl TestingModuleBuilder {
    #[inline]
    pub unsafe fn module(&self) -> Ptr<WasmModule> { self.module.get() }

    #[inline]
    pub unsafe fn add_memory_elems<T: Copy>(&self, count: u32, address_type: AddressType) -> Ptr<T>
    where
        Self: RawMemStart<T>,
    {
        self.add_memory(
            count.wrapping_mul(size_of::<T>() as u32),
            SharedFlag::new(false),
            address_type,
            optional_2::new(),
        );
        <Self as RawMemStart<T>>::raw_mem_start(self)
    }

    #[inline]
    // DCHECK_NOT_NULL(mem0_start);
    pub unsafe fn raw_mem_start<T: Copy>(&self) -> Ptr<T> { self.mem0_start.cast() }

    #[inline]
    pub unsafe fn write_memory<T: Copy>(&self, p: Ptr<T>, val: T) {
        // DCHECK_LE(mem0_start, reinterpret_cast<uint8_t*>(p));
        // DCHECK_LT(reinterpret_cast<uint8_t*>(p), mem0_start + mem0_size);
        write_little_endian_value(p.raw() as usize, val);
    }

    #[inline]
    pub unsafe fn read_memory<T: Copy>(&self, p: Ptr<T>) -> T { read_little_endian_value(p.raw() as usize) }

    #[inline]
    pub unsafe fn read_global(&self, g: Ptr<WasmGlobal>) -> WasmValue {
        self.trusted_instance_data.get_global_value(self.isolate, g)
    }

    #[inline]
    pub unsafe fn write_global(&self, g: Ptr<WasmGlobal>, value: WasmValue) {
        rt::dcheck!(!g.type_.base.is_ref());
        let no_gc = DisallowGarbageCollection::new();
        let storage = self.trusted_instance_data.get_global_storage(g, no_gc.p());
        match g.type_.kind() {
            ValueKind::I32 => {
                write_unaligned_value(storage, value.to_i32_());
            }
            ValueKind::I64 => {
                write_unaligned_value(storage, value.to_isize());
            }
            ValueKind::F32 => {
                write_unaligned_value(storage, value.to_f32_());
            }
            ValueKind::F64 => {
                write_unaligned_value(storage, value.to());
            }
            ValueKind::S128 => {
                write_unaligned_value_2(storage, value.to_simd128());
            }
            _ => {
                unreachable!();
            }
        }
    }

    /// TODO(14034): Allow selecting type finality.
    #[inline]
    pub unsafe fn add_signature(&self, sig: Ptr<FunctionSig>) -> ModuleTypeIndex {
        let is_final = true;
        self.module.add_signature_for_testing(sig, NO_SUPER_TYPE, is_final, SharedFlag::new(false));
        get_type_canonicalizer().add_recursive_group_wasm_module(self.module.get(), 1);
        let size = self.module.types.size();
        // The {ModuleTypeIndex} can handle more, but users of this class
        // often assume that each generated index fits into a byte, so
        // ensure that here.
        let _cmp = cmp_gt_impl(127, size);
        rt::check!(_cmp, v8_fatal, c"127 > size");
        ModuleTypeIndex { base: TypeIndex { index: size.wrapping_sub(1) as u32 } }
    }

    #[inline]
    pub unsafe fn mem_size(&self) -> u32 {
        check_eq_2!(1, self.module.memories.size(), c"1 == module_->memories.size()");
        self.mem0_size
    }

    /// Zero-initialize the memory.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn blank_memory(&self) {
        let raw = self.raw_mem_start_u8();
        rt::memset(raw.cast::<rt::c_void>(), 0i32, self.mem0_size as usize);
    }

    /// Pseudo-randomly initialize the memory.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn randomize_memory(&self, seed: u32) {
        let raw = self.raw_mem_start_u8();
        let end = self.raw_mem_end();
        rt::local!(rng = RandomNumberGenerator::construct());
        rng.set_seed(seed as isize);
        rng.next_bytes(raw.cast(), rt::ptr_diff(end, raw) as usize);
    }

    #[inline]
    pub unsafe fn set_memory_shared(&self) {
        check_eq_2!(1, self.module.memories.size(), c"1 == module_->memories.size()");
        // Populate shared_memory_backing_stores before setting is_shared and
        // calling set_raw_memory, since the memory was initially added as non-shared
        // in add_memory.
        let mem_obj =
            <DirectHandle<WasmMemoryObject>>::with_object(self.trusted_instance_data.memory_object(0), self.isolate);
        let shared_backing_stores =
            <DirectHandle<ProtectedFixedArray>>::from_handle(self.isolate.factory().new_protected_fixed_array(1));
        let managed_backing_store = TrustedManaged::<BackingStore>::from(
            self.isolate,
            0,
            Ptr::to(&mut rt::scoped(mem_obj.backing_store()).0).as_shared_ptr_move(),
        );
        shared_backing_stores.set_value(0, TaggedUnion::from_tagged(managed_backing_store.deref()), DEFAULT_MODE);
        self.trusted_instance_data
            .set_shared_memory_backing_stores(shared_backing_stores.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.module.memories.index_mut(0).m().is_shared = SharedFlag::new(true);
        let size_or_address =
            Ptr::to(&mut rt::scoped(mem_obj.backing_store()).0).arrow_mut().byte_length_address().raw() as usize;
        self.trusted_instance_data.set_raw_memory(0, self.mem0_start, size_or_address);
    }

    #[inline]
    pub unsafe fn get_function_at(&self, index: i32) -> Ptr<WasmFunction> {
        self.module.functions.index_mut(index as usize)
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn instance_object(&self) -> DirectHandle<WasmInstanceObject> { self.instance_object }

    #[inline]
    pub unsafe fn trusted_instance_data(&self) -> DirectHandle<WasmTrustedInstanceData> { self.trusted_instance_data }

    #[inline]
    pub unsafe fn get_function_code(&self, index: u32) -> Ptr<WasmCode> { self.native_module.get_code(index) }

    #[inline]
    pub unsafe fn set_debug_state(&self) {
        self.native_module.set_debug_state(DebugState::Debugging);
        self.m().execution_tier = test_execution_tier::LIFTOFF;
    }

    #[inline]
    pub unsafe fn switch_to_debug(&self) {
        self.set_debug_state();
        rt::object!(ref_scope = WasmCodeRefScope::construct());
        self.native_module.remove_compiled_code(RemoveFilter::RemoveNonDebugCode);
    }

    #[inline]
    pub unsafe fn test_execution_tier(&self) -> TestExecutionTier { self.execution_tier }

    #[inline]
    pub unsafe fn execution_tier(&self) -> ExecutionTier {
        match self.execution_tier {
            test_execution_tier::TURBOFAN => ExecutionTier::Turbofan,
            test_execution_tier::LIFTOFF => ExecutionTier::Liftoff,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn set_max_steps(&self, n: i32) { self.m().max_steps = n; }

    #[inline]
    pub unsafe fn max_steps_ptr(&self) -> Ptr<i32> { self.max_steps.p() }
}

pub trait RawMemStart<T>: Sized {
    unsafe fn raw_mem_start(&self) -> Ptr<T>;
}

rt::forward!(TestingModuleBuilder as RawMemStart<f64>: raw_mem_start(&self) -> Ptr<f64> = Self::raw_mem_start::<f64>);
rt::forward!(TestingModuleBuilder as RawMemStart<f32>: raw_mem_start(&self) -> Ptr<f32> = Self::raw_mem_start::<f32>);
rt::forward!(TestingModuleBuilder as RawMemStart<i32>: raw_mem_start(&self) -> Ptr<i32> = Self::raw_mem_start::<i32>);
rt::forward!(TestingModuleBuilder as RawMemStart<isize>: raw_mem_start(&self) -> Ptr<isize> = Self::raw_mem_start::<isize>);
rt::forward!(TestingModuleBuilder as RawMemStart<i16>: raw_mem_start(&self) -> Ptr<i16> = Self::raw_mem_start::<i16>);
rt::forward!(TestingModuleBuilder as RawMemStart<i8>: raw_mem_start(&self) -> Ptr<i8> = Self::raw_mem_start::<i8>);
rt::forward!(TestingModuleBuilder as RawMemStart<u32>: raw_mem_start(&self) -> Ptr<u32> = Self::raw_mem_start::<u32>);
rt::forward!(TestingModuleBuilder as RawMemStart<usize>: raw_mem_start(&self) -> Ptr<usize> = Self::raw_mem_start::<usize>);
rt::forward!(TestingModuleBuilder as RawMemStart<u16>: raw_mem_start(&self) -> Ptr<u16> = Self::raw_mem_start::<u16>);
rt::forward!(TestingModuleBuilder as RawMemStart<Simd128>: raw_mem_start(&self) -> Ptr<Simd128> = Self::raw_mem_start::<Simd128>);
#[cfg(feature = "unittests")]
rt::forward!(TestingModuleBuilder as RawMemStart<u8>: raw_mem_start(&self) -> Ptr<u8> = Self::raw_mem_start_u8);

/// A helper for compiling wasm functions for testing.
/// It contains the internal state for compilation (i.e. TurboFan graph).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionCompiler {
    pub zone: Ptr<Zone>,
    pub builder: Ptr<TestingModuleBuilder>,
    pub function: Ptr<WasmFunction>,
    pub local_decls: LocalDeclEncoder,
}

impl WasmFunctionCompiler {
    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.builder.isolate() }

    #[inline]
    pub unsafe fn function_index(&self) -> u32 { self.function.func_index }

    #[inline]
    pub unsafe fn sig_index(&self) -> ModuleTypeIndex { self.function.sig_index }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn build(&self, bytes: initializer_list<u8>) { self.build_vector(vector_of_initializer_list(bytes)); }

    #[inline]
    pub unsafe fn allocate_locals(&self, count: u32, type_: ValueType) -> u8 {
        let index = self.local_decls.add_locals(count, type_);
        let result = index as u8;
        rt::dcheck!(index == result as u32);
        result
    }

    #[inline]
    pub unsafe fn allocate_local(&self, type_: ValueType) -> u8 { self.allocate_locals(1, type_) }

    #[inline]
    pub unsafe fn set_sig_index(&self, sig_index: ModuleTypeIndex) { self.function.m().sig_index = sig_index; }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
}

/// A helper class to build a module around Wasm bytecode, generate machine
/// code, and run that code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunnerBase {
    pub code_ref_scope: WasmCodeRefScope,
    pub jsfuncs: optional<DirectHandleVector<JSFunction>, OptionalMoveBaseJSFunctionDirectHandleVector>,
    pub allocator: AccountingAllocator,
    pub zone: Zone,
    pub handle_scope: HandleScope,
    pub builder: TestingModuleBuilder,
    pub functions: VectorWasmFunctionCompiler,
    pub compiled: bool,
    pub possible_nondeterminism: bool,
    pub main_fn_index: i32,
}

impl WasmRunnerBase {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn destroy(&self) {
        self.functions.destroy_2();
        self.builder.destroy();
        self.handle_scope.destroy();
        self.zone.destroy();
        self.allocator.destroy();
        self.jsfuncs.destroy();
        self.code_ref_scope.destroy();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        maybe_import: Ptr<ManuallyImportedJSFunction>,
        execution_tier: TestExecutionTier,
        num_params: i32,
        isolate: Ptr<Isolate>,
    ) {
        self.code_ref_scope.construct();
        self.m().jsfuncs =
            optional::<DirectHandleVector<JSFunction>, OptionalMoveBaseJSFunctionDirectHandleVector>::new();
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"WasmRunnerBase".p());
        self.m().handle_scope = HandleScope::new(isolate);
        self.builder.construct(self.zone.p(), maybe_import, execution_tier, isolate);
        self.m().functions = VectorWasmFunctionCompiler::new();
        self.m().compiled = false;
        self.m().possible_nondeterminism = false;
        self.m().main_fn_index = 0;
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.handle_scope.isolate() }

    /// Builds a graph from the given Wasm code and generates the machine
    /// code and call wrapper for that graph. This method must not be called
    /// more than once.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn build_str(&self, start: Ptr<u8>, end: Ptr<u8>) {
        self.build_vector(vector_of_with_size(start, rt::ptr_diff(end, start) as usize));
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn build(&self, bytes: initializer_list<u8>) { self.build_vector(vector_of_initializer_list(bytes)); }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn build_vector(&self, bytes: Vector<u8>) {
        check!(!self.compiled, c"!compiled_");
        self.m().compiled = true;
        self.functions.index_mut(0).build_vector(bytes);
    }

    /// Resets the state for building the next function.
    /// The main function called will always be the first function.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_function_3<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy, ParamTypes2: Copy>(
        &self,
        name: Ptr<i8>,
    ) -> Ptr<WasmFunctionCompiler>
    where
        Self: CreateSig_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
    {
        self.new_function_function_sig(
            <Self as CreateSig_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>>::create_sig(self),
            name,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_function_str<ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy>(
        &self,
        name: Ptr<i8>,
    ) -> Ptr<WasmFunctionCompiler>
    where
        Self: CreateSig_3<ReturnType, ParamTypes0, ParamTypes2>,
    {
        self.new_function_function_sig(
            <Self as CreateSig_3<ReturnType, ParamTypes0, ParamTypes2>>::create_sig(self),
            name,
        )
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn new_function_2<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy>(
        &self,
        name: Ptr<i8>,
    ) -> Ptr<WasmFunctionCompiler>
    where
        Self: CreateSig_2<ReturnType, ParamTypes0, ParamTypes1>,
    {
        self.new_function_function_sig(
            <Self as CreateSig_2<ReturnType, ParamTypes0, ParamTypes1>>::create_sig(self),
            name,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_function_str_2<ReturnType: Copy, ParamTypes0: Copy>(
        &self,
        name: Ptr<i8>,
    ) -> Ptr<WasmFunctionCompiler>
    where
        Self: CreateSig<ReturnType, ParamTypes0>,
    {
        self.new_function_function_sig(<Self as CreateSig<ReturnType, ParamTypes0>>::create_sig(self), name)
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn new_function<ReturnType: Copy>(&self, name: Ptr<i8>) -> Ptr<WasmFunctionCompiler>
    where
        Self: CreateSig_4<ReturnType>,
    {
        self.new_function_function_sig(<Self as CreateSig_4<ReturnType>>::create_sig(self), name)
    }

    /// Resets the state for building the next function.
    /// The main function called will be the last generated function.
    /// Returns the index of the previously built function.
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn new_function_function_sig(&self, sig: Ptr<FunctionSig>, name: Ptr<i8>) -> Ptr<WasmFunctionCompiler> {
        self.functions.emplace_back_with_arg_3::<Ptr<WasmFunctionCompiler>, Ptr<WasmFunctionCompiler>>(Ptr::to(&mut {
            let p = rt::operator_new(size_of::<WasmFunctionCompiler>()).cast::<WasmFunctionCompiler>();
            p.construct(self.zone.p(), sig, self.builder.p(), name);
            p
        }));
        let sig_index = self.builder().add_signature(sig);
        self.functions.back_mut().set_sig_index(sig_index);
        (*self.functions.back_mut()).deref()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allocate_local(&self, type_: ValueType) -> u8 { self.functions.index_mut(0).allocate_local(type_) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allocate_locals(&self, count: u32, type_: ValueType) -> u8 {
        self.functions.index_mut(0).allocate_locals(count, type_)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn function_index(&self) -> u32 { self.functions.index_mut(0).function_index() }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn function(&self) -> Ptr<WasmFunction> { self.functions.index_mut(0).function }

    #[inline]
    pub unsafe fn builder(&self) -> Ptr<TestingModuleBuilder> { self.builder.p() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone.p() }

    #[inline]
    pub unsafe fn switch_to_debug(&self) { self.builder.switch_to_debug(); }

    #[inline]
    pub unsafe fn canonicalize_sig(sig: Ptr<FunctionSig>) -> Ptr<CanonicalSig> {
        // TODO(clemensb): Make this a single function call.
        let sig_id = get_type_canonicalizer().add_recursive_group(sig);
        get_type_canonicalizer().lookup_function_signature(sig_id)
    }

    /// TODO(clemensb): Remove, use {call_via_js} directly.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn check_call_apply_via_js(
        &self,
        expected: f64,
        function_index: u32,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) {
        let retval = self.call_via_js(function_index, args);
        if retval.is_null() {
            check_eq!(expected, 3735928559.0, c"expected == static_cast<double>(0xDEADBEEF)");
        } else {
            let result = retval.to_handle_checked_2();
            if is_smi_object(result.deref_object()) {
                let _cmp = expected == Smi::to_int(result.deref_object()) as f64;
                rt::check!(_cmp, v8_fatal, c"expected == Smi::ToInt(*result)");
            } else {
                check!(is_heap_number(result.deref_object()), c"IsHeapNumber(*result)");
                check_double_eq!(
                    expected,
                    cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(result.deref_object()).value(),
                    c"DoubleWrapper(expected) == DoubleWrapper(Cast<HeapNumber>(*result)->value())"
                );
            }
        }
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn call_via_js(
        &self,
        function_index: u32,
        parameters: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> MaybeDirectHandle<Object> {
        // Save the original context, because c_entry (for runtime calls) will
        // reset / invalidate it when returning.
        rt::object!(save_context = SaveContext::construct(self.isolate()));
        if !OptionalStorageBaseJSFunctionDirectHandleVector::has_value(&self.jsfuncs.base) {
            self.jsfuncs.emplace_with_arg_2::<Ptr<Isolate>, Ptr<Isolate>>(Ptr::to(&mut self.isolate()));
        }
        if self.jsfuncs.arrow_mut_2().size() <= function_index as usize {
            self.jsfuncs.arrow_mut_2().resize(function_index.wrapping_add(1) as usize);
        }
        if (*self.jsfuncs.deref_mut().index_mut(function_index as usize)).is_null() {
            *self.jsfuncs.deref_mut().index_mut(function_index as usize).m() = self.builder.wrap_code(function_index);
        }
        let jsfunc = *self.jsfuncs.deref_mut().index_mut(function_index as usize);
        let global = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(self.isolate().context().global_object().base.base),
            self.isolate(),
        );
        Execution::try_call(
            self.isolate(),
            DirectHandle::from_direct_handle_js_function(jsfunc),
            global,
            parameters,
            MessageHandling::Report,
            Ptr::null(),
        )
    }
}

pub trait CreateSig_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>: Sized {
    unsafe fn create_sig(&self) -> Ptr<FunctionSig>;
}

pub trait CreateSig_3<ReturnType, ParamTypes0, ParamTypes2>: Sized {
    unsafe fn create_sig(&self) -> Ptr<FunctionSig>;
}

pub trait CreateSig_2<ReturnType, ParamTypes0, ParamTypes1>: Sized {
    unsafe fn create_sig(&self) -> Ptr<FunctionSig>;
}

pub trait CreateSig<ReturnType, ParamTypes0>: Sized {
    unsafe fn create_sig(&self) -> Ptr<FunctionSig>;
}

pub trait CreateSig_4<ReturnType>: Sized {
    unsafe fn create_sig(&self) -> Ptr<FunctionSig>;
}

#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_5<f64, f64, f64, f64>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f64_f64_f64);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_3<f64, f64, i32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f64_f64_i32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<f64, f64, f64>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f64_f64);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<f64, f64>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f64_f64_2);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<f64, f32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f32_f64);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_5<f64, i32, isize, f32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i32_f64);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<f64, isize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_isize_f64);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<f64, usize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_usize_f64);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_4<f64>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f64);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_5<f32, f32, f32, f32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f32_f32_f32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_3<f32, f32, i32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f32_f32_i32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<f32, f32, f32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f32_f32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<f32, f32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f32_f32_2);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<f32, i32, i32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i32_f32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<f32, isize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_isize_f32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<f32, usize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_usize_f32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_4<f32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_3<i32, f64, f64>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f64_i32_f64);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<i32, f64, f64>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f64_i32_f64_2);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<i32, f64>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f64_i32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_3<i32, f32, f32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f32_i32_f32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<i32, f32, f32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f32_i32_f32_2);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<i32, f32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f32_i32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_5<i32, i32, i32, i32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i32_i32_i32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_3<i32, i32, i32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i32_i32_i32_2);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_3<i32, i32, isize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i32_i32_i32_3);
#[cfg(feature = "tests")]
rt::forward!(WasmRunnerBase as CreateSig_2<i32, i32, i32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i32_i32_i32_4);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<i32, i32, isize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i32_i32_isize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<i32, i32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i32_i32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<i32, isize, isize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_isize_i32_isize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<i32, isize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_isize_i32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<i32, i16, i32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i16_i32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<i32, i16, i16>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i16_i16);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<i32, i16>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i16);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<i32, i8, i16>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i8_i16);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_3<i32, i8, i32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i8_i8_i32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<i32, i8, i8>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i8_i8);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<i32, i8>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i8_2);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<i32, u8, u8>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_u8_u8);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<i32, u8, u16>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_u8_u16);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<i32, u32, u32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_u32_i32_u32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<i32, u32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_u32_i32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<i32, u16, u32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_u16_u32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<i32, u16, u16>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_u16_u16);
#[cfg(feature = "tests")]
rt::forward!(WasmRunnerBase as CreateSig_4<i32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<isize, f64>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f64_isize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<isize, f32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f32_isize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_3<isize, i32, i32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i32_isize_i32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<isize, i32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i32_isize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_5<isize, isize, isize, isize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_isize_isize_isize_2);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_3<isize, isize, isize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_isize_isize_isize_3);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<isize, isize, isize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_isize_isize_isize_4);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<isize, isize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_isize_isize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<isize, u32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_u32_isize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<isize, usize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_usize_isize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_4<isize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_isize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_4<i8>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i8);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<u32, f64>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f64_u32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<u32, f32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f32_u32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<u32, i32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i32_u32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_3<u32, u32, u32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_u32_u32_u32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<u32, u32, u32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_u32_u32_u32_2);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<u32, u32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_u32_u32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<u32, usize, usize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_usize_u32_usize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<u32, usize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_usize_u32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_4<u32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_u32);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<usize, f64>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f64_usize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<usize, f32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_f32_usize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<usize, i32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i32_usize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<usize, isize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_isize_usize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_2<usize, usize, usize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_usize_usize_usize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<usize, usize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_usize_usize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_4<usize>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_usize);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig<(), i32>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_i32_void);
#[cfg(feature = "unittests")]
rt::forward!(WasmRunnerBase as CreateSig_4<()>: create_sig(&self) -> Ptr<FunctionSig> = Self::create_sig_void);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner4<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2> {
    pub base: WasmRunnerBase,
    pub _of: PhantomData<(ReturnType, ParamTypes0, ParamTypes1, ParamTypes2)>,
}

rt::derives!([ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy, ParamTypes2: Copy] CommonWasmRunner4<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>, base: WasmRunnerBase);

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy, ParamTypes2: Copy>
    CommonWasmRunner4<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) { WasmRunnerBase::destroy(self); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        execution_tier: TestExecutionTier,
        maybe_import: Ptr<ManuallyImportedJSFunction>,
        main_fn_name: Ptr<i8>,
    ) where
        WasmRunnerBase: CreateSig_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
    {
        WasmRunnerBase::construct(self, maybe_import, execution_tier, 4, isolate);
        let main_fn = self.new_function_3::<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>(main_fn_name);
        // Non-zero if there is an import.
        self.m().main_fn_index = main_fn.function_index() as i32;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner3<ReturnType, ParamTypes0, ParamTypes2> {
    pub base: WasmRunnerBase,
    pub _of: PhantomData<(ReturnType, ParamTypes0, ParamTypes2)>,
}

rt::derives!([ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy] CommonWasmRunner3<ReturnType, ParamTypes0, ParamTypes2>, base: WasmRunnerBase);

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy> CommonWasmRunner3<ReturnType, ParamTypes0, ParamTypes2> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) { WasmRunnerBase::destroy(self); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        execution_tier: TestExecutionTier,
        maybe_import: Ptr<ManuallyImportedJSFunction>,
        main_fn_name: Ptr<i8>,
    ) where
        WasmRunnerBase: CreateSig_3<ReturnType, ParamTypes0, ParamTypes2>,
    {
        WasmRunnerBase::construct(self, maybe_import, execution_tier, 3, isolate);
        let main_fn = self.new_function_str::<ReturnType, ParamTypes0, ParamTypes2>(main_fn_name);
        // Non-zero if there is an import.
        self.m().main_fn_index = main_fn.function_index() as i32;
    }

    #[inline]
    pub unsafe fn make_param(&self, t: i32) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_from_int(t))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner2<ReturnType, ParamTypes0, ParamTypes1> {
    pub base: WasmRunnerBase,
    pub _of: PhantomData<(ReturnType, ParamTypes0, ParamTypes1)>,
}

rt::derives!([ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy] CommonWasmRunner2<ReturnType, ParamTypes0, ParamTypes1>, base: WasmRunnerBase);

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy> CommonWasmRunner2<ReturnType, ParamTypes0, ParamTypes1> {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn destroy(&self) { WasmRunnerBase::destroy(self); }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        execution_tier: TestExecutionTier,
        maybe_import: Ptr<ManuallyImportedJSFunction>,
        main_fn_name: Ptr<i8>,
    ) where
        WasmRunnerBase: CreateSig_2<ReturnType, ParamTypes0, ParamTypes1>,
    {
        WasmRunnerBase::construct(self, maybe_import, execution_tier, 2, isolate);
        let main_fn = self.new_function_2::<ReturnType, ParamTypes0, ParamTypes1>(main_fn_name);
        // Non-zero if there is an import.
        self.m().main_fn_index = main_fn.function_index() as i32;
    }

    #[inline]
    pub unsafe fn make_param_i32(&self, t: i32) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_from_int(t))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner<ReturnType, ParamTypes0> {
    pub base: WasmRunnerBase,
    pub _of: PhantomData<(ReturnType, ParamTypes0)>,
}

rt::derives!([ReturnType: Copy, ParamTypes0: Copy] CommonWasmRunner<ReturnType, ParamTypes0>, base: WasmRunnerBase);

impl<ReturnType: Copy, ParamTypes0: Copy> CommonWasmRunner<ReturnType, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) { WasmRunnerBase::destroy(self); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        execution_tier: TestExecutionTier,
        maybe_import: Ptr<ManuallyImportedJSFunction>,
        main_fn_name: Ptr<i8>,
    ) where
        WasmRunnerBase: CreateSig<ReturnType, ParamTypes0>,
    {
        WasmRunnerBase::construct(self, maybe_import, execution_tier, 1, isolate);
        let main_fn = self.new_function_str_2::<ReturnType, ParamTypes0>(main_fn_name);
        // Non-zero if there is an import.
        self.m().main_fn_index = main_fn.function_index() as i32;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner0<ReturnType> {
    pub base: WasmRunnerBase,
    pub _of: PhantomData<ReturnType>,
}

rt::derives!([ReturnType: Copy] CommonWasmRunner0<ReturnType>, base: WasmRunnerBase);

impl<ReturnType: Copy> CommonWasmRunner0<ReturnType> {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn destroy(&self) { WasmRunnerBase::destroy(self); }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        execution_tier: TestExecutionTier,
        maybe_import: Ptr<ManuallyImportedJSFunction>,
        main_fn_name: Ptr<i8>,
    ) where
        WasmRunnerBase: CreateSig_4<ReturnType>,
    {
        WasmRunnerBase::construct(self, maybe_import, execution_tier, 0, isolate);
        let main_fn = self.new_function::<ReturnType>(main_fn_name);
        // Non-zero if there is an import.
        self.m().main_fn_index = main_fn.function_index() as i32;
    }
}

impl<ReturnType: Copy, ParamTypes2: Copy> CommonWasmRunner3<ReturnType, f64, ParamTypes2> {
    #[inline]
    pub unsafe fn make_param_f64(&self, t: f64) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_young(t))
    }
}

impl<ReturnType: Copy> CommonWasmRunner2<ReturnType, f64, f64> {
    #[inline]
    pub unsafe fn make_param(&self, t: f64) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_young(t))
    }
}

impl<ReturnType: Copy> CommonWasmRunner<ReturnType, f64> {
    #[inline]
    pub unsafe fn make_param(&self, t: f64) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_young(t))
    }
}

impl<ReturnType: Copy> CommonWasmRunner<ReturnType, isize> {
    #[inline]
    pub unsafe fn make_param(&self, t: isize) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle_bigint(BigInt::from_int64_isolate(self.isolate(), t, AllocationType::Young))
    }
}

impl<ReturnType: Copy> CommonWasmRunner<ReturnType, usize> {
    #[inline]
    pub unsafe fn make_param(&self, t: usize) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle_bigint(BigInt::from_uint64_isolate(self.isolate(), t, AllocationType::Young))
    }
}

impl<ReturnType: Copy, ParamTypes2: Copy> CommonWasmRunner3<ReturnType, f32, ParamTypes2> {
    #[inline]
    pub unsafe fn make_param_f32(&self, t: f32) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_young(t as f64))
    }
}

impl<ReturnType: Copy> CommonWasmRunner2<ReturnType, f32, f32> {
    #[inline]
    pub unsafe fn make_param(&self, t: f32) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_young(t as f64))
    }
}

impl<ReturnType: Copy> CommonWasmRunner<ReturnType, f32> {
    #[inline]
    pub unsafe fn make_param(&self, t: f32) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_young(t as f64))
    }
}

impl<ReturnType: Copy> CommonWasmRunner3<ReturnType, ReturnType, isize> {
    #[inline]
    pub unsafe fn make_param_isize(&self, t: isize) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle_bigint(BigInt::from_int64_isolate(self.isolate(), t, AllocationType::Young))
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy> CommonWasmRunner2<ReturnType, ParamTypes0, isize> {
    #[inline]
    pub unsafe fn make_param(&self, t: isize) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle_bigint(BigInt::from_int64_isolate(self.isolate(), t, AllocationType::Young))
    }
}

impl<ReturnType: Copy> CommonWasmRunner<ReturnType, i32> {
    #[inline]
    pub unsafe fn make_param(&self, t: i32) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_from_int(t))
    }
}

impl<ParamTypes0: Copy, ParamTypes1: Copy> CommonWasmRunner2<i32, ParamTypes0, ParamTypes1> {
    #[inline]
    pub unsafe fn make_param_i16(&self, t: i16) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_from_int(t as i32))
    }

    #[inline]
    pub unsafe fn make_param_u16(&self, t: u16) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_from_uint_young(t as u32))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, p: ParamTypes0, p_2: ParamTypes1) -> i32
    where
        Self: MakeParamI32<ParamTypes0> + MakeParamI32<ParamTypes1>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs = array_2 {
            __elems: [
                <Self as MakeParamI32<ParamTypes0>>::make_param(self, p),
                <Self as MakeParamI32<ParamTypes1>>::make_param(self, p_2),
            ],
        };
        let retval = self.call_via_js(self.function().func_index, vector_of_object(param_objs.p()).to_vector());
        if retval.is_null() {
            return -559038737;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl<ParamTypes1: Copy> CommonWasmRunner2<i32, i8, ParamTypes1> {
    #[inline]
    pub unsafe fn make_param_i8(&self, t: i8) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_from_int(t as i32))
    }
}

impl<ParamTypes1: Copy> CommonWasmRunner2<i32, u8, ParamTypes1> {
    #[inline]
    pub unsafe fn make_param_u8(&self, t: u8) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_from_uint_young(t as u32))
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy> CommonWasmRunner2<ReturnType, ParamTypes0, u32> {
    #[inline]
    pub unsafe fn make_param(&self, t: u32) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_from_uint_young(t))
    }
}

impl<ReturnType: Copy> CommonWasmRunner<ReturnType, u32> {
    #[inline]
    pub unsafe fn make_param(&self, t: u32) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_from_uint_young(t))
    }
}

impl<ReturnType: Copy> CommonWasmRunner2<ReturnType, usize, usize> {
    #[inline]
    pub unsafe fn make_param(&self, t: usize) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle_bigint(BigInt::from_uint64_isolate(self.isolate(), t, AllocationType::Young))
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner<f64, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, p: ParamTypes0) -> f64
    where
        Self: MakeParam<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs = array_1 { __elems: [<Self as MakeParam<ParamTypes0>>::make_param(self, p)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_object(param_objs.p()).to_vector());
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner2<f32, ParamTypes0, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, p: ParamTypes0, p_2: ParamTypes0) -> f32
    where
        Self: MakeParamI32<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs = array_2 {
            __elems: [
                <Self as MakeParamI32<ParamTypes0>>::make_param(self, p),
                <Self as MakeParamI32<ParamTypes0>>::make_param(self, p_2),
            ],
        };
        let retval = self.call_via_js(self.function().func_index, vector_of_object(param_objs.p()).to_vector());
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner<f32, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, p: ParamTypes0) -> f32
    where
        Self: MakeParam<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs = array_1 { __elems: [<Self as MakeParam<ParamTypes0>>::make_param(self, p)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_object(param_objs.p()).to_vector());
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl<ParamTypes0: Copy, ParamTypes2: Copy> CommonWasmRunner3<i32, ParamTypes0, ParamTypes2> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, p: ParamTypes0, p_2: ParamTypes0, p_3: ParamTypes2) -> i32
    where
        Self: MakeParamI32_2<ParamTypes0> + MakeParamI32_2<ParamTypes2>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs = array_3 {
            __elems: [
                <Self as MakeParamI32_2<ParamTypes0>>::make_param(self, p),
                <Self as MakeParamI32_2<ParamTypes0>>::make_param(self, p_2),
                <Self as MakeParamI32_2<ParamTypes2>>::make_param(self, p_3),
            ],
        };
        let retval = self.call_via_js(self.function().func_index, vector_of_array(param_objs.p()).to_vector());
        if retval.is_null() {
            return -559038737;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner<i32, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, p: ParamTypes0) -> i32
    where
        Self: MakeParam<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs = array_1 { __elems: [<Self as MakeParam<ParamTypes0>>::make_param(self, p)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_object(param_objs.p()).to_vector());
        if retval.is_null() {
            return -559038737;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner<isize, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, p: ParamTypes0) -> isize
    where
        Self: MakeParam<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs = array_1 { __elems: [<Self as MakeParam<ParamTypes0>>::make_param(self, p)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_object(param_objs.p()).to_vector());
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        cast::<BigInt, Object, _, Tagged<BigInt>>(result.deref_object()).as_int64(Ptr::null())
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner3<isize, ParamTypes0, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, p: ParamTypes0, p_2: ParamTypes0, p_3: ParamTypes0) -> isize
    where
        Self: MakeParamI32_2<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs = array_3 {
            __elems: [
                <Self as MakeParamI32_2<ParamTypes0>>::make_param(self, p),
                <Self as MakeParamI32_2<ParamTypes0>>::make_param(self, p_2),
                <Self as MakeParamI32_2<ParamTypes0>>::make_param(self, p_3),
            ],
        };
        let retval = self.call_via_js(self.function().func_index, vector_of_array(param_objs.p()).to_vector());
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        cast::<BigInt, Object, _, Tagged<BigInt>>(result.deref_object()).as_int64(Ptr::null())
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner<u32, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, p: ParamTypes0) -> u32
    where
        Self: MakeParam<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs = array_1 { __elems: [<Self as MakeParam<ParamTypes0>>::make_param(self, p)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_object(param_objs.p()).to_vector());
        if retval.is_null() {
            return 3735928559;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner2<u32, ParamTypes0, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, p: ParamTypes0, p_2: ParamTypes0) -> u32
    where
        Self: MakeParamI32<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs = array_2 {
            __elems: [
                <Self as MakeParamI32<ParamTypes0>>::make_param(self, p),
                <Self as MakeParamI32<ParamTypes0>>::make_param(self, p_2),
            ],
        };
        let retval = self.call_via_js(self.function().func_index, vector_of_object(param_objs.p()).to_vector());
        if retval.is_null() {
            return 3735928559;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner<usize, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, p: ParamTypes0) -> usize
    where
        Self: MakeParam<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs = array_1 { __elems: [<Self as MakeParam<ParamTypes0>>::make_param(self, p)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_object(param_objs.p()).to_vector());
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        cast::<BigInt, Object, _, Tagged<BigInt>>(result.deref_object()).as_int64(Ptr::null()) as usize
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> rt::Destroy for CommonWasmRunner2<ReturnType, ReturnType, ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CommonWasmRunner2<ReturnType, ReturnType, ReturnType>) {
        CommonWasmRunner2::<ReturnType, ReturnType, ReturnType>::destroy(&*this)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> rt::Destroy for CommonWasmRunner<ReturnType, ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CommonWasmRunner<ReturnType, ReturnType>) {
        CommonWasmRunner::<ReturnType, ReturnType>::destroy(&*this)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> rt::Destroy for CommonWasmRunner0<ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CommonWasmRunner0<ReturnType>) { CommonWasmRunner0::<ReturnType>::destroy(&*this) }
}

#[cfg(feature = "tests")]
impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy> Construct
    for CommonWasmRunner2<ReturnType, ParamTypes0, ParamTypes1>
where
    WasmRunnerBase: CreateSig_2<ReturnType, ParamTypes0, ParamTypes1>,
{
    #[inline(always)]
    unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        execution_tier: TestExecutionTier,
        maybe_import: Ptr<ManuallyImportedJSFunction>,
        main_fn_name: Ptr<i8>,
    ) {
        CommonWasmRunner2::<ReturnType, ParamTypes0, ParamTypes1>::construct(
            self,
            isolate,
            execution_tier,
            maybe_import,
            main_fn_name,
        )
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy, ParamTypes0: Copy> Construct for CommonWasmRunner<ReturnType, ParamTypes0>
where
    WasmRunnerBase: CreateSig<ReturnType, ParamTypes0>,
{
    #[inline(always)]
    unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        execution_tier: TestExecutionTier,
        maybe_import: Ptr<ManuallyImportedJSFunction>,
        main_fn_name: Ptr<i8>,
    ) {
        CommonWasmRunner::<ReturnType, ParamTypes0>::construct(
            self,
            isolate,
            execution_tier,
            maybe_import,
            main_fn_name,
        )
    }
}

impl<ReturnType: Copy, ParamTypes2: Copy> MakeParamI32_2<f64> for CommonWasmRunner3<ReturnType, f64, ParamTypes2> {
    #[inline(always)]
    unsafe fn make_param(&self, t: f64) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner3::<ReturnType, f64, ParamTypes2>::make_param_f64(self, t)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy> MakeParamI32_2<i32>
    for CommonWasmRunner3<ReturnType, ParamTypes0, ParamTypes2>
{
    #[inline(always)]
    unsafe fn make_param(&self, t: i32) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner3::<ReturnType, ParamTypes0, ParamTypes2>::make_param(self, t)
    }
}

impl<ReturnType: Copy> MakeParamI32<f64> for CommonWasmRunner2<ReturnType, f64, f64> {
    #[inline(always)]
    unsafe fn make_param(&self, t: f64) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner2::<ReturnType, f64, f64>::make_param(self, t)
    }
}

impl<ReturnType: Copy> MakeParam<f64> for CommonWasmRunner<ReturnType, f64> {
    #[inline(always)]
    unsafe fn make_param(&self, t: f64) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner::<ReturnType, f64>::make_param(self, t)
    }
}

impl<ReturnType: Copy> MakeParam<isize> for CommonWasmRunner<ReturnType, isize> {
    #[inline(always)]
    unsafe fn make_param(&self, t: isize) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner::<ReturnType, isize>::make_param(self, t)
    }
}

impl<ReturnType: Copy> MakeParam<usize> for CommonWasmRunner<ReturnType, usize> {
    #[inline(always)]
    unsafe fn make_param(&self, t: usize) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner::<ReturnType, usize>::make_param(self, t)
    }
}

impl<ReturnType: Copy, ParamTypes2: Copy> MakeParamI32_2<f32> for CommonWasmRunner3<ReturnType, f32, ParamTypes2> {
    #[inline(always)]
    unsafe fn make_param(&self, t: f32) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner3::<ReturnType, f32, ParamTypes2>::make_param_f32(self, t)
    }
}

impl<ReturnType: Copy> MakeParamI32<f32> for CommonWasmRunner2<ReturnType, f32, f32> {
    #[inline(always)]
    unsafe fn make_param(&self, t: f32) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner2::<ReturnType, f32, f32>::make_param(self, t)
    }
}

impl<ReturnType: Copy> MakeParam<f32> for CommonWasmRunner<ReturnType, f32> {
    #[inline(always)]
    unsafe fn make_param(&self, t: f32) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner::<ReturnType, f32>::make_param(self, t)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy> MakeParamI32<i32>
    for CommonWasmRunner2<ReturnType, ParamTypes0, ParamTypes1>
{
    #[inline(always)]
    unsafe fn make_param(&self, t: i32) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner2::<ReturnType, ParamTypes0, ParamTypes1>::make_param_i32(self, t)
    }
}

impl<ReturnType: Copy> MakeParamI32_2<isize> for CommonWasmRunner3<ReturnType, ReturnType, isize> {
    #[inline(always)]
    unsafe fn make_param(&self, t: isize) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner3::<ReturnType, ReturnType, isize>::make_param_isize(self, t)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy> MakeParamI32<isize> for CommonWasmRunner2<ReturnType, ParamTypes0, isize> {
    #[inline(always)]
    unsafe fn make_param(&self, t: isize) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner2::<ReturnType, ParamTypes0, isize>::make_param(self, t)
    }
}

impl<ReturnType: Copy> MakeParam<i32> for CommonWasmRunner<ReturnType, i32> {
    #[inline(always)]
    unsafe fn make_param(&self, t: i32) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner::<ReturnType, i32>::make_param(self, t)
    }
}

impl<ParamTypes0: Copy, ParamTypes1: Copy> MakeParamI32<i16> for CommonWasmRunner2<i32, ParamTypes0, ParamTypes1> {
    #[inline(always)]
    unsafe fn make_param(&self, t: i16) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner2::<i32, ParamTypes0, ParamTypes1>::make_param_i16(self, t)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CommonWasmRunner<i32, i16> as MakeParam<i16>: make_param(&self, t: i16) -> DirectHandle<Object, Handle<Object>> = Self::make_param);

impl<ParamTypes1: Copy> MakeParamI32<i8> for CommonWasmRunner2<i32, i8, ParamTypes1> {
    #[inline(always)]
    unsafe fn make_param(&self, t: i8) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner2::<i32, i8, ParamTypes1>::make_param_i8(self, t)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CommonWasmRunner3<i32, i8, i32> as MakeParamI32_2<i8>: make_param(&self, t: i8) -> DirectHandle<Object, Handle<Object>> = Self::make_param_i8);
#[cfg(feature = "unittests")]
rt::forward!(CommonWasmRunner<i32, i8> as MakeParam<i8>: make_param(&self, t: i8) -> DirectHandle<Object, Handle<Object>> = Self::make_param);

impl<ParamTypes1: Copy> MakeParamI32<u8> for CommonWasmRunner2<i32, u8, ParamTypes1> {
    #[inline(always)]
    unsafe fn make_param(&self, t: u8) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner2::<i32, u8, ParamTypes1>::make_param_u8(self, t)
    }
}

impl<ParamTypes0: Copy, ParamTypes1: Copy> MakeParamI32<u16> for CommonWasmRunner2<i32, ParamTypes0, ParamTypes1> {
    #[inline(always)]
    unsafe fn make_param(&self, t: u16) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner2::<i32, ParamTypes0, ParamTypes1>::make_param_u16(self, t)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy> MakeParamI32<u32> for CommonWasmRunner2<ReturnType, ParamTypes0, u32> {
    #[inline(always)]
    unsafe fn make_param(&self, t: u32) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner2::<ReturnType, ParamTypes0, u32>::make_param(self, t)
    }
}

impl<ReturnType: Copy> MakeParam<u32> for CommonWasmRunner<ReturnType, u32> {
    #[inline(always)]
    unsafe fn make_param(&self, t: u32) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner::<ReturnType, u32>::make_param(self, t)
    }
}

impl<ReturnType: Copy> MakeParamI32<usize> for CommonWasmRunner2<ReturnType, usize, usize> {
    #[inline(always)]
    unsafe fn make_param(&self, t: usize) -> DirectHandle<Object, Handle<Object>> {
        CommonWasmRunner2::<ReturnType, usize, usize>::make_param(self, t)
    }
}

pub trait MakeParamI32_2<T>: Sized {
    unsafe fn make_param(&self, t: T) -> DirectHandle<Object, Handle<Object>>;
}

pub trait MakeParamI32<T>: Sized {
    unsafe fn make_param(&self, t: T) -> DirectHandle<Object, Handle<Object>>;
}

pub trait MakeParam<ParamTypes0>: Sized {
    unsafe fn make_param(&self, t: ParamTypes0) -> DirectHandle<Object, Handle<Object>>;
}

#[cfg(feature = "unittests")]
impl<ParamTypes0: Copy> CallWith2Values<ParamTypes0, f32> for CommonWasmRunner2<f32, ParamTypes0, ParamTypes0>
where
    Self: MakeParamI32<ParamTypes0>,
{
    #[inline(always)]
    unsafe fn call(&self, p: ParamTypes0, p_2: ParamTypes0) -> f32 {
        CommonWasmRunner2::<f32, ParamTypes0, ParamTypes0>::call(self, p, p_2)
    }
}

#[cfg(feature = "unittests")]
impl<ParamTypes0: Copy> CallWithF64<ParamTypes0, f32> for CommonWasmRunner<f32, ParamTypes0>
where
    Self: MakeParam<ParamTypes0>,
{
    #[inline(always)]
    unsafe fn call(&self, p: ParamTypes0) -> f32 { CommonWasmRunner::<f32, ParamTypes0>::call(self, p) }
}

#[cfg(feature = "unittests")]
rt::forward!(CommonWasmRunner0<f32> as Call<f32>: call(&self) -> f32 = Self::call);

#[cfg(feature = "unittests")]
impl<ParamTypes0: Copy> CallWithF64<ParamTypes0, u32> for CommonWasmRunner<u32, ParamTypes0>
where
    Self: MakeParam<ParamTypes0>,
{
    #[inline(always)]
    unsafe fn call(&self, p: ParamTypes0) -> u32 { CommonWasmRunner::<u32, ParamTypes0>::call(self, p) }
}

#[cfg(feature = "unittests")]
impl<ParamTypes0: Copy> CallWith2Values<ParamTypes0, u32> for CommonWasmRunner2<u32, ParamTypes0, ParamTypes0>
where
    Self: MakeParamI32<ParamTypes0>,
{
    #[inline(always)]
    unsafe fn call(&self, p: ParamTypes0, p_2: ParamTypes0) -> u32 {
        CommonWasmRunner2::<u32, ParamTypes0, ParamTypes0>::call(self, p, p_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CommonWasmRunner0<u32> as Call<u32>: call(&self) -> u32 = Self::call);

/// Helper Functions.
pub unsafe fn is_same_nan(expected: u16, actual: u16) -> bool {
    // Sign is non-deterministic.
    let expected_bits = expected & !0x8000;
    let actual_bits = actual & !0x8000;
    expected_bits == actual_bits
}

pub unsafe fn is_same_nan_f32(expected: f32, actual: f32) -> bool {
    // Sign is non-deterministic.
    let expected_bits = bit_cast::<u32, _>(expected.p()) & !0x80000000;
    let actual_bits = bit_cast::<u32, _>(actual.p()) & !0x80000000;
    // Some implementations convert signaling NaNs to quiet NaNs.
    expected_bits == actual_bits || (expected_bits | 0x00400000) == actual_bits
}

pub unsafe fn is_same_nan_f64(expected: f64, actual: f64) -> bool {
    // Sign is non-deterministic.
    let expected_bits = bit_cast::<usize, _>(expected.p()) & !0x8000000000000000;
    let actual_bits = bit_cast::<usize, _>(actual.p()) & !0x8000000000000000;
    // Some implementations convert signaling NaNs to quiet NaNs.
    expected_bits == actual_bits || (expected_bits | 0x0008000000000000) == actual_bits
}

pub unsafe fn get_dispatch_table(
    instance: DirectHandle<WasmTrustedInstanceData>,
    table_index: u32,
) -> Tagged<WasmDispatchTable> {
    let table = instance.dispatch_tables().get(table_index).base;
    trusted_cast::<WasmDispatchTable, Object, _, _>(table)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTargetAndImplicitArg {
    pub implicit_arg: DirectHandle<TrustedObject>,
    pub call_target: WasmCodePointer,
}

impl FunctionTargetAndImplicitArg {
    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        target_instance_data: DirectHandle<WasmTrustedInstanceData>,
        target_func_index: i32,
    ) -> Self {
        let mut this = Self { implicit_arg: DirectHandle::new(), call_target: WasmCodePointer::new() };
        this.implicit_arg =
            <DirectHandle<TrustedObject>>::from_direct_handle_wasm_trusted_instance_data(target_instance_data);
        if target_func_index < target_instance_data.module().num_imported_functions as i32 {
            // The function in the target instance was imported. Load the ref from the
            // dispatch table for imports.
            this.implicit_arg = direct_handle_tagged::<TrustedObject, _, Handle_2<TrustedObject>>(
                trusted_cast::<TrustedObject, Object, _, Tagged<TrustedObject>>(
                    target_instance_data.dispatch_table_for_imports().implicit_arg(target_func_index),
                ),
                isolate,
            );
        }
        this.call_target = target_instance_data.get_call_target(target_func_index as u32);
        this
    }

    /// The "implicit_arg" will be a WasmTrustedInstanceData or a WasmImportData.
    #[inline]
    pub unsafe fn implicit_arg(&self) -> DirectHandle<TrustedObject> { self.implicit_arg }

    #[inline]
    pub unsafe fn call_target(&self) -> WasmCodePointer { self.call_target }
}

impl TestingModuleBuilder {
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        maybe_import: Ptr<ManuallyImportedJSFunction>,
        tier: TestExecutionTier,
        isolate: Ptr<Isolate>,
    ) {
        self.m().module = make_shared::<WasmModule>();
        self.m().isolate = isolate;
        self.m().enabled_features = WasmEnabledFeatures::from_isolate(self.isolate);
        self.m().global_offset = 0;
        self.m().mem0_start = Ptr::null();
        self.m().mem0_size = 0;
        self.m().execution_tier = tier;
        self.m().instance_object = <DirectHandle<WasmInstanceObject>>::new();
        self.m().trusted_instance_data = <DirectHandle<WasmTrustedInstanceData>>::new();
        self.m().native_module = Ptr::null();
        self.m().max_steps = MAX_NUM_STEPS;
        // In this test setup, the NativeModule gets allocated before functions get
        // added. The tiering budget array, which gets allocated in the NativeModule
        // constructor, therefore does not have slots for functions that get added
        // later. By disabling dynamic tiering, the tiering budget does not get
        // accessed by generated code.
        V8_FLAGS.wasm_dynamic_tiering.set(false);
        WasmJs::install(self.isolate);
        self.module.m().untagged_globals_buffer_size = MAX_GLOBALS_SIZE;
        let mut maybe_import_index: u32 = 0;
        if !maybe_import.is_null() {
            // Manually add an imported function before any other functions.
            // This must happen before the instance object is created, since the
            // instance object allocates import entries.
            maybe_import_index =
                self.add_function(maybe_import.sig, Ptr::null(), TestingModuleBuilderFunctionType::Import);
            rt::dcheck!(0 == maybe_import_index);
        }
        self.m().instance_object = self.init_instance_object();
        self.m().trusted_instance_data =
            direct_handle_tagged::<WasmTrustedInstanceData, _, Handle_2<WasmTrustedInstanceData>>(
                self.instance_object.trusted_data(IsolateForSandbox::from_isolate(self.isolate)),
                self.isolate,
            );
        self.trusted_instance_data.set_tables(
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(self.isolate).empty_fixed_array()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if !maybe_import.is_null() {
            rt::object!(code_ref_scope = WasmCodeRefScope::construct());
            // Manually compile an import wrapper and insert it into the instance.
            let sig_index = get_type_canonicalizer().add_recursive_group(maybe_import.sig);
            let sig = get_type_canonicalizer().lookup_function_signature(sig_index);
            let type_ = CanonicalValueType::ref_(sig_index, SharedFlag::new(false), RefTypeKind::Function);
            rt::local!(
                resolved = ResolvedWasmImport::construct(
                    DirectHandle::new(),
                    -1,
                    DirectHandle::from_direct_handle_js_function(maybe_import.js_function),
                    type_,
                    sig,
                    WellKnownImport::Uninstantiated
                )
            );
            let kind = resolved.kind();
            let callable = resolved.callable();
            let mut expected_arity = sig.parameter_count() as i32;
            if matches!(kind, ImportCallKind::JSFunction) {
                expected_arity = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(callable)
                    .shared()
                    .internal_formal_parameter_count_without_receiver() as i32;
            }
            rt::scoped!(
                shared_ptr<WasmWrapperHandle>,
                wrapper_handle = get_wasm_import_wrapper_cache()
                    .get_compiled(isolate, ImportWrapperCacheKey::new(kind, sig, expected_arity, Suspend::NoSuspend))
            );
            Ptr::to(&mut ImportedFunctionEntry::new(self.trusted_instance_data, maybe_import_index as i32))
                .set_wasm_to_wrapper(
                    self.isolate,
                    callable,
                    shared_ptr::new_move(wrapper_handle.p()),
                    resolved.suspend(),
                    sig,
                );
        }
    }

    pub unsafe fn destroy(&self) {
        if self.native_module.has_debug_info() {
            self.native_module.get_debug_info().remove_isolate(self.isolate);
        }
        // When the native module dies and is erased from the cache, it is expected to
        // have either valid bytes or no bytes at all.
        self.native_module.set_wire_bytes(Ptr::to(&mut rt::scoped(UniqueArray::<u8>::new()).0));
        self.module.destroy();
    }

    pub unsafe fn add_memory(
        &self,
        size: u32,
        shared: SharedFlag,
        address_type: AddressType,
        max_size: optional_2<usize>,
    ) -> Ptr<u8> {
        // The TestingModuleBuilder only supports one memory currently.
        check_eq_2!(0, self.module.memories.size(), c"0 == module_->memories.size()");
        check_null!(self.mem0_start, c"(mem0_start_) == nullptr");
        check_eq_4!(0, self.mem0_size, c"0 == mem0_size_");
        check_eq!(
            0,
            *Ptr::to(&mut self.trusted_instance_data.memory_objects().length()).value_move(),
            c"0u == trusted_instance_data_->memory_objects()->length().value()"
        );
        let initial_pages = (round_up_value_u32(size, WASM_PAGE_SIZE as isize) as usize / WASM_PAGE_SIZE) as u32;
        let maximum_pages: u32 = if max_size.has_value() {
            (round_up_usize(*max_size.value_mut(), WASM_PAGE_SIZE as isize) / WASM_PAGE_SIZE) as u32
        } else {
            initial_pages
        };
        // Allocate heap objects before resizing module->memories so heap
        // verification sees consistent array lengths if GC triggers during
        // allocation.
        let memory_object = WasmMemoryObject::make_i32(
            self.isolate,
            initial_pages as i32,
            maximum_pages as i32,
            shared,
            address_type,
            MaybeDirectHandle::new(),
        )
        .to_handle_checked();
        let memory_objects = <DirectHandle<FixedArray>>::from_handle(self.isolate.factory().new_fixed_array(
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        memory_objects.set_value(0, TaggedObject::from_tagged_impl(memory_object.deref().base.base), DEFAULT_MODE);
        let memory_bases_and_sizes = TrustedFixedAddressArray::make(self.isolate, 2);
        let shared_memory_backing_stores = <DirectHandle<ProtectedFixedArray>>::from_handle(if *shared.value_mut() {
            self.isolate.factory().new_protected_fixed_array(1)
        } else {
            self.isolate.factory().empty_protected_fixed_array()
        });
        self.module.memories.resize(1);
        let memory = self.module.memories.index_mut(0);
        memory.m().initial_pages = initial_pages;
        memory.m().maximum_pages = maximum_pages as usize;
        memory.m().address_type = address_type;
        memory.m().is_shared = shared;
        update_computed_information(memory);
        self.trusted_instance_data.set_memory_objects(memory_objects.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.trusted_instance_data
            .set_memory_bases_and_sizes(memory_bases_and_sizes.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.trusted_instance_data.set_shared_memory_backing_stores(
            shared_memory_backing_stores.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.m().mem0_start =
            Ptr::to(&mut rt::scoped(memory_object.backing_store()).0).arrow_mut().buffer_start().cast();
        self.m().mem0_size = size;
        check!(size == 0 || !self.mem0_start.is_null(), c"size == 0 || mem0_start_");
        // Keep memory_bases_and_sizes zero-initialized until use_in_instance populates
        // shared_memory_backing_stores and calls set_raw_memory, so heap verification
        // succeeds if GC triggers inside use_in_instance.
        WasmMemoryObject::use_in_instance(self.isolate, memory_object, self.trusted_instance_data, 0);
        if !*shared.value_mut() {
            // TODO(wasm): Delete the following line when test-run-wasm will use a
            // multiple of kPageSize as memory size. At the moment, this is used to
            // shrink non-shared memory to a sub-page size for testing purposes.
            self.trusted_instance_data.set_raw_memory(0, self.mem0_start, self.mem0_size as usize);
        }
        self.mem0_start
    }

    pub unsafe fn add_function(
        &self,
        sig: Ptr<FunctionSig>,
        name: Ptr<i8>,
        type_: TestingModuleBuilderFunctionType,
    ) -> u32 {
        if self.module.functions.size() == 0 {
            // TODO(titzer): Reserving space here to avoid the underlying WasmFunction
            // structs from moving.
            self.module.functions.reserve(MAX_FUNCTIONS as usize);
            self.module.type_feedback.well_known_imports.initialize(MAX_FUNCTIONS as i32);
        }
        let index = self.module.functions.size() as u32;
        // sig
        // func_index
        // sig_index
        // code
        // imported
        // exported
        self.module.functions.push_back(Ptr::to(&mut WasmFunction {
            sig,
            func_index: index,
            sig_index: ModuleTypeIndex { base: TypeIndex { index: 0 } },
            code: WireBytesRef::with_offset(0, 0),
            imported: false,
            exported: false,
            declared: false,
            exact: false,
        })); // declared
        if matches!(type_, TestingModuleBuilderFunctionType::Import) {
            // DCHECK_EQ(0, module->num_declared_functions);
            let p = self.module.num_imported_functions.p();
            *p.m() = (*p).wrapping_add(1);
            self.module.functions.back_mut().m().imported = true;
        } else {
            let p = self.module.num_declared_functions.p();
            *p.m() = (*p).wrapping_add(1);
        }
        // DCHECK_EQ(module->functions.size(), module->num_imported_functions + module->num_declared_functions);
        if !name.is_null() {
            let name_vec = one_byte_vector(name);
            self.module.lazily_generated_names.add_for_testing(
                index as i32,
                WireBytesRef::with_offset(self.add_bytes(name_vec), name_vec.size() as u32),
            );
        }
        rt::dcheck!(index < MAX_FUNCTIONS); // limited for testing.
        if !self.trusted_instance_data.is_null() {
            let func_refs = self
                .isolate
                .factory()
                .new_fixed_array_with_zeroes::<Isolate>(self.module.functions.size() as u32, AllocationType::Young);
            self.trusted_instance_data.set_func_refs(func_refs.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        index
    }

    /// Freezes the signature map of the module and allocates the storage for
    /// export wrappers.
    pub unsafe fn initialize_wrapper_cache(&self) {
        TypeCanonicalizer::prepare_for_canonical_type_id(
            self.isolate,
            self.module.max_canonical_type_index(),
            SharedFlag::from_copy(self.module.has_shared_part),
        );
        let maps = <DirectHandle<FixedArray>>::from_handle(self.isolate.factory().new_fixed_array(
            self.module.types.size() as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut index: u32 = 0;
        while (index as usize) < self.module.types.size() {
            create_map_for_type(self.isolate, self.module.get(), ModuleTypeIndex { base: TypeIndex { index } }, maps);
            index = index.wrapping_add(1);
        }
        self.trusted_instance_data.set_managed_object_maps(maps.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Wrap the code so it can be called as a JS function.
    pub unsafe fn wrap_code(&self, index: u32) -> DirectHandle<JSFunction> {
        self.initialize_wrapper_cache();
        let func_ref = WasmTrustedInstanceData::get_or_create_func_ref(
            self.isolate,
            self.trusted_instance_data,
            index as i32,
            PrecreateExternal::PrecreateExternal,
        );
        let internal = <DirectHandle<WasmInternalFunction>>::with_object(
            func_ref.internal(IsolateForSandbox::from_isolate(self.isolate)),
            self.isolate,
        );
        WasmInternalFunction::get_or_create_external(internal)
    }

    /// If function_indexes is {nullptr}, the contents of the table will be
    /// initialized with null functions.
    pub unsafe fn add_indirect_function_table(
        &self,
        function_indexes: Ptr<u16>,
        table_size: u32,
        table_type: ValueType,
    ) {
        let table_index = self.module.tables.size() as u32;
        self.module.tables.emplace_back();
        let table = self.module.tables.back_mut();
        table.m().initial_size = table_size;
        table.m().maximum_size = table_size as usize;
        table.m().has_maximum_size = true;
        table.m().type_ = table_type;
        let value = <DirectHandle<HeapObject>>::from_handle(if table.type_.use_wasm_null() {
            cast::<HeapObject, WasmNull, _, Handle_2<HeapObject>>(self.isolate.factory().wasm_null())
        } else {
            cast::<HeapObject, Null, _, Handle_2<HeapObject>>(self.isolate.factory().null_value())
        });
        let canonical_type = self.module.canonical_type(table.type_);
        let mut dispatch_table = <DirectHandle<WasmDispatchTable>>::new();
        // TODO(clemensb): Make this configurable.
        let table_obj = WasmTableObject::make(
            self.isolate,
            direct_handle_tagged(
                self.instance_object.trusted_data(IsolateForSandbox::from_isolate(self.isolate)),
                self.isolate,
            ),
            table.type_,
            canonical_type,
            table.initial_size,
            table.has_maximum_size,
            table.maximum_size,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(value),
            AddressType::I32,
            dispatch_table.p(),
            MaybeDirectHandle::new(),
        );
        WasmDispatchTable::add_use(self.isolate, dispatch_table, self.trusted_instance_data, table_index as i32);
        // Store the shortcut to the dispatch table.
        let old_dispatch_tables = <DirectHandle<ProtectedFixedArray>>::with_object(
            self.trusted_instance_data.dispatch_tables(),
            self.isolate,
        );
        let old_dispatch_tables_len = *Ptr::to(&mut TrustedFixedArrayBase::length(&old_dispatch_tables)).value_move();
        rt::dcheck!(table_index == old_dispatch_tables_len);
        let new_dispatch_tables = <DirectHandle<ProtectedFixedArray>>::from_handle(
            self.isolate.factory().new_protected_fixed_array(table_index.wrapping_add(1)),
        );
        for i in 0..old_dispatch_tables_len {
            new_dispatch_tables.set_value(i, old_dispatch_tables.get(i), DEFAULT_MODE);
        }
        new_dispatch_tables.set_value(table_index, TaggedUnion::from_tagged(dispatch_table.deref()), DEFAULT_MODE);
        if table_index == 0 {
            self.trusted_instance_data
                .set_dispatch_table0(dispatch_table.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        self.trusted_instance_data
            .set_dispatch_tables(new_dispatch_tables.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        if !function_indexes.is_null() {
            rt::object!(code_ref_scope = WasmCodeRefScope::construct());
            for i in 0..table_size {
                let function_index = *function_indexes.offset(i as isize) as u32;
                let function = self.module.functions.index_mut(function_index as usize);
                let sig_id = self.module.canonical_sig_id(function.sig_index);
                let entry = FunctionTargetAndImplicitArg::new(
                    self.isolate,
                    self.trusted_instance_data,
                    function.func_index as i32,
                );
                let mut maybe_wrapper =
                    rt::room!(optional<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>);
                if function_index < self.module.num_imported_functions {
                    self.trusted_instance_data
                        .dispatch_table_for_imports()
                        .maybe_get_wrapper_handle(maybe_wrapper.p(), function_index as i32);
                } else {
                    maybe_wrapper =
                        optional::<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>::from_nullopt_t(
                            NULLOPT,
                        );
                }
                let _maybe_wrapper = rt::guard(maybe_wrapper.p());
                if maybe_wrapper.to_bool() {
                    // !V8_ENABLE_DRUMBRAKE
                    get_dispatch_table(self.trusted_instance_data, table_index).set_for_wrapper(
                        i as i32,
                        trusted_cast::<WasmImportData, TrustedObject, _, _>(entry.implicit_arg().deref()),
                        shared_ptr::new_move(maybe_wrapper.deref_mut()),
                        sig_id,
                        NewOrExistingEntry::NewEntry,
                    );
                } else {
                    // !V8_ENABLE_DRUMBRAKE
                    get_dispatch_table(self.trusted_instance_data, table_index).set_for_non_wrapper(
                        i as i32,
                        trusted_cast::<WasmTrustedInstanceData, TrustedObject, _, _>(entry.implicit_arg().deref()),
                        entry.call_target(),
                        sig_id,
                        NewOrExistingEntry::NewEntry,
                    );
                }
                WasmTableObject::set_function_table_placeholder(
                    self.isolate,
                    table_obj,
                    i as i32,
                    self.trusted_instance_data,
                    *function_indexes.offset(i as isize) as i32,
                );
            }
        }
        let old_tables = <DirectHandle<FixedArray>>::with_object(self.trusted_instance_data.tables(), self.isolate);
        let new_tables = <DirectHandle<FixedArray>>::from_handle(self.isolate.factory().copy_fixed_array_and_grow(
            old_tables,
            1,
            AllocationType::Young,
        ));
        new_tables.set_value(
            *Ptr::to(&mut old_tables.length()).value_move(),
            TaggedObject::from_tagged_impl(table_obj.deref().base.base),
            DEFAULT_MODE,
        );
        self.trusted_instance_data.set_tables(new_tables.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn add_bytes(&self, bytes: Vector<u8>) -> u32 {
        let old_bytes = self.native_module.wire_bytes();
        let old_size = old_bytes.size() as u32;
        // Avoid placing strings at offset 0, this might be interpreted as "not
        // set", e.g. for function names.
        let bytes_offset: u32 = if old_size != 0 { old_size } else { 1 };
        let new_size = (bytes_offset as usize).wrapping_add(bytes.size());
        rt::object!(mut new_bytes = UniqueArray::<u8>::make(new_size));
        if old_size > 0 {
            rt::memcpy(
                new_bytes.begin().cast::<rt::c_void>(),
                old_bytes.begin().cast::<rt::c_void>(),
                old_size as usize,
            );
        } else {
            // Set the unused byte. It is never decoded, but the bytes are used as the
            // key in the native module cache.
            *new_bytes.index(0).m() = 0;
        }
        rt::memcpy(
            new_bytes.begin().offset(bytes_offset as isize).cast::<rt::c_void>(),
            bytes.begin().cast::<rt::c_void>(),
            bytes.size(),
        );
        {
            rt::temp!(t, UniqueArray<u8>);
            self.native_module.set_wire_bytes({
                t.p().construct_2(new_bytes.p());
                t.live()
            });
        }
        bytes_offset
    }

    pub unsafe fn add_exception(&self, sig: Ptr<FunctionSig>) -> u32 {
        // DCHECK_EQ(0, sig->return_count());
        let index = self.module.tags.size() as u32;
        let object = self.module.tags.p();
        let a = self.add_signature(sig);
        object.emplace_back_with_2_args_3(sig, a);
        let tag = WasmExceptionTag::make(self.isolate, index as i32);
        let mut table =
            <DirectHandle<TrustedFixedArray>>::with_object(self.trusted_instance_data.tags_table(), self.isolate);
        table = <DirectHandle<TrustedFixedArray>>::from_handle(
            self.isolate.factory().copy_trusted_fixed_array_and_grow(table, 1, AllocationType::Trusted),
        );
        self.trusted_instance_data.set_tags_table(table.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        table.set_value(index, TaggedObject::from_tagged_impl(tag.deref().base.base), DEFAULT_MODE);
        index
    }

    pub unsafe fn add_passive_data_segment(&self, bytes: Vector<u8>) -> u32 {
        let index = self.module.data_segments.size() as u32;
        // DCHECK_EQ(index, module->data_segments.size());
        // DCHECK_EQ(index, trusted_instance_data->data_segments()->length().value());
        // Add a passive data segment. This isn't used by function compilation, but
        // but it keeps the index in sync. The data segment's source will not be
        // correct, since we don't store data in the module wire bytes.
        self.module.data_segments.push_back(Ptr::to(&mut WasmDataSegment::passive_for_testing()));
        // The num_declared_data_segments (from the DataCount section) is used
        // to validate the segment index, during function compilation.
        self.module.m().num_declared_data_segments = index.wrapping_add(1);
        let new_data_segments = TrustedPodArray::<WireBytesRef>::make(self.isolate, index.wrapping_add(1));
        for i in 0..index {
            new_data_segments.set(i, Ptr::to(&mut self.trusted_instance_data.data_segments().get(i)));
        }
        let new_segment_offset = self.add_bytes(bytes);
        // DCHECK_LE(bytes.size(), kMaxUInt32);
        new_data_segments.set(index, Ptr::to(&mut WireBytesRef::with_offset(new_segment_offset, bytes.size() as u32)));
        self.trusted_instance_data.set_data_segments(new_data_segments.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        index
    }

    pub unsafe fn add_global(&self, type_: ValueType) -> Ptr<WasmGlobal> {
        let size = type_.value_kind_size();
        self.m().global_offset = round_up_value_u32(self.global_offset, size as isize); // align
        // Make sure that the returned pointer stays valid by pre-reserving enough
        // space.
        self.module.globals.reserve(MAX_GLOBALS_SIZE as usize);
        self.module.globals.push_back(Ptr::to(&mut WasmGlobal {
            type_,
            mutability: true,
            init: ConstantExpression::new(),
            mutable_imported_global_index: self.global_offset,
            shared: SharedFlag::new(false),
            imported: false,
            exported: false,
            initializer_ends_with_struct_new: false,
        }));
        self.m().global_offset = self.global_offset.wrapping_add(size as u32);
        // limit number of globals.
        let _cmp = self.global_offset < MAX_GLOBALS_SIZE;
        rt::check!(_cmp, v8_fatal, c"global_offset_ < kMaxGlobalsSize");
        self.module.globals.back_mut()
    }

    pub unsafe fn init_instance_object(&self) -> DirectHandle<WasmInstanceObject> {
        // Compute the estimate based on {MAX_FUNCTIONS} because we might still add
        // functions later. Assume 1k of code per function.
        let estimated_code_section_length = (MAX_FUNCTIONS * 1024) as i32;
        // Pretend to have `MAX_FUNCTIONS` already when allocating the `NativeModule`.
        // DCHECK_EQ(0, module->num_declared_functions);
        self.module.m().num_declared_functions = MAX_FUNCTIONS;
        let code_size_estimate = WasmCodeManager::estimate_native_module_code_size_i32(
            MAX_FUNCTIONS as i32,
            estimated_code_section_length as usize,
        );
        rt::scoped!(
            shared_ptr<NativeModule>,
            native_module = get_wasm_engine().new_native_module(
                self.isolate,
                self.enabled_features,
                WasmDetectedFeatures::new(),
                Ptr::to(&mut rt::scoped(CompileTimeImports::new()).0),
                shared_ptr::from_shared_ptr_copy_2(self.module),
                code_size_estimate
            )
        );
        // Reset the declared functions; functions will be added later in the test.
        self.module.m().num_declared_functions = 0;
        native_module.set_wire_bytes(Ptr::to(&mut rt::scoped(UniqueArray::<u8>::new()).0));
        native_module.compilation_state().set_compilation_id(0);
        let script = get_wasm_engine().get_or_create_script(self.isolate, native_module.p(), *NO_SOURCE_URL.p());
        let globals_buffer = <DirectHandle<ByteArray>>::from_handle(self.isolate.factory().new_byte_array(
            MAX_GLOBALS_SIZE,
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        ));
        fill_u8(globals_buffer.begin(), globals_buffer.end(), Ptr::to(&mut 0));
        let module_object = WasmModuleObject::make(self.isolate, script, MaybeDirectHandle::new());
        self.m().native_module = native_module.get();
        let trusted_data = WasmTrustedInstanceData::make(
            self.isolate,
            module_object,
            shared_ptr::new_move(native_module.p()),
            MaybeDirectHandle::new(),
        );
        // TODO(42204563): Avoid crashing if the instance object is not available.
        check!(trusted_data.has_instance_object(), c"trusted_data->has_instance_object()");
        let instance_object =
            <DirectHandle<WasmInstanceObject>>::with_object(trusted_data.instance_object(), self.isolate);
        trusted_data.set_tags_table(
            self.isolate.factory().empty_trusted_fixed_array().deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        trusted_data.set_untagged_globals_buffer(globals_buffer.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let feedback_vector =
            self.isolate.factory().new_fixed_array_with_zeroes::<Isolate>(MAX_FUNCTIONS, AllocationType::Young);
        trusted_data.set_feedback_vectors(feedback_vector.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        instance_object
    }
}

pub static NO_SOURCE_URL: rt::Const<string_view> =
    rt::Const::new(string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData });

impl WasmFunctionCompiler {
    pub unsafe fn build_vector(&self, mut bytes: Vector<u8>) {
        let locals_size = self.local_decls.size();
        let total_size = bytes.size().wrapping_add(locals_size).wrapping_add(1);
        let buffer = self.zone.allocate_array::<u8>(total_size);
        // Prepend the local decls to the code.
        self.local_decls.emit(buffer);
        // Emit the code.
        rt::memcpy(buffer.add(locals_size).cast::<rt::c_void>(), bytes.begin().cast::<rt::c_void>(), bytes.size());
        // Append an extra end opcode.
        *buffer.add(total_size.wrapping_sub(1)).m() = EXPR_END as u8;
        bytes = vector_of_with_size(buffer, total_size).to_vector();
        self.function.m().code = WireBytesRef::with_offset(self.builder.add_bytes(bytes), bytes.size() as u32);
        let native_module = self.builder.trusted_instance_data().native_module();
        let wire_bytes = native_module.wire_bytes();
        rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
        rt::object!(mut func_wire_bytes = UniqueArray::<u8>::new_for_overwrite(self.function.code.length() as usize));
        rt::memcpy(
            func_wire_bytes.begin().cast::<rt::c_void>(),
            wire_bytes.begin().offset(self.function.code.offset() as isize).cast::<rt::c_void>(),
            func_wire_bytes.size(),
        );
        let func_body = FunctionBody::new(
            self.function.sig,
            self.function.code.offset(),
            func_wire_bytes.begin(),
            func_wire_bytes.end(),
        );
        let for_debugging: ForDebugging = if !matches!(native_module.is_in_debug_state(), DebugState::NotDebugging) {
            ForDebugging::ForDebugging
        } else {
            ForDebugging::NotForDebugging
        };
        let mut unused_detected_features = WasmDetectedFeatures::new();
        rt::object!(
            VoidResult,
            validation_result = validate_function_body(
                self.zone,
                env.enabled_features,
                env.module,
                unused_detected_features.p(),
                func_body.p()
            )
        );
        if validation_result.failed() {
            fatal!(c"Validation failed: %s".p(), validation_result.error().message().c_str());
        }
        if FlagValues::WASM_JITLESS.to_value() {
            return;
        }
        rt::object!(result = OptionalWasmCompilationResult::construct());
        if self.builder.test_execution_tier() == test_execution_tier::LIFTOFF_FOR_FUZZING {
            let mut t = LiftoffOptions {
                func_index: self.function.func_index as i32,
                for_debugging: ForDebugging::ForDebugging,
                counter_updates: native_module.counter_updates(),
                detected_features: Ptr::null(),
                breakpoints: Vector::new(),
                dead_breakpoints: Vector::new(),
                debug_sidetable: Ptr::null(),
                max_steps: self.builder.max_steps_ptr(),
                deopt_info_bytecode_offset: u32::MAX,
                deopt_location_kind: LocationKindForDeopt::None,
            };
            rt::object!(WasmCompilationResult, t_2 = execute_liftoff_compilation(env.p(), func_body.p(), t.p()));
            result.emplace_with_arg_4::<WasmCompilationResult, WasmCompilationResult>(t_2);
        } else {
            let unit = WasmCompilationUnit::new(
                self.function.func_index as i32,
                self.builder.execution_tier(),
                for_debugging,
                ALREADY_VALIDATED,
            );
            rt::scoped!(shared_ptr<WireBytesStorage>, t = native_module.compilation_state().get_wire_bytes_storage());
            rt::object!(
                WasmCompilationResult,
                t_2 = unit.execute_compilation(
                    env.p(),
                    t.get(),
                    native_module.counter_updates(),
                    unused_detected_features.p()
                )
            );
            result.emplace_with_arg_4::<WasmCompilationResult, WasmCompilationResult>(t_2);
        }
        check!(result.arrow_mut().succeeded(), c"result->succeeded()");
        let code = native_module.publish_code(native_module.add_compiled_code((*result).deref_mut_2()));
        rt::dcheck!(!code.is_null());
        let script = self.builder.instance_object().module_object().script();
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
            source_url = cast::<String, Object, _, Tagged<String>>(script.name()).to_c_string(Ptr::null())
        );
        if WasmCode::should_be_logged(self.isolate()) {
            code.log_code(self.isolate(), source_url.get(), script.id());
        }
    }

    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        sig: Ptr<FunctionSig>,
        builder: Ptr<TestingModuleBuilder>,
        name: Ptr<i8>,
    ) {
        self.m().zone = zone;
        self.m().builder = builder;
        self.m().local_decls = LocalDeclEncoder::new(zone, sig);
        // Get a new function from the testing module.
        let index = builder.add_function(sig, name, TestingModuleBuilderFunctionType::Wasm) as i32;
        self.m().function = self.builder.get_function_at(index);
    }

    pub unsafe fn destroy(&self) {}
}

impl WasmRunnerBase {
    pub unsafe fn create_sig_with_return_type(
        &self,
        return_type: MachineType,
        param_types: Vector<MachineType>,
    ) -> Ptr<FunctionSig> {
        let return_count = if return_type.IsNone() { 0i32 } else { 1i32 } as usize;
        let param_count = param_types.size();
        let sig_builder = SignatureBuilder::<FunctionSig, ValueType>::new_wasm_module_signature_storage(
            self.builder.module().signature_storage.p(),
            return_count,
            param_count,
        );
        // Convert machine types to local types, and check that there are no
        // MachineType::None()'s in the parameters.
        if return_count != 0 {
            sig_builder.add_return(ValueType::for_(return_type));
        }
        for param in rt::values(param_types.begin(), param_types.end()) {
            check_ne_3!(MachineType::None_(), param, c"MachineType::None() != param");
            sig_builder.add_param(ValueType::for_(param));
        }
        sig_builder.get()
    }
}
