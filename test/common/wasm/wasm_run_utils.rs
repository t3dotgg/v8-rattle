// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-run-utils.cc, test/common/wasm/wasm-run-utils.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::array::{ArrayObjectDirectHandle1, ArrayObjectDirectHandle2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrDebugSideTable, UniquePtrI8Array, default_delete, make_shared_2, shared_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalJSFunction, OptionalMoveBaseWasmCompilationResult,
    OptionalStorageBaseJSFunctionDirectHandleVector, OptionalWasmWrapperHandle, optional, optional_2,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{
    VectorTypeDefinition, VectorWasmDataSegment, VectorWasmFunction, VectorWasmFunctionCompiler, VectorWasmGlobal,
    VectorWasmMemory, VectorWasmTable, VectorWasmTag,
};
use crate::opaque::{HeapObjectSizeTag, SharedFlagTag};
use crate::src::base::logging::{
    CmpEqImpl_5, check, check_eq_2, check_null, cmp_eq_impl_i32_2, cmp_eq_impl_i32_usize, fatal, unreachable, v8_fatal,
};
use crate::src::base::macros::{bit_cast, round_up_usize};
use crate::src::base::memory::{
    read_little_endian_value, write_little_endian_value, write_unaligned_value, write_unaligned_value_2,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{
    ConstVector, Vector, one_byte_vector, vector_of, vector_of_array_ref_2, vector_of_initializer_list,
    vector_of_with_size,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::{Signature, SignatureBuilderFunctionSig};
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{AllocationAlignment, AllocationHint, AllocationType, WasmCodePointer};
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::logging::{cmp_gt_impl_i32_usize, cmp_lt_impl_lhs_u32_2};
use crate::src::copies::base::macros::round_up_x_u32;
use crate::src::copies::lib::algorithm::fill_u8_ptr;
use crate::src::execution::execution::{Execution, MessageHandling};
use crate::src::execution::isolate::{Isolate, SaveContext};
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{
    DEFAULT_MODE, FixedArray, ProtectedFixedArray, TaggedArrayBase, TaggedArrayBaseProtectedFixedArray,
    TaggedArrayBaseTrustedFixedArray, TrustedFixedArray,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{
    ByteArray, PrimitiveArrayBase, TrustedByteArray, TrustedFixedAddressArray,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_bigint, is_heap_number};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::managed::{CppGCManagedPtr, TrustedManaged};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Null;
use crate::src::objects::pod_array::{PodArrayBase, TrustedPodArray};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedNumber, TaggedObject, TaggedSmiUnionTrustedObject};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::baseline::liftoff_compiler::{LiftoffOptions, LocationKindForDeopt, execute_liftoff_compilation};
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::compilation_environment::{CompilationEnv, CompilationState, WireBytesStorage};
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
use crate::src::wasm::wasm_debug::DebugInfo;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine, get_wasm_import_wrapper_cache};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_js::WasmJs;
use crate::src::wasm::wasm_module::{
    AddressType, LazilyGeneratedNames, WasmDataSegment, WasmFunction, WasmGlobal, WasmModule, WireBytesRef,
    update_computed_information,
};
use crate::src::wasm::wasm_objects::{
    ImportedFunctionEntry, NewOrExistingEntry, WasmDispatchTable, WasmDispatchTableForImports, WasmExceptionTag,
    WasmFuncRef, WasmImportData, WasmInstanceObject, WasmInternalFunction, WasmMemoryObject, WasmModuleObject,
    WasmNull, WasmTableObject, WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_opcodes::EXPR_END;
use crate::src::wasm::wasm_result::{Result, WasmError};
use crate::src::wasm::wasm_tier::{DebugState, ExecutionTier, ForDebugging};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::{WasmWrapperCache, WasmWrapperHandle};
use crate::src::wasm::well_known_imports::{WellKnownImport, WellKnownImportsList};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::logging::{cmp_eq_impl_f64, cmp_ne_impl};
#[cfg(feature = "tests")]
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_f64_i32;
#[cfg(feature = "unittests")]
use crate::lib::array::ArrayObjectDirectHandle3;
#[cfg(feature = "unittests")]
use crate::test_::common::value_helper::check_double_eq;

pub type TestExecutionTier = i8;
pub mod test_execution_tier {
    pub const LIFTOFF: i8 = 1;
    pub const TURBOFAN: i8 = 2;
    pub const LIFTOFF_FOR_FUZZING: i8 = 3;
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
        let _cmp = crate::src::base::logging::cmp_eq_impl_3(
            0xDEADBEEF,
            crate::src::base::macros::bit_cast::<i32, u32>($x) & 0xFFFFFFFF,
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_trap32;

macro_rules! check_trap64 {
    ($x:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_usize_2(
            0xDEADBEEFDEADBEEF,
            crate::src::base::macros::bit_cast::<isize, usize>($x) & 0xFFFFFFFFFFFFFFFF,
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_trap64;

macro_rules! check_trap64_2 {
    ($x:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_usize_2(
            0xDEADBEEFDEADBEEF,
            crate::src::base::macros::bit_cast_2::<usize>($x) & 0xFFFFFFFFFFFFFFFF,
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_trap64_2;

macro_rules! check_trap {
    ($x:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_3(
            0xDEADBEEF,
            crate::src::base::macros::bit_cast::<i32, u32>($x) & 0xFFFFFFFF,
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_trap;

macro_rules! check_trap_2 {
    ($x:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_3(
            0xDEADBEEF,
            crate::src::base::macros::bit_cast_2::<u32>($x) & 0xFFFFFFFF,
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_trap_2;

macro_rules! add_code {
    ($vec:expr, $a:expr, $a_2:expr) => {{
        let mut buf: [u8; 2] = [$a, $a_2];
        for __i in 0..size_of::<[u8; 2]>() {
            crate::lib::vector::VectorWasmType::push_back_3($vec, *(&raw mut buf as *mut u8).add(__i));
        }
    }};
    ($vec:expr, $a:expr, $a_2:expr, $a_3:expr) => {{
        let mut buf: [u8; 3] = [$a, $a_2, $a_3];
        for __i in 0..size_of::<[u8; 3]>() {
            crate::lib::vector::VectorWasmType::push_back_3($vec, *(&raw mut buf as *mut u8).add(__i));
        }
    }};
}
pub(crate) use add_code;

/// For tests that must manually import a JSFunction with source code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManuallyImportedJSFunction {
    pub sig: *const Signature<ValueType>,
    pub js_function: DirectHandle<JSFunction>,
}

/// A Wasm module builder. Globals are pre-set, however, memory and code may be
/// progressively added by a test. In turn, we piecemeal update the runtime
/// objects, i.e. {WasmInstanceObject} and {WasmModuleObject}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingModuleBuilder {
    pub module: shared_ptr<WasmModule>,
    pub isolate: *mut Isolate,
    pub enabled_features: WasmEnabledFeatures,
    pub global_offset: u32,
    /// The TestingModuleBuilder only supports one memory currently.
    pub mem0_start: *mut u8,
    pub mem0_size: u32,
    pub execution_tier: TestExecutionTier,
    pub instance_object: DirectHandle<WasmInstanceObject>,
    pub trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    pub native_module: *mut NativeModule,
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
    pub unsafe fn module(this: *const Self) -> *mut WasmModule { (*this).module.get() }

    #[inline]
    pub unsafe fn add_memory_elems<T: Copy>(this: *mut Self, count: u32, address_type: AddressType) -> *mut T {
        Self::add_memory(
            this,
            count.wrapping_mul(size_of::<T>() as u32),
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            address_type,
            optional::<usize>::new_2(),
        );
        Self::raw_mem_start::<T>(this)
    }

    #[inline]
    pub unsafe fn raw_mem_start<T: Copy>(this: *const Self) -> *mut T { (*this).mem0_start as *mut T }

    #[inline]
    pub unsafe fn write_memory<T: Copy>(this: *mut Self, p: *mut T, val: T) {
        write_little_endian_value::<T>(p as usize, val);
    }

    #[inline]
    pub unsafe fn read_memory<T: Copy>(this: *mut Self, p: *mut T) -> T { read_little_endian_value::<T>(p as usize) }

    #[inline]
    pub unsafe fn read_global(this: *const Self, g: *const WasmGlobal) -> WasmValue {
        WasmTrustedInstanceData::get_global_value(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
            (*this).isolate,
            g,
        )
    }

    #[inline]
    pub unsafe fn write_global(this: *const Self, g: *const WasmGlobal, value: WasmValue) {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let storage = WasmTrustedInstanceData::get_global_storage(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
            g,
            &raw const no_gc,
        );
        match (*g).type_.base.kind() {
            ValueKind::I32 => {
                write_unaligned_value::<i32>(storage, WasmValue::to_i32_(&raw const value));
            }
            ValueKind::I64 => {
                write_unaligned_value::<isize>(storage, WasmValue::to_isize(&raw const value));
            }
            ValueKind::F32 => {
                write_unaligned_value::<f32>(storage, WasmValue::to_f32_(&raw const value));
            }
            ValueKind::F64 => {
                write_unaligned_value::<f64>(storage, WasmValue::to(&raw const value));
            }
            ValueKind::S128 => {
                write_unaligned_value_2::<Simd128>(storage, WasmValue::to_simd128(&raw const value));
            }
            _ => {
                unreachable!();
            }
        }
    }

    /// TODO(14034): Allow selecting type finality.
    #[inline]
    pub unsafe fn add_signature(this: *mut Self, sig: *const Signature<ValueType>) -> ModuleTypeIndex {
        let is_final = true;
        WasmModule::add_signature_for_testing(
            (*this).module.arrow(),
            sig,
            NO_SUPER_TYPE,
            is_final,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        TypeCanonicalizer::add_recursive_group_wasm_module(get_type_canonicalizer(), (*this).module.get(), 1);
        let size = VectorTypeDefinition::size(&raw const (*(*this).module.arrow()).types);
        // The {ModuleTypeIndex} can handle more, but users of this class
        // often assume that each generated index fits into a byte, so
        // ensure that here.
        let _cmp = cmp_gt_impl_i32_usize(127, size);
        rt::check!(_cmp, v8_fatal, c"127 > size");
        ModuleTypeIndex { base: TypeIndex { index: size.wrapping_sub(1) as u32 } }
    }

    #[inline]
    pub unsafe fn mem_size(this: *const Self) -> u32 {
        let _cmp = cmp_eq_impl_i32_usize(1, VectorWasmMemory::size(&raw const (*(*this).module.arrow()).memories));
        rt::check!(_cmp, v8_fatal, c"1 == module_->memories.size()");
        (*this).mem0_size
    }

    /// Zero-initialize the memory.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn blank_memory(this: *mut Self) {
        let raw = Self::raw_mem_start_u8(this);
        rt::memset(raw as *mut rt::c_void, 0i32, (*this).mem0_size as usize);
    }

    /// Pseudo-randomly initialize the memory.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn randomize_memory(this: *mut Self, seed: u32) {
        let raw = Self::raw_mem_start_u8(this);
        let end = Self::raw_mem_end(this);
        rt::local!(rng = RandomNumberGenerator::construct());
        RandomNumberGenerator::set_seed(rng, seed as isize);
        RandomNumberGenerator::next_bytes(rng, raw as *mut rt::c_void, rt::ptr_diff(end, raw) as usize);
    }

    #[inline]
    pub unsafe fn set_memory_shared(this: *mut Self) {
        let _cmp = cmp_eq_impl_i32_usize(1, VectorWasmMemory::size(&raw const (*(*this).module.arrow()).memories));
        rt::check!(_cmp, v8_fatal, c"1 == module_->memories.size()");
        // Populate shared_memory_backing_stores before setting is_shared and
        // calling set_raw_memory, since the memory was initially added as non-shared
        // in add_memory.
        let mem_obj = DirectHandle::<WasmMemoryObject>::with_object(
            WasmTrustedInstanceData::memory_object((*this).trusted_instance_data.arrow().arrow().arrow(), 0),
            (*this).isolate,
        );
        let shared_backing_stores =
            DirectHandle::<ProtectedFixedArray>::from_handle(FactoryBase::<Factory>::new_protected_fixed_array::<
                Isolate,
                Heap,
            >(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                1,
            ));
        let managed_backing_store = TrustedManaged::<BackingStore>::from(
            (*this).isolate,
            0,
            CppGCManagedPtr::<BackingStore>::as_shared_ptr_2(
                &mut rt::scoped(WasmMemoryObject::backing_store(mem_obj.arrow().arrow().arrow())).0,
            ),
        );
        TaggedArrayBaseProtectedFixedArray::set_value_protected_fixed_array(
            shared_backing_stores.arrow().arrow().arrow() as *mut TaggedArrayBaseProtectedFixedArray,
            0,
            TaggedSmiUnionTrustedObject::from_tagged::<TrustedManaged<BackingStore>>(managed_backing_store.deref()),
            DEFAULT_MODE,
        );
        WasmTrustedInstanceData::set_shared_memory_backing_stores(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
            shared_backing_stores.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        (*VectorWasmMemory::index(&raw mut (*(*this).module.arrow()).memories, 0)).is_shared =
            StrongAlias::<SharedFlagTag, bool>::from_move(true);
        let size_or_address = BackingStore::byte_length_address(CppGCManagedPtr::<BackingStore>::arrow(
            &mut rt::scoped(WasmMemoryObject::backing_store(mem_obj.arrow().arrow().arrow())).0,
        )) as usize;
        WasmTrustedInstanceData::set_raw_memory(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
            0,
            (*this).mem0_start,
            size_or_address,
        );
    }

    #[inline]
    pub unsafe fn get_function_at(this: *mut Self, index: i32) -> *mut WasmFunction {
        VectorWasmFunction::index(&raw mut (*(*this).module.arrow()).functions, index as usize)
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn instance_object(this: *const Self) -> DirectHandle<WasmInstanceObject> { (*this).instance_object }

    #[inline]
    pub unsafe fn trusted_instance_data(this: *const Self) -> DirectHandle<WasmTrustedInstanceData> {
        (*this).trusted_instance_data
    }

    #[inline]
    pub unsafe fn get_function_code(this: *const Self, index: u32) -> *mut WasmCode {
        NativeModule::get_code((*this).native_module, index)
    }

    #[inline]
    pub unsafe fn set_debug_state(this: *mut Self) {
        NativeModule::set_debug_state((*this).native_module, DebugState::Debugging);
        (*this).execution_tier = test_execution_tier::LIFTOFF;
    }

    #[inline]
    pub unsafe fn switch_to_debug(this: *mut Self) {
        Self::set_debug_state(this);
        rt::object!(ref_scope = WasmCodeRefScope::construct());
        NativeModule::remove_compiled_code((*this).native_module, RemoveFilter::RemoveNonDebugCode);
    }

    #[inline]
    pub unsafe fn test_execution_tier(this: *const Self) -> TestExecutionTier { (*this).execution_tier }

    #[inline]
    pub unsafe fn execution_tier(this: *const Self) -> ExecutionTier {
        match (*this).execution_tier {
            test_execution_tier::TURBOFAN => ExecutionTier::Turbofan,
            test_execution_tier::LIFTOFF => ExecutionTier::Liftoff,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn set_max_steps(this: *mut Self, n: i32) { (*this).max_steps = n; }

    #[inline]
    pub unsafe fn max_steps_ptr(this: *mut Self) -> *mut i32 { &raw mut (*this).max_steps }
}

pub trait AddMemoryElems<T>: Sized {
    unsafe fn add_memory_elems(this: *mut TestingModuleBuilder, count: u32, address_type: AddressType) -> *mut T;
}

impl AddMemoryElems<f64> for TestingModuleBuilder {
    #[inline(always)]
    unsafe fn add_memory_elems(this: *mut Self, count: u32, address_type: AddressType) -> *mut f64 {
        TestingModuleBuilder::add_memory_elems::<f64>(this, count, address_type)
    }
}

impl AddMemoryElems<f32> for TestingModuleBuilder {
    #[inline(always)]
    unsafe fn add_memory_elems(this: *mut Self, count: u32, address_type: AddressType) -> *mut f32 {
        TestingModuleBuilder::add_memory_elems::<f32>(this, count, address_type)
    }
}

impl AddMemoryElems<i32> for TestingModuleBuilder {
    #[inline(always)]
    unsafe fn add_memory_elems(this: *mut Self, count: u32, address_type: AddressType) -> *mut i32 {
        TestingModuleBuilder::add_memory_elems::<i32>(this, count, address_type)
    }
}

impl AddMemoryElems<isize> for TestingModuleBuilder {
    #[inline(always)]
    unsafe fn add_memory_elems(this: *mut Self, count: u32, address_type: AddressType) -> *mut isize {
        TestingModuleBuilder::add_memory_elems::<isize>(this, count, address_type)
    }
}

impl AddMemoryElems<i16> for TestingModuleBuilder {
    #[inline(always)]
    unsafe fn add_memory_elems(this: *mut Self, count: u32, address_type: AddressType) -> *mut i16 {
        TestingModuleBuilder::add_memory_elems::<i16>(this, count, address_type)
    }
}

impl AddMemoryElems<i8> for TestingModuleBuilder {
    #[inline(always)]
    unsafe fn add_memory_elems(this: *mut Self, count: u32, address_type: AddressType) -> *mut i8 {
        TestingModuleBuilder::add_memory_elems::<i8>(this, count, address_type)
    }
}

impl AddMemoryElems<u32> for TestingModuleBuilder {
    #[inline(always)]
    unsafe fn add_memory_elems(this: *mut Self, count: u32, address_type: AddressType) -> *mut u32 {
        TestingModuleBuilder::add_memory_elems::<u32>(this, count, address_type)
    }
}

impl AddMemoryElems<usize> for TestingModuleBuilder {
    #[inline(always)]
    unsafe fn add_memory_elems(this: *mut Self, count: u32, address_type: AddressType) -> *mut usize {
        TestingModuleBuilder::add_memory_elems::<usize>(this, count, address_type)
    }
}

impl AddMemoryElems<u16> for TestingModuleBuilder {
    #[inline(always)]
    unsafe fn add_memory_elems(this: *mut Self, count: u32, address_type: AddressType) -> *mut u16 {
        TestingModuleBuilder::add_memory_elems::<u16>(this, count, address_type)
    }
}

impl AddMemoryElems<Simd128> for TestingModuleBuilder {
    #[inline(always)]
    unsafe fn add_memory_elems(this: *mut Self, count: u32, address_type: AddressType) -> *mut Simd128 {
        TestingModuleBuilder::add_memory_elems::<Simd128>(this, count, address_type)
    }
}

#[cfg(feature = "unittests")]
impl AddMemoryElems<u8> for TestingModuleBuilder {
    #[inline(always)]
    unsafe fn add_memory_elems(this: *mut Self, count: u32, address_type: AddressType) -> *mut u8 {
        TestingModuleBuilder::add_memory_elems_u8(this, count, address_type)
    }
}

/// A helper for compiling wasm functions for testing.
/// It contains the internal state for compilation (i.e. TurboFan graph).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionCompiler {
    pub zone: *mut Zone,
    pub builder: *mut TestingModuleBuilder,
    pub function: *mut WasmFunction,
    pub local_decls: LocalDeclEncoder,
}

impl WasmFunctionCompiler {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { TestingModuleBuilder::isolate((*this).builder) }

    #[inline]
    pub unsafe fn function_index(this: *mut Self) -> u32 { (*(*this).function).func_index }

    #[inline]
    pub unsafe fn sig_index(this: *mut Self) -> ModuleTypeIndex { (*(*this).function).sig_index }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn build(this: *mut Self, bytes: initializer_list<u8>) {
        Self::build_vector(this, vector_of_initializer_list::<u8>(bytes));
    }

    #[inline]
    pub unsafe fn allocate_locals(this: *mut Self, count: u32, type_: ValueType) -> u8 {
        let index = LocalDeclEncoder::add_locals(&raw mut (*this).local_decls, count, type_);
        let result = index as u8;
        result
    }

    #[inline]
    pub unsafe fn allocate_local(this: *mut Self, type_: ValueType) -> u8 { Self::allocate_locals(this, 1, type_) }

    #[inline]
    pub unsafe fn set_sig_index(this: *mut Self, sig_index: ModuleTypeIndex) {
        (*(*this).function).sig_index = sig_index;
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone }
}

/// A helper class to build a module around Wasm bytecode, generate machine
/// code, and run that code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunnerBase {
    pub code_ref_scope: WasmCodeRefScope,
    pub jsfuncs: OptionalJSFunction,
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
    pub unsafe fn destroy(this: *mut Self) {
        VectorWasmFunctionCompiler::destroy_12(&raw mut (*this).functions);
        TestingModuleBuilder::destroy(&raw mut (*this).builder);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        OptionalJSFunction::destroy(&raw mut (*this).jsfuncs);
        WasmCodeRefScope::destroy(&raw mut (*this).code_ref_scope);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        maybe_import: *mut ManuallyImportedJSFunction,
        execution_tier: TestExecutionTier,
        num_params: i32,
        isolate: *mut Isolate,
    ) {
        WasmCodeRefScope::construct(&raw mut (*this).code_ref_scope);
        (*this).jsfuncs = OptionalJSFunction::new();
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WasmRunnerBase".as_ptr());
        (*this).handle_scope = HandleScope::new(isolate);
        TestingModuleBuilder::construct(
            &raw mut (*this).builder,
            &raw mut (*this).zone,
            maybe_import,
            execution_tier,
            isolate,
        );
        (*this).functions = VectorWasmFunctionCompiler::new();
        (*this).compiled = false;
        (*this).possible_nondeterminism = false;
        (*this).main_fn_index = 0;
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { HandleScope::isolate(&raw const (*this).handle_scope) }

    /// Builds a graph from the given Wasm code and generates the machine
    /// code and call wrapper for that graph. This method must not be called
    /// more than once.
    #[inline]
    pub unsafe fn build_str(this: *mut Self, start: *const u8, end: *const u8) {
        Self::build_vector(
            this,
            vector_of_with_size::<*const u8, ConstVector<u8>>(start, rt::ptr_diff(end, start) as usize),
        );
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn build(this: *mut Self, bytes: initializer_list<u8>) {
        Self::build_vector(this, vector_of_initializer_list::<u8>(bytes));
    }

    #[inline]
    pub unsafe fn build_vector(this: *mut Self, bytes: ConstVector<u8>) {
        check!(!(*this).compiled, c"!compiled_");
        (*this).compiled = true;
        WasmFunctionCompiler::build_vector(
            (*VectorWasmFunctionCompiler::index(&raw mut (*this).functions, 0)).arrow(),
            bytes,
        );
    }

    /// Resets the state for building the next function.
    /// The main function called will always be the first function.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_function_3<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy, ParamTypes2: Copy>(
        this: *mut Self,
        name: *const i8,
    ) -> *mut WasmFunctionCompiler
    where
        Self: CreateSig_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
    {
        Self::new_function_function_sig(
            this,
            <Self as CreateSig_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>>::create_sig(this),
            name,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_function_str<ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy>(
        this: *mut Self,
        name: *const i8,
    ) -> *mut WasmFunctionCompiler
    where
        Self: CreateSig_3<ReturnType, ParamTypes0, ParamTypes2>,
    {
        Self::new_function_function_sig(
            this,
            <Self as CreateSig_3<ReturnType, ParamTypes0, ParamTypes2>>::create_sig(this),
            name,
        )
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn new_function_2<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy>(
        this: *mut Self,
        name: *const i8,
    ) -> *mut WasmFunctionCompiler
    where
        Self: CreateSig_2<ReturnType, ParamTypes0, ParamTypes1>,
    {
        Self::new_function_function_sig(
            this,
            <Self as CreateSig_2<ReturnType, ParamTypes0, ParamTypes1>>::create_sig(this),
            name,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_function_str_2<ReturnType: Copy, ParamTypes0: Copy>(
        this: *mut Self,
        name: *const i8,
    ) -> *mut WasmFunctionCompiler
    where
        Self: CreateSig<ReturnType, ParamTypes0>,
    {
        Self::new_function_function_sig(this, <Self as CreateSig<ReturnType, ParamTypes0>>::create_sig(this), name)
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn new_function<ReturnType: Copy>(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler
    where
        Self: CreateSig_4<ReturnType>,
    {
        Self::new_function_function_sig(this, <Self as CreateSig_4<ReturnType>>::create_sig(this), name)
    }

    /// Resets the state for building the next function.
    /// The main function called will be the last generated function.
    /// Returns the index of the previously built function.
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn new_function_function_sig(
        this: *mut Self,
        sig: *const Signature<ValueType>,
        name: *const i8,
    ) -> *mut WasmFunctionCompiler {
        let p = rt::operator_new(size_of::<WasmFunctionCompiler>()) as *mut WasmFunctionCompiler;
        WasmFunctionCompiler::construct(p, &raw mut (*this).zone, sig, &raw mut (*this).builder, name);
        VectorWasmFunctionCompiler::emplace_back_17::<WasmFunctionCompiler, default_delete<WasmFunctionCompiler>, (), ()>(
            &raw mut (*this).functions,
            &mut { p },
        );
        let sig_index = TestingModuleBuilder::add_signature(Self::builder(this), sig);
        WasmFunctionCompiler::set_sig_index(
            (*VectorWasmFunctionCompiler::back(&raw mut (*this).functions)).arrow(),
            sig_index,
        );
        (*VectorWasmFunctionCompiler::back(&raw mut (*this).functions)).deref()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allocate_local(this: *mut Self, type_: ValueType) -> u8 {
        WasmFunctionCompiler::allocate_local(
            (*VectorWasmFunctionCompiler::index(&raw mut (*this).functions, 0)).arrow(),
            type_,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn allocate_locals(this: *mut Self, count: u32, type_: ValueType) -> u8 {
        WasmFunctionCompiler::allocate_locals(
            (*VectorWasmFunctionCompiler::index(&raw mut (*this).functions, 0)).arrow(),
            count,
            type_,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn function_index(this: *mut Self) -> u32 {
        WasmFunctionCompiler::function_index(
            (*VectorWasmFunctionCompiler::index(&raw mut (*this).functions, 0)).arrow(),
        )
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn function(this: *mut Self) -> *mut WasmFunction {
        (*(*VectorWasmFunctionCompiler::index(&raw mut (*this).functions, 0)).arrow()).function
    }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut TestingModuleBuilder { &raw mut (*this).builder }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone }

    #[inline]
    pub unsafe fn switch_to_debug(this: *mut Self) { TestingModuleBuilder::switch_to_debug(&raw mut (*this).builder); }

    #[inline]
    pub unsafe fn canonicalize_sig(sig: *const Signature<ValueType>) -> *const CanonicalSig {
        // TODO(clemensb): Make this a single function call.
        let sig_id = TypeCanonicalizer::add_recursive_group(get_type_canonicalizer(), sig);
        TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), sig_id)
    }

    /// TODO(clemensb): Remove, use {call_via_js} directly.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn check_call_apply_via_js(
        this: *mut Self,
        expected: f64,
        function_index: u32,
        args: ConstVector<DirectHandle<Object>>,
    ) {
        let retval = Self::call_via_js(this, function_index, args);
        if retval.is_null() {
            let _cmp = cmp_eq_impl_f64(expected, 3735928559.0);
            rt::check!(_cmp, v8_fatal, c"expected == static_cast<double>(0xDEADBEEF)");
        } else {
            let result = retval.to_handle_checked();
            if is_smi_object(result.deref_object()) {
                let _cmp = cmp_eq_impl_f64_i32(expected, Smi::to_int(result.deref_object()));
                rt::check!(_cmp, v8_fatal, c"expected == Smi::ToInt(*result)");
            } else {
                check!(is_heap_number(result.deref_object()), c"IsHeapNumber(*result)");
                check_double_eq!(
                    expected,
                    HeapNumber::value(
                        cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(result.deref_object()).arrow()
                    ),
                    c"DoubleWrapper(expected) == DoubleWrapper(Cast<HeapNumber>(*result)->value())"
                );
            }
        }
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn call_via_js(
        this: *mut Self,
        function_index: u32,
        parameters: ConstVector<DirectHandle<Object>>,
    ) -> MaybeDirectHandle<Object> {
        // Save the original context, because c_entry (for runtime calls) will
        // reset / invalidate it when returning.
        rt::object!(save_context = SaveContext::construct(Self::isolate(this)));
        if !OptionalStorageBaseJSFunctionDirectHandleVector::has_value_2(
            &raw const (*this).jsfuncs.base.base.base.base.base,
        ) {
            OptionalJSFunction::emplace_isolate_ptr(&raw mut (*this).jsfuncs, &mut Self::isolate(this));
        }
        if DirectHandleVector::<JSFunction>::size(OptionalJSFunction::arrow_mut_2(&raw mut (*this).jsfuncs))
            <= function_index as usize
        {
            DirectHandleVector::<JSFunction>::resize(
                OptionalJSFunction::arrow_mut_2(&raw mut (*this).jsfuncs),
                function_index.wrapping_add(1) as usize,
            );
        }
        if (*DirectHandleVector::<JSFunction>::index(
            OptionalJSFunction::deref_mut(&raw mut (*this).jsfuncs),
            function_index as usize,
        ))
        .is_null()
        {
            *DirectHandleVector::<JSFunction>::index(
                OptionalJSFunction::deref_mut(&raw mut (*this).jsfuncs),
                function_index as usize,
            ) = TestingModuleBuilder::wrap_code(&raw mut (*this).builder, function_index);
        }
        let jsfunc = *DirectHandleVector::<JSFunction>::index(
            OptionalJSFunction::deref_mut(&raw mut (*this).jsfuncs),
            function_index as usize,
        );
        let global = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(
                Context::global_object(Isolate::context(Self::isolate(this)).arrow()).base.base,
            ),
            Self::isolate(this),
        );
        Execution::try_call(
            Self::isolate(this),
            DirectHandle::<Object>::from_direct_handle_js_function(jsfunc),
            global,
            parameters,
            MessageHandling::Report,
            std::ptr::null_mut::<MaybeDirectHandle<Object>>(),
        )
    }
}

pub trait CreateSig_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>: Sized {
    unsafe fn create_sig(this: *mut WasmRunnerBase) -> *mut Signature<ValueType>;
}

pub trait CreateSig_3<ReturnType, ParamTypes0, ParamTypes2>: Sized {
    unsafe fn create_sig(this: *mut WasmRunnerBase) -> *mut Signature<ValueType>;
}

pub trait CreateSig_2<ReturnType, ParamTypes0, ParamTypes1>: Sized {
    unsafe fn create_sig(this: *mut WasmRunnerBase) -> *mut Signature<ValueType>;
}

pub trait CreateSig<ReturnType, ParamTypes0>: Sized {
    unsafe fn create_sig(this: *mut WasmRunnerBase) -> *mut Signature<ValueType>;
}

pub trait CreateSig_4<ReturnType>: Sized {
    unsafe fn create_sig(this: *mut WasmRunnerBase) -> *mut Signature<ValueType>;
}

#[cfg(feature = "unittests")]
impl CreateSig_5<f64, f64, f64, f64> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f64_f64_f64(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_3<f64, f64, i32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f64_f64_i32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<f64, f64, f64> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f64_f64(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<f64, f64> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f64_f64_2(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<f64, f32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f32_f64(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_5<f64, i32, isize, f32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i32_f64(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<f64, isize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_isize_f64(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<f64, usize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_usize_f64(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_4<f64> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f64(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_5<f32, f32, f32, f32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f32_f32_f32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_3<f32, f32, i32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f32_f32_i32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<f32, f32, f32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f32_f32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<f32, f32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f32_f32_2(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<f32, i32, i32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i32_f32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<f32, isize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_isize_f32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<f32, usize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_usize_f32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_4<f32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_3<i32, f64, f64> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f64_i32_f64(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<i32, f64, f64> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> {
        WasmRunnerBase::create_sig_f64_i32_f64_2(this)
    }
}

#[cfg(feature = "unittests")]
impl CreateSig<i32, f64> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f64_i32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_3<i32, f32, f32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f32_i32_f32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<i32, f32, f32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> {
        WasmRunnerBase::create_sig_f32_i32_f32_2(this)
    }
}

#[cfg(feature = "unittests")]
impl CreateSig<i32, f32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f32_i32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_5<i32, i32, i32, i32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i32_i32_i32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_3<i32, i32, i32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> {
        WasmRunnerBase::create_sig_i32_i32_i32_2(this)
    }
}

#[cfg(feature = "unittests")]
impl CreateSig_3<i32, i32, isize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> {
        WasmRunnerBase::create_sig_i32_i32_i32_3(this)
    }
}

#[cfg(feature = "tests")]
impl CreateSig_2<i32, i32, i32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> {
        WasmRunnerBase::create_sig_i32_i32_i32_4(this)
    }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<i32, i32, isize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> {
        WasmRunnerBase::create_sig_i32_i32_isize(this)
    }
}

#[cfg(feature = "unittests")]
impl CreateSig<i32, i32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i32_i32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<i32, isize, isize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> {
        WasmRunnerBase::create_sig_isize_i32_isize(this)
    }
}

#[cfg(feature = "unittests")]
impl CreateSig<i32, isize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_isize_i32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<i32, i16, i32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i16_i32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<i32, i16, i16> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i16_i16(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<i32, i16> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i16(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<i32, i8, i16> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i8_i16(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_3<i32, i8, i32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i8_i8_i32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<i32, i8, i8> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i8_i8(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<i32, i8> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i8_2(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<i32, u8, u8> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_u8_u8(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<i32, u8, u16> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_u8_u16(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<i32, u32, u32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_u32_i32_u32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<i32, u32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_u32_i32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<i32, u16, u32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_u16_u32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<i32, u16, u16> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_u16_u16(this) }
}

#[cfg(feature = "tests")]
impl CreateSig_4<i32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<isize, f64> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f64_isize(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<isize, f32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f32_isize(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_3<isize, i32, i32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> {
        WasmRunnerBase::create_sig_i32_isize_i32(this)
    }
}

#[cfg(feature = "unittests")]
impl CreateSig<isize, i32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i32_isize(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_5<isize, isize, isize, isize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> {
        WasmRunnerBase::create_sig_isize_isize_isize_2(this)
    }
}

#[cfg(feature = "unittests")]
impl CreateSig_3<isize, isize, isize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> {
        WasmRunnerBase::create_sig_isize_isize_isize_3(this)
    }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<isize, isize, isize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> {
        WasmRunnerBase::create_sig_isize_isize_isize_4(this)
    }
}

#[cfg(feature = "unittests")]
impl CreateSig<isize, isize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_isize_isize(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<isize, u32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_u32_isize(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<isize, usize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_usize_isize(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_4<isize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_isize(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_4<i8> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i8(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<u32, f64> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f64_u32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<u32, f32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f32_u32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<u32, i32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i32_u32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_3<u32, u32, u32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_u32_u32_u32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<u32, u32, u32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> {
        WasmRunnerBase::create_sig_u32_u32_u32_2(this)
    }
}

#[cfg(feature = "unittests")]
impl CreateSig<u32, u32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_u32_u32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<u32, usize, usize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> {
        WasmRunnerBase::create_sig_usize_u32_usize(this)
    }
}

#[cfg(feature = "unittests")]
impl CreateSig<u32, usize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_usize_u32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_4<u32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_u32(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<usize, f64> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f64_usize(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<usize, f32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_f32_usize(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<usize, i32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i32_usize(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<usize, isize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_isize_usize(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_2<usize, usize, usize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> {
        WasmRunnerBase::create_sig_usize_usize_usize(this)
    }
}

#[cfg(feature = "unittests")]
impl CreateSig<usize, usize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_usize_usize(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_4<usize> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_usize(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig<(), i32> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_i32_void(this) }
}

#[cfg(feature = "unittests")]
impl CreateSig_4<()> for WasmRunnerBase {
    #[inline(always)]
    unsafe fn create_sig(this: *mut Self) -> *mut Signature<ValueType> { WasmRunnerBase::create_sig_void(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2> {
    pub base: WasmRunnerBase,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0, ParamTypes1, ParamTypes2)>,
}

pub type CommonWasmRunnerF64F64F64 = CommonWasmRunner_5<f64, f64, f64, f64>;

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy, ParamTypes2: Copy>
    CommonWasmRunner_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmRunnerBase::destroy(this as *mut WasmRunnerBase); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) where
        WasmRunnerBase: CreateSig_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
    {
        WasmRunnerBase::construct(this as *mut WasmRunnerBase, maybe_import, execution_tier, 4, isolate);
        let main_fn = WasmRunnerBase::new_function_3::<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>(
            this as *mut WasmRunnerBase,
            main_fn_name,
        );
        // Non-zero if there is an import.
        (*this).base.main_fn_index = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_4<ReturnType, ParamTypes0, ParamTypes2> {
    pub base: WasmRunnerBase,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0, ParamTypes2)>,
}

pub type CommonWasmRunnerF64I32 = CommonWasmRunner_4<f64, f64, i32>;

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy> CommonWasmRunner_4<ReturnType, ParamTypes0, ParamTypes2> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmRunnerBase::destroy(this as *mut WasmRunnerBase); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) where
        WasmRunnerBase: CreateSig_3<ReturnType, ParamTypes0, ParamTypes2>,
    {
        WasmRunnerBase::construct(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn = WasmRunnerBase::new_function_str::<ReturnType, ParamTypes0, ParamTypes2>(
            this as *mut WasmRunnerBase,
            main_fn_name,
        );
        // Non-zero if there is an import.
        (*this).base.main_fn_index = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param(this: *mut Self, t: i32) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            factory as *mut FactoryBase<Factory>,
            t,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_2<ReturnType, ParamTypes0, ParamTypes1> {
    pub base: WasmRunnerBase,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0, ParamTypes1)>,
}

pub type CommonWasmRunnerF64F64 = CommonWasmRunner_2<f64, f64, f64>;

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy> CommonWasmRunner_2<ReturnType, ParamTypes0, ParamTypes1> {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmRunnerBase::destroy(this as *mut WasmRunnerBase); }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) where
        WasmRunnerBase: CreateSig_2<ReturnType, ParamTypes0, ParamTypes1>,
    {
        WasmRunnerBase::construct(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::new_function_2::<ReturnType, ParamTypes0, ParamTypes1>(
            this as *mut WasmRunnerBase,
            main_fn_name,
        );
        // Non-zero if there is an import.
        (*this).base.main_fn_index = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_i32(this: *mut Self, t: i32) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            factory as *mut FactoryBase<Factory>,
            t,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner<ReturnType, ParamTypes0> {
    pub base: WasmRunnerBase,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0)>,
}

impl<ReturnType: Copy, ParamTypes0: Copy> CommonWasmRunner<ReturnType, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmRunnerBase::destroy(this as *mut WasmRunnerBase); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) where
        WasmRunnerBase: CreateSig<ReturnType, ParamTypes0>,
    {
        WasmRunnerBase::construct(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn =
            WasmRunnerBase::new_function_str_2::<ReturnType, ParamTypes0>(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

pub type CommonWasmRunnerI32F64 = CommonWasmRunner_5<f64, i32, isize, f32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_3<ReturnType> {
    pub base: WasmRunnerBase,
    pub _of: std::marker::PhantomData<ReturnType>,
}

impl<ReturnType: Copy> CommonWasmRunner_3<ReturnType> {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmRunnerBase::destroy(this as *mut WasmRunnerBase); }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) where
        WasmRunnerBase: CreateSig_4<ReturnType>,
    {
        WasmRunnerBase::construct(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn = WasmRunnerBase::new_function::<ReturnType>(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

pub type CommonWasmRunnerF32F32F32 = CommonWasmRunner_5<f32, f32, f32, f32>;

pub type CommonWasmRunnerF32I32 = CommonWasmRunner_4<f32, f32, i32>;

pub type CommonWasmRunnerF32F32 = CommonWasmRunner_2<f32, f32, f32>;

pub type CommonWasmRunnerI32F32 = CommonWasmRunner_2<f32, i32, i32>;

pub type CommonWasmRunnerF64F64I32 = CommonWasmRunner_4<i32, f64, f64>;

pub type CommonWasmRunnerF64I32_2 = CommonWasmRunner_2<i32, f64, f64>;

pub type CommonWasmRunnerF32F32I32 = CommonWasmRunner_4<i32, f32, f32>;

pub type CommonWasmRunnerF32I32_2 = CommonWasmRunner_2<i32, f32, f32>;

pub type CommonWasmRunnerI32I32I32 = CommonWasmRunner_5<i32, i32, i32, i32>;

pub type CommonWasmRunnerI32I32I32_2 = CommonWasmRunner_4<i32, i32, i32>;

pub type CommonWasmRunnerI32I32Isize = CommonWasmRunner_4<i32, i32, isize>;

pub type CommonWasmRunnerI32I32 = CommonWasmRunner_2<i32, i32, i32>;

pub type CommonWasmRunnerI32I32_2 = CommonWasmRunner_2<i32, i32, isize>;

pub type CommonWasmRunnerIsizeI32 = CommonWasmRunner_2<i32, isize, isize>;

pub type CommonWasmRunnerI16I32 = CommonWasmRunner_2<i32, i16, i32>;

pub type CommonWasmRunnerI16I16 = CommonWasmRunner_2<i32, i16, i16>;

pub type CommonWasmRunnerI8I16 = CommonWasmRunner_2<i32, i8, i16>;

pub type CommonWasmRunnerI8I8I32 = CommonWasmRunner_4<i32, i8, i32>;

pub type CommonWasmRunnerI8I8 = CommonWasmRunner_2<i32, i8, i8>;

pub type CommonWasmRunnerU8U8 = CommonWasmRunner_2<i32, u8, u8>;

pub type CommonWasmRunnerU8U16 = CommonWasmRunner_2<i32, u8, u16>;

pub type CommonWasmRunnerU32I32 = CommonWasmRunner_2<i32, u32, u32>;

pub type CommonWasmRunnerU16U32 = CommonWasmRunner_2<i32, u16, u32>;

pub type CommonWasmRunnerU16U16 = CommonWasmRunner_2<i32, u16, u16>;

pub type CommonWasmRunnerI32Isize = CommonWasmRunner_4<isize, i32, i32>;

pub type CommonWasmRunnerIsizeIsizeIsize = CommonWasmRunner_5<isize, isize, isize, isize>;

pub type CommonWasmRunnerIsizeIsizeIsize_2 = CommonWasmRunner_4<isize, isize, isize>;

pub type CommonWasmRunnerIsizeIsize = CommonWasmRunner_2<isize, isize, isize>;

pub type CommonWasmRunnerU32U32U32 = CommonWasmRunner_4<u32, u32, u32>;

pub type CommonWasmRunnerU32U32 = CommonWasmRunner_2<u32, u32, u32>;

pub type CommonWasmRunnerUsizeU32 = CommonWasmRunner_2<u32, usize, usize>;

pub type CommonWasmRunnerUsizeUsize = CommonWasmRunner_2<usize, usize, usize>;

impl<ReturnType: Copy, ParamTypes2: Copy> CommonWasmRunner_4<ReturnType, f64, ParamTypes2> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_f64(this: *mut Self, t: f64) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            t,
        ))
    }
}

impl<ReturnType: Copy> CommonWasmRunner_2<ReturnType, f64, f64> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_f64(this: *mut Self, t: f64) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            t,
        ))
    }
}

impl<ReturnType: Copy> CommonWasmRunner<ReturnType, f64> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param(this: *mut Self, t: f64) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            t,
        ))
    }
}

impl<ReturnType: Copy> CommonWasmRunner<ReturnType, isize> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_isize(this: *mut Self, t: isize) -> DirectHandle<Object> {
        DirectHandle::<Object>::from_handle_bigint(BigInt::from_int64::<Isolate, Factory>(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            AllocationType::Young,
        ))
    }
}

impl<ReturnType: Copy> CommonWasmRunner<ReturnType, usize> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_usize(this: *mut Self, t: usize) -> DirectHandle<Object> {
        DirectHandle::<Object>::from_handle_bigint(BigInt::from_uint64::<Isolate, Factory>(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            AllocationType::Young,
        ))
    }
}

impl<ReturnType: Copy, ParamTypes2: Copy> CommonWasmRunner_4<ReturnType, f32, ParamTypes2> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_f32(this: *mut Self, t: f32) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            t as f64,
        ))
    }
}

impl<ReturnType: Copy> CommonWasmRunner_2<ReturnType, f32, f32> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_f32(this: *mut Self, t: f32) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            t as f64,
        ))
    }
}

impl<ReturnType: Copy> CommonWasmRunner<ReturnType, f32> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_f32(this: *mut Self, t: f32) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            t as f64,
        ))
    }
}

impl<ReturnType: Copy> CommonWasmRunner_4<ReturnType, ReturnType, isize> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_isize(this: *mut Self, t: isize) -> DirectHandle<Object> {
        DirectHandle::<Object>::from_handle_bigint(BigInt::from_int64::<Isolate, Factory>(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            AllocationType::Young,
        ))
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy> CommonWasmRunner_2<ReturnType, ParamTypes0, isize> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param(this: *mut Self, t: isize) -> DirectHandle<Object> {
        DirectHandle::<Object>::from_handle_bigint(BigInt::from_int64::<Isolate, Factory>(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            AllocationType::Young,
        ))
    }
}

impl<ReturnType: Copy> CommonWasmRunner<ReturnType, i32> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_i32(this: *mut Self, t: i32) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            factory as *mut FactoryBase<Factory>,
            t,
        ))
    }
}

impl<ParamTypes0: Copy, ParamTypes1: Copy> CommonWasmRunner_2<i32, ParamTypes0, ParamTypes1> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_i16(this: *mut Self, t: i16) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            factory as *mut FactoryBase<Factory>,
            t as i32,
        ))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_u16(this: *mut Self, t: u16) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
            Isolate,
            { AllocationType::Young as u8 },
        >(factory as *mut FactoryBase<Factory>, t as u32))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(this: *mut Self, p: ParamTypes0, p_2: ParamTypes1) -> i32
    where
        Self: MakeParam_2<ParamTypes0> + MakeParam_2<ParamTypes1>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs = ArrayObjectDirectHandle2 {
            __elems: [
                <Self as MakeParam_2<ParamTypes0>>::make_param(this, p),
                <Self as MakeParam_2<ParamTypes1>>::make_param(this, p_2),
            ],
        };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<ArrayObjectDirectHandle2, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl<ParamTypes1: Copy> CommonWasmRunner_2<i32, i8, ParamTypes1> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_i8(this: *mut Self, t: i8) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            factory as *mut FactoryBase<Factory>,
            t as i32,
        ))
    }
}

impl<ParamTypes1: Copy> CommonWasmRunner_2<i32, u8, ParamTypes1> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_u8(this: *mut Self, t: u8) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
            Isolate,
            { AllocationType::Young as u8 },
        >(factory as *mut FactoryBase<Factory>, t as u32))
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy> CommonWasmRunner_2<ReturnType, ParamTypes0, u32> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_u32(this: *mut Self, t: u32) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
            Isolate,
            { AllocationType::Young as u8 },
        >(factory as *mut FactoryBase<Factory>, t))
    }
}

impl<ReturnType: Copy> CommonWasmRunner<ReturnType, u32> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_u32(this: *mut Self, t: u32) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
            Isolate,
            { AllocationType::Young as u8 },
        >(factory as *mut FactoryBase<Factory>, t))
    }
}

impl<ReturnType: Copy> CommonWasmRunner_2<ReturnType, usize, usize> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_param_usize(this: *mut Self, t: usize) -> DirectHandle<Object> {
        DirectHandle::<Object>::from_handle_bigint(BigInt::from_uint64::<Isolate, Factory>(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            AllocationType::Young,
        ))
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner<f64, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_2(this: *mut Self, p: ParamTypes0) -> f64
    where
        Self: MakeParam<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            ArrayObjectDirectHandle1 { __elems: [<Self as MakeParam<ParamTypes0>>::make_param(this, p)] };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<ArrayObjectDirectHandle1, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner_2<f32, ParamTypes0, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_2(this: *mut Self, p: ParamTypes0, p_2: ParamTypes0) -> f32
    where
        Self: MakeParam_2<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs = ArrayObjectDirectHandle2 {
            __elems: [
                <Self as MakeParam_2<ParamTypes0>>::make_param(this, p),
                <Self as MakeParam_2<ParamTypes0>>::make_param(this, p_2),
            ],
        };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<ArrayObjectDirectHandle2, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner<f32, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_3(this: *mut Self, p: ParamTypes0) -> f32
    where
        Self: MakeParam<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            ArrayObjectDirectHandle1 { __elems: [<Self as MakeParam<ParamTypes0>>::make_param(this, p)] };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<ArrayObjectDirectHandle1, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl<ParamTypes0: Copy, ParamTypes2: Copy> CommonWasmRunner_4<i32, ParamTypes0, ParamTypes2> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(this: *mut Self, p: ParamTypes0, p_2: ParamTypes0, p_3: ParamTypes2) -> i32
    where
        Self: MakeParam_3<ParamTypes0> + MakeParam_3<ParamTypes2>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs = ArrayObjectDirectHandle3 {
            __elems: [
                <Self as MakeParam_3<ParamTypes0>>::make_param(this, p),
                <Self as MakeParam_3<ParamTypes0>>::make_param(this, p_2),
                <Self as MakeParam_3<ParamTypes2>>::make_param(this, p_3),
            ],
        };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of::<ArrayObjectDirectHandle3, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner<i32, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(this: *mut Self, p: ParamTypes0) -> i32
    where
        Self: MakeParam<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            ArrayObjectDirectHandle1 { __elems: [<Self as MakeParam<ParamTypes0>>::make_param(this, p)] };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<ArrayObjectDirectHandle1, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner<isize, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_4(this: *mut Self, p: ParamTypes0) -> isize
    where
        Self: MakeParam<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            ArrayObjectDirectHandle1 { __elems: [<Self as MakeParam<ParamTypes0>>::make_param(this, p)] };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<ArrayObjectDirectHandle1, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        BigInt::as_int64(
            cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(result.deref_object()).arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner_4<isize, ParamTypes0, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_2(this: *mut Self, p: ParamTypes0, p_2: ParamTypes0, p_3: ParamTypes0) -> isize
    where
        Self: MakeParam_3<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs = ArrayObjectDirectHandle3 {
            __elems: [
                <Self as MakeParam_3<ParamTypes0>>::make_param(this, p),
                <Self as MakeParam_3<ParamTypes0>>::make_param(this, p_2),
                <Self as MakeParam_3<ParamTypes0>>::make_param(this, p_3),
            ],
        };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of::<ArrayObjectDirectHandle3, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        BigInt::as_int64(
            cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(result.deref_object()).arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner<u32, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_5(this: *mut Self, p: ParamTypes0) -> u32
    where
        Self: MakeParam<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            ArrayObjectDirectHandle1 { __elems: [<Self as MakeParam<ParamTypes0>>::make_param(this, p)] };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<ArrayObjectDirectHandle1, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 3735928559;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner_2<u32, ParamTypes0, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_3(this: *mut Self, p: ParamTypes0, p_2: ParamTypes0) -> u32
    where
        Self: MakeParam_2<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs = ArrayObjectDirectHandle2 {
            __elems: [
                <Self as MakeParam_2<ParamTypes0>>::make_param(this, p),
                <Self as MakeParam_2<ParamTypes0>>::make_param(this, p_2),
            ],
        };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<ArrayObjectDirectHandle2, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 3735928559;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }
}

impl<ParamTypes0: Copy> CommonWasmRunner<usize, ParamTypes0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_6(this: *mut Self, p: ParamTypes0) -> usize
    where
        Self: MakeParam<ParamTypes0>,
    {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            ArrayObjectDirectHandle1 { __elems: [<Self as MakeParam<ParamTypes0>>::make_param(this, p)] };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<ArrayObjectDirectHandle1, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        BigInt::as_int64(
            cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(result.deref_object()).arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl<ReturnType: Copy> CommonWasmRunner<ReturnType, ReturnType> {
    #[inline]
    pub unsafe fn check_call_via_js(this: *mut Self, expected: f64, p: ReturnType)
    where
        Self: Call<ReturnType, ReturnType>,
        f64: CmpEqImpl_5<ReturnType>,
    {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = <Self as Call<ReturnType, ReturnType>>::call(this, p);
        let _cmp = <f64 as CmpEqImpl_5<ReturnType>>::cmp_eq_impl(expected, result);
        rt::check!(_cmp, v8_fatal, c"expected == result");
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> rt::Destroy for CommonWasmRunner_2<ReturnType, ReturnType, ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CommonWasmRunner_2<ReturnType, ReturnType, ReturnType>) {
        CommonWasmRunner_2::<ReturnType, ReturnType, ReturnType>::destroy(this)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> rt::Destroy for CommonWasmRunner<ReturnType, ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CommonWasmRunner<ReturnType, ReturnType>) {
        CommonWasmRunner::<ReturnType, ReturnType>::destroy(this)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> rt::Destroy for CommonWasmRunner_3<ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CommonWasmRunner_3<ReturnType>) { CommonWasmRunner_3::<ReturnType>::destroy(this) }
}

pub trait Construct: Sized {
    unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    );
}

#[cfg(feature = "tests")]
impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy> Construct
    for CommonWasmRunner_2<ReturnType, ParamTypes0, ParamTypes1>
where
    WasmRunnerBase: CreateSig_2<ReturnType, ParamTypes0, ParamTypes1>,
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        CommonWasmRunner_2::<ReturnType, ParamTypes0, ParamTypes1>::construct(
            this,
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
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        CommonWasmRunner::<ReturnType, ParamTypes0>::construct(
            this,
            isolate,
            execution_tier,
            maybe_import,
            main_fn_name,
        )
    }
}

pub trait MakeParam_3<T>: Sized {
    unsafe fn make_param(this: *mut Self, t: T) -> DirectHandle<Object>;
}

pub trait MakeParam_2<T>: Sized {
    unsafe fn make_param(this: *mut Self, t: T) -> DirectHandle<Object>;
}

pub trait MakeParam<ParamTypes0>: Sized {
    unsafe fn make_param(this: *mut Self, t: ParamTypes0) -> DirectHandle<Object>;
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy, ParamTypes2: Copy> MakeParam_3<f64> for CommonWasmRunner_4<ReturnType, f64, ParamTypes2> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: f64) -> DirectHandle<Object> {
        CommonWasmRunner_4::<ReturnType, f64, ParamTypes2>::make_param_f64(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy> MakeParam_3<i32>
    for CommonWasmRunner_4<ReturnType, ParamTypes0, ParamTypes2>
{
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: i32) -> DirectHandle<Object> {
        CommonWasmRunner_4::<ReturnType, ParamTypes0, ParamTypes2>::make_param(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> MakeParam_2<f64> for CommonWasmRunner_2<ReturnType, f64, f64> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: f64) -> DirectHandle<Object> {
        CommonWasmRunner_2::<ReturnType, f64, f64>::make_param_f64(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> MakeParam<f64> for CommonWasmRunner<ReturnType, f64> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: f64) -> DirectHandle<Object> {
        CommonWasmRunner::<ReturnType, f64>::make_param(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> MakeParam<isize> for CommonWasmRunner<ReturnType, isize> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: isize) -> DirectHandle<Object> {
        CommonWasmRunner::<ReturnType, isize>::make_param_isize(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> MakeParam<usize> for CommonWasmRunner<ReturnType, usize> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: usize) -> DirectHandle<Object> {
        CommonWasmRunner::<ReturnType, usize>::make_param_usize(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy, ParamTypes2: Copy> MakeParam_3<f32> for CommonWasmRunner_4<ReturnType, f32, ParamTypes2> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: f32) -> DirectHandle<Object> {
        CommonWasmRunner_4::<ReturnType, f32, ParamTypes2>::make_param_f32(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> MakeParam_2<f32> for CommonWasmRunner_2<ReturnType, f32, f32> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: f32) -> DirectHandle<Object> {
        CommonWasmRunner_2::<ReturnType, f32, f32>::make_param_f32(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> MakeParam<f32> for CommonWasmRunner<ReturnType, f32> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: f32) -> DirectHandle<Object> {
        CommonWasmRunner::<ReturnType, f32>::make_param_f32(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy> MakeParam_2<i32>
    for CommonWasmRunner_2<ReturnType, ParamTypes0, ParamTypes1>
{
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: i32) -> DirectHandle<Object> {
        CommonWasmRunner_2::<ReturnType, ParamTypes0, ParamTypes1>::make_param_i32(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> MakeParam_3<isize> for CommonWasmRunner_4<ReturnType, ReturnType, isize> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: isize) -> DirectHandle<Object> {
        CommonWasmRunner_4::<ReturnType, ReturnType, isize>::make_param_isize(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy, ParamTypes0: Copy> MakeParam_2<isize> for CommonWasmRunner_2<ReturnType, ParamTypes0, isize> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: isize) -> DirectHandle<Object> {
        CommonWasmRunner_2::<ReturnType, ParamTypes0, isize>::make_param(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> MakeParam<i32> for CommonWasmRunner<ReturnType, i32> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: i32) -> DirectHandle<Object> {
        CommonWasmRunner::<ReturnType, i32>::make_param_i32(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ParamTypes0: Copy, ParamTypes1: Copy> MakeParam_2<i16> for CommonWasmRunner_2<i32, ParamTypes0, ParamTypes1> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: i16) -> DirectHandle<Object> {
        CommonWasmRunner_2::<i32, ParamTypes0, ParamTypes1>::make_param_i16(this, t)
    }
}

#[cfg(feature = "unittests")]
impl MakeParam<i16> for CommonWasmRunner<i32, i16> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: i16) -> DirectHandle<Object> {
        CommonWasmRunner::<i32, i16>::make_param_i16(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ParamTypes1: Copy> MakeParam_2<i8> for CommonWasmRunner_2<i32, i8, ParamTypes1> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: i8) -> DirectHandle<Object> {
        CommonWasmRunner_2::<i32, i8, ParamTypes1>::make_param_i8(this, t)
    }
}

#[cfg(feature = "unittests")]
impl MakeParam_3<i8> for CommonWasmRunnerI8I8I32 {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: i8) -> DirectHandle<Object> {
        CommonWasmRunnerI8I8I32::make_param_i8(this, t)
    }
}

#[cfg(feature = "unittests")]
impl MakeParam<i8> for CommonWasmRunner<i32, i8> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: i8) -> DirectHandle<Object> {
        CommonWasmRunner::<i32, i8>::make_param_i8(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ParamTypes1: Copy> MakeParam_2<u8> for CommonWasmRunner_2<i32, u8, ParamTypes1> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: u8) -> DirectHandle<Object> {
        CommonWasmRunner_2::<i32, u8, ParamTypes1>::make_param_u8(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ParamTypes0: Copy, ParamTypes1: Copy> MakeParam_2<u16> for CommonWasmRunner_2<i32, ParamTypes0, ParamTypes1> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: u16) -> DirectHandle<Object> {
        CommonWasmRunner_2::<i32, ParamTypes0, ParamTypes1>::make_param_u16(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy, ParamTypes0: Copy> MakeParam_2<u32> for CommonWasmRunner_2<ReturnType, ParamTypes0, u32> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: u32) -> DirectHandle<Object> {
        CommonWasmRunner_2::<ReturnType, ParamTypes0, u32>::make_param_u32(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> MakeParam<u32> for CommonWasmRunner<ReturnType, u32> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: u32) -> DirectHandle<Object> {
        CommonWasmRunner::<ReturnType, u32>::make_param_u32(this, t)
    }
}

#[cfg(feature = "unittests")]
impl<ReturnType: Copy> MakeParam_2<usize> for CommonWasmRunner_2<ReturnType, usize, usize> {
    #[inline(always)]
    unsafe fn make_param(this: *mut Self, t: usize) -> DirectHandle<Object> {
        CommonWasmRunner_2::<ReturnType, usize, usize>::make_param_usize(this, t)
    }
}

pub trait Call_3<ParamTypes0, ReturnType>: Sized {
    unsafe fn call(this: *mut Self, p: ParamTypes0, p_2: ParamTypes0) -> ReturnType;
}

pub trait Call<ParamTypes0, ReturnType>: Sized {
    unsafe fn call(this: *mut Self, p: ParamTypes0) -> ReturnType;
}

pub trait Call_2<ReturnType>: Sized {
    unsafe fn call(this: *mut Self) -> ReturnType;
}

#[cfg(feature = "unittests")]
impl<ParamTypes0: Copy> Call_3<ParamTypes0, f32> for CommonWasmRunner_2<f32, ParamTypes0, ParamTypes0>
where
    Self: MakeParam_2<ParamTypes0>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, p: ParamTypes0, p_2: ParamTypes0) -> f32 {
        CommonWasmRunner_2::<f32, ParamTypes0, ParamTypes0>::call_2(this, p, p_2)
    }
}

#[cfg(feature = "unittests")]
impl<ParamTypes0: Copy> Call<ParamTypes0, f32> for CommonWasmRunner<f32, ParamTypes0>
where
    Self: MakeParam<ParamTypes0>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, p: ParamTypes0) -> f32 { CommonWasmRunner::<f32, ParamTypes0>::call_3(this, p) }
}

#[cfg(feature = "unittests")]
impl Call_2<f32> for CommonWasmRunner_3<f32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> f32 { CommonWasmRunner_3::<f32>::call(this) }
}

#[cfg(feature = "unittests")]
impl<ParamTypes0: Copy> Call<ParamTypes0, i32> for CommonWasmRunner<i32, ParamTypes0>
where
    Self: MakeParam<ParamTypes0>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, p: ParamTypes0) -> i32 { CommonWasmRunner::<i32, ParamTypes0>::call(this, p) }
}

#[cfg(feature = "unittests")]
impl<ParamTypes0: Copy> Call<ParamTypes0, u32> for CommonWasmRunner<u32, ParamTypes0>
where
    Self: MakeParam<ParamTypes0>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, p: ParamTypes0) -> u32 { CommonWasmRunner::<u32, ParamTypes0>::call_5(this, p) }
}

#[cfg(feature = "unittests")]
impl<ParamTypes0: Copy> Call_3<ParamTypes0, u32> for CommonWasmRunner_2<u32, ParamTypes0, ParamTypes0>
where
    Self: MakeParam_2<ParamTypes0>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, p: ParamTypes0, p_2: ParamTypes0) -> u32 {
        CommonWasmRunner_2::<u32, ParamTypes0, ParamTypes0>::call_3(this, p, p_2)
    }
}

#[cfg(feature = "unittests")]
impl Call_2<u32> for CommonWasmRunner_3<u32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> u32 { CommonWasmRunner_3::<u32>::call(this) }
}

/// Helper Functions.
pub unsafe fn is_same_nan(expected: u16, actual: u16) -> bool {
    // Sign is non-deterministic.
    let expected_bits = expected & !0x8000;
    let actual_bits = actual & !0x8000;
    expected_bits == actual_bits
}

pub unsafe fn is_same_nan_f32(expected: f32, actual: f32) -> bool {
    // Sign is non-deterministic.
    let expected_bits = bit_cast::<f32, u32>(&raw const expected) & !0x80000000;
    let actual_bits = bit_cast::<f32, u32>(&raw const actual) & !0x80000000;
    // Some implementations convert signaling NaNs to quiet NaNs.
    expected_bits == actual_bits || (expected_bits | 0x00400000) == actual_bits
}

pub unsafe fn is_same_nan_f64(expected: f64, actual: f64) -> bool {
    // Sign is non-deterministic.
    let expected_bits = bit_cast::<f64, usize>(&raw const expected) & !0x8000000000000000;
    let actual_bits = bit_cast::<f64, usize>(&raw const actual) & !0x8000000000000000;
    // Some implementations convert signaling NaNs to quiet NaNs.
    expected_bits == actual_bits || (expected_bits | 0x0008000000000000) == actual_bits
}

pub unsafe fn get_dispatch_table(
    instance: DirectHandle<WasmTrustedInstanceData>,
    table_index: u32,
) -> Tagged<WasmDispatchTable> {
    let table = TaggedArrayBaseProtectedFixedArray::get_protected_fixed_array(
        WasmTrustedInstanceData::dispatch_tables(instance.arrow().arrow().arrow()).arrow()
            as *const TaggedArrayBaseProtectedFixedArray,
        table_index,
    )
    .base;
    trusted_cast::<TaggedObject, Tagged<WasmDispatchTable>, WasmDispatchTable, Object>(table)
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
        isolate: *mut Isolate,
        target_instance_data: DirectHandle<WasmTrustedInstanceData>,
        target_func_index: i32,
    ) -> Self {
        let mut this = Self { implicit_arg: DirectHandle::<TrustedObject>::new(), call_target: WasmCodePointer::new() };
        this.implicit_arg =
            DirectHandle::<TrustedObject>::from_direct_handle_wasm_trusted_instance_data(target_instance_data);
        if target_func_index
            < (*WasmTrustedInstanceData::module(target_instance_data.arrow().arrow().arrow())).num_imported_functions
                as i32
        {
            // The function in the target instance was imported. Load the ref from the
            // dispatch table for imports.
            this.implicit_arg = direct_handle_tagged::<Tagged<TrustedObject>, TrustedObject>(
                trusted_cast::<TaggedObject, Tagged<TrustedObject>, TrustedObject, Object>(
                    WasmDispatchTableForImports::implicit_arg(
                        WasmTrustedInstanceData::dispatch_table_for_imports(
                            target_instance_data.arrow().arrow().arrow(),
                        )
                        .arrow(),
                        target_func_index,
                    ),
                ),
                isolate,
            );
        }
        this.call_target = WasmTrustedInstanceData::get_call_target(
            target_instance_data.arrow().arrow().arrow(),
            target_func_index as u32,
        );
        this
    }

    /// The "implicit_arg" will be a WasmTrustedInstanceData or a WasmImportData.
    #[inline]
    pub unsafe fn implicit_arg(this: *mut Self) -> DirectHandle<TrustedObject> { (*this).implicit_arg }

    #[inline]
    pub unsafe fn call_target(this: *mut Self) -> WasmCodePointer { (*this).call_target }
}

impl TestingModuleBuilder {
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        maybe_import: *mut ManuallyImportedJSFunction,
        tier: TestExecutionTier,
        isolate: *mut Isolate,
    ) {
        (*this).module = make_shared_2::<WasmModule>();
        (*this).isolate = isolate;
        (*this).enabled_features = WasmEnabledFeatures::from_isolate((*this).isolate);
        (*this).global_offset = 0;
        (*this).mem0_start = std::ptr::null_mut::<u8>();
        (*this).mem0_size = 0;
        (*this).execution_tier = tier;
        (*this).instance_object = DirectHandle::<WasmInstanceObject>::new();
        (*this).trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::new();
        (*this).native_module = std::ptr::null_mut::<NativeModule>();
        (*this).max_steps = MAX_NUM_STEPS;
        // In this test setup, the NativeModule gets allocated before functions get
        // added. The tiering budget array, which gets allocated in the NativeModule
        // constructor, therefore does not have slots for functions that get added
        // later. By disabling dynamic tiering, the tiering budget does not get
        // accessed by generated code.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_dynamic_tiering, false);
        WasmJs::install((*this).isolate);
        (*(*this).module.arrow()).untagged_globals_buffer_size = MAX_GLOBALS_SIZE;
        let mut maybe_import_index: u32 = 0;
        if !maybe_import.is_null() {
            // Manually add an imported function before any other functions.
            // This must happen before the instance object is created, since the
            // instance object allocates import entries.
            maybe_import_index = Self::add_function(
                this,
                (*maybe_import).sig,
                std::ptr::null::<i8>(),
                TestingModuleBuilderFunctionType::Import,
            );
        }
        (*this).instance_object = Self::init_instance_object(this);
        (*this).trusted_instance_data = direct_handle_tagged::<Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData>(
            WasmInstanceObject::trusted_data(
                (*this).instance_object.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>((*this).isolate),
            ),
            (*this).isolate,
        );
        WasmTrustedInstanceData::set_tables(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
            <Tagged<FixedArray>>::from_tagged_read_only(
                ReadOnlyRoots::from_isolate((*this).isolate).empty_fixed_array(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if !maybe_import.is_null() {
            rt::object!(code_ref_scope = WasmCodeRefScope::construct());
            // Manually compile an import wrapper and insert it into the instance.
            let sig_index = TypeCanonicalizer::add_recursive_group(get_type_canonicalizer(), (*maybe_import).sig);
            let sig = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), sig_index);
            let type_ = CanonicalValueType::ref_(
                sig_index,
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
                RefTypeKind::Function,
            );
            rt::local!(
                resolved = ResolvedWasmImport::construct(
                    DirectHandle::<WasmTrustedInstanceData>::new(),
                    -1,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_function((*maybe_import).js_function),
                    type_,
                    sig,
                    WellKnownImport::Uninstantiated
                )
            );
            let kind = ResolvedWasmImport::kind(resolved);
            let callable = ResolvedWasmImport::callable(resolved);
            let mut expected_arity =
                Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) as i32;
            if matches!(kind, ImportCallKind::JSFunction) {
                expected_arity = SharedFunctionInfo::internal_formal_parameter_count_without_receiver(
                    JSFunction::shared(
                        cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(callable)
                            .arrow()
                            .arrow()
                            .arrow(),
                    )
                    .arrow(),
                ) as i32;
            }
            rt::scoped!(
                shared_ptr<WasmWrapperHandle>,
                wrapper_handle = <WasmWrapperCache<ImportWrapperCacheKey>>::get_compiled(
                    get_wasm_import_wrapper_cache() as *mut WasmWrapperCache<ImportWrapperCacheKey>,
                    isolate,
                    ImportWrapperCacheKey::new(kind, sig, expected_arity, Suspend::NoSuspend)
                )
            );
            ImportedFunctionEntry::set_wasm_to_wrapper(
                &mut ImportedFunctionEntry::new((*this).trusted_instance_data, maybe_import_index as i32),
                (*this).isolate,
                callable,
                <shared_ptr<WasmWrapperHandle>>::new_move(&raw mut wrapper_handle),
                ResolvedWasmImport::suspend(resolved),
                sig,
            );
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        if NativeModule::has_debug_info((*this).native_module) {
            DebugInfo::remove_isolate(NativeModule::get_debug_info((*this).native_module), (*this).isolate);
        }
        // When the native module dies and is erased from the cache, it is expected to
        // have either valid bytes or no bytes at all.
        NativeModule::set_wire_bytes((*this).native_module, &mut rt::scoped(UniqueArray::<u8, *const u8>::new()).0);
        <shared_ptr<WasmModule>>::destroy(&raw mut (*this).module);
    }

    pub unsafe fn add_memory(
        this: *mut Self,
        size: u32,
        mut shared: StrongAlias<SharedFlagTag, bool>,
        address_type: AddressType,
        mut max_size: optional<usize>,
    ) -> *mut u8 {
        // The TestingModuleBuilder only supports one memory currently.
        let _cmp = cmp_eq_impl_i32_usize(0, VectorWasmMemory::size(&raw const (*(*this).module.arrow()).memories));
        rt::check!(_cmp, v8_fatal, c"0 == module_->memories.size()");
        check_null!((*this).mem0_start, c"(mem0_start_) == nullptr");
        let _cmp = cmp_eq_impl_i32_2(0, (*this).mem0_size);
        rt::check!(_cmp, v8_fatal, c"0 == mem0_size_");
        check_eq_2!(
            0,
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                WasmTrustedInstanceData::memory_objects((*this).trusted_instance_data.arrow().arrow().arrow()).arrow()
                    as *const FixedArrayBase
            )),
            c"0u == trusted_instance_data_->memory_objects()->length().value()"
        );
        let initial_pages = (round_up_x_u32(size, WASM_PAGE_SIZE as isize) as usize / WASM_PAGE_SIZE) as u32;
        let maximum_pages: u32 = if max_size.base.base.base.base.base.has_value() {
            (round_up_usize(*optional::<usize>::value_mut(&raw mut max_size), WASM_PAGE_SIZE as isize) / WASM_PAGE_SIZE)
                as u32
        } else {
            initial_pages
        };
        // Allocate heap objects before resizing module->memories so heap
        // verification sees consistent array lengths if GC triggers during
        // allocation.
        let memory_object = WasmMemoryObject::make_i32(
            (*this).isolate,
            initial_pages as i32,
            maximum_pages as i32,
            shared,
            address_type,
            MaybeDirectHandle::<Map>::new(),
        )
        .to_handle_checked();
        let memory_objects = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            memory_objects.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            TaggedObject::from_tagged_impl(memory_object.deref().base.base),
            DEFAULT_MODE,
        );
        let memory_bases_and_sizes = TrustedFixedAddressArray::make((*this).isolate, 2);
        let shared_memory_backing_stores = DirectHandle::<ProtectedFixedArray>::from_handle(
            if *StrongAlias::<SharedFlagTag, bool>::value(&raw mut shared) {
                FactoryBase::<Factory>::new_protected_fixed_array::<Isolate, Heap>(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                    1,
                )
            } else {
                Factory::empty_protected_fixed_array(Isolate::factory((*this).isolate))
            },
        );
        VectorWasmMemory::resize(&raw mut (*(*this).module.arrow()).memories, 1);
        let memory = VectorWasmMemory::index(&raw mut (*(*this).module.arrow()).memories, 0);
        (*memory).initial_pages = initial_pages;
        (*memory).maximum_pages = maximum_pages as usize;
        (*memory).address_type = address_type;
        (*memory).is_shared = shared;
        update_computed_information(memory);
        WasmTrustedInstanceData::set_memory_objects(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
            memory_objects.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmTrustedInstanceData::set_memory_bases_and_sizes(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
            memory_bases_and_sizes.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmTrustedInstanceData::set_shared_memory_backing_stores(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
            shared_memory_backing_stores.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        (*this).mem0_start = BackingStore::buffer_start(CppGCManagedPtr::<BackingStore>::arrow(
            &mut rt::scoped(WasmMemoryObject::backing_store(memory_object.arrow().arrow().arrow())).0,
        )) as *mut u8;
        (*this).mem0_size = size;
        check!(size == 0 || !(*this).mem0_start.is_null(), c"size == 0 || mem0_start_");
        // Keep memory_bases_and_sizes zero-initialized until use_in_instance populates
        // shared_memory_backing_stores and calls set_raw_memory, so heap verification
        // succeeds if GC triggers inside use_in_instance.
        WasmMemoryObject::use_in_instance((*this).isolate, memory_object, (*this).trusted_instance_data, 0);
        if !*StrongAlias::<SharedFlagTag, bool>::value(&raw mut shared) {
            // TODO(wasm): Delete the following line when test-run-wasm will use a
            // multiple of kPageSize as memory size. At the moment, this is used to
            // shrink non-shared memory to a sub-page size for testing purposes.
            WasmTrustedInstanceData::set_raw_memory(
                (*this).trusted_instance_data.arrow().arrow().arrow(),
                0,
                (*this).mem0_start,
                (*this).mem0_size as usize,
            );
        }
        (*this).mem0_start
    }

    pub unsafe fn add_function(
        this: *mut Self,
        sig: *const Signature<ValueType>,
        name: *const i8,
        type_: TestingModuleBuilderFunctionType,
    ) -> u32 {
        if VectorWasmFunction::size(&raw const (*(*this).module.arrow()).functions) == 0 {
            // TODO(titzer): Reserving space here to avoid the underlying WasmFunction
            // structs from moving.
            VectorWasmFunction::reserve(&raw mut (*(*this).module.arrow()).functions, MAX_FUNCTIONS as usize);
            WellKnownImportsList::initialize(
                &raw mut (*(*this).module.arrow()).type_feedback.well_known_imports,
                MAX_FUNCTIONS as i32,
            );
        }
        let index = VectorWasmFunction::size(&raw const (*(*this).module.arrow()).functions) as u32;
        // sig
        // func_index
        // sig_index
        // code
        // imported
        // exported
        VectorWasmFunction::push_back_move_move_2(
            &raw mut (*(*this).module.arrow()).functions,
            &mut WasmFunction {
                sig,
                func_index: index,
                sig_index: ModuleTypeIndex { base: TypeIndex { index: 0 } },
                code: WireBytesRef::with_offset(0, 0),
                imported: false,
                exported: false,
                declared: false,
                exact: false,
            },
        ); // declared
        if matches!(type_, TestingModuleBuilderFunctionType::Import) {
            let p = &raw mut (*(*this).module.arrow()).num_imported_functions;
            *p = (*p).wrapping_add(1);
            (*VectorWasmFunction::back(&raw mut (*(*this).module.arrow()).functions)).imported = true;
        } else {
            let p = &raw mut (*(*this).module.arrow()).num_declared_functions;
            *p = (*p).wrapping_add(1);
        }
        if !name.is_null() {
            let name_vec = one_byte_vector(name);
            LazilyGeneratedNames::add_for_testing(
                &raw mut (*(*this).module.arrow()).lazily_generated_names,
                index as i32,
                WireBytesRef::with_offset(Self::add_bytes(this, name_vec), name_vec.size() as u32),
            );
        }
        if !(*this).trusted_instance_data.is_null() {
            let func_refs = FactoryBase::<Factory>::new_fixed_array_with_zeroes::<Isolate>(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                VectorWasmFunction::size(&raw const (*(*this).module.arrow()).functions) as u32,
                AllocationType::Young,
            );
            WasmTrustedInstanceData::set_func_refs(
                (*this).trusted_instance_data.arrow().arrow().arrow(),
                func_refs.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        index
    }

    /// Freezes the signature map of the module and allocates the storage for
    /// export wrappers.
    pub unsafe fn initialize_wrapper_cache(this: *mut Self) {
        TypeCanonicalizer::prepare_for_canonical_type_id(
            (*this).isolate,
            WasmModule::max_canonical_type_index((*this).module.arrow()),
            StrongAlias::<SharedFlagTag, bool>::new((*(*this).module.arrow()).has_shared_part),
        );
        let maps = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            VectorTypeDefinition::size(&raw const (*(*this).module.arrow()).types) as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut index: u32 = 0;
        while (index as usize) < VectorTypeDefinition::size(&raw const (*(*this).module.arrow()).types) {
            create_map_for_type(
                (*this).isolate,
                (*this).module.get(),
                ModuleTypeIndex { base: TypeIndex { index } },
                maps,
            );
            index = index.wrapping_add(1);
        }
        WasmTrustedInstanceData::set_managed_object_maps(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
            maps.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Wrap the code so it can be called as a JS function.
    pub unsafe fn wrap_code(this: *mut Self, index: u32) -> DirectHandle<JSFunction> {
        Self::initialize_wrapper_cache(this);
        let func_ref = WasmTrustedInstanceData::get_or_create_func_ref(
            (*this).isolate,
            (*this).trusted_instance_data,
            index as i32,
            PrecreateExternal::PrecreateExternal,
        );
        let internal = DirectHandle::<WasmInternalFunction>::with_object(
            WasmFuncRef::internal(func_ref.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            (*this).isolate,
        );
        WasmInternalFunction::get_or_create_external(internal)
    }

    /// If function_indexes is {nullptr}, the contents of the table will be
    /// initialized with null functions.
    pub unsafe fn add_indirect_function_table(
        this: *mut Self,
        function_indexes: *const u16,
        table_size: u32,
        table_type: ValueType,
    ) {
        let table_index = VectorWasmTable::size(&raw const (*(*this).module.arrow()).tables) as u32;
        VectorWasmTable::emplace_back_3(&raw mut (*(*this).module.arrow()).tables);
        let table = VectorWasmTable::back(&raw mut (*(*this).module.arrow()).tables);
        (*table).initial_size = table_size;
        (*table).maximum_size = table_size as usize;
        (*table).has_maximum_size = true;
        (*table).type_ = table_type;
        let value = DirectHandle::<HeapObject>::from_handle(if (*table).type_.base.use_wasm_null() {
            cast::<Handle<WasmNull>, Handle<HeapObject>, HeapObject, WasmNull>(FactoryBase::<Factory>::wasm_null(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ))
        } else {
            cast::<Handle<Null>, Handle<HeapObject>, HeapObject, Null>(FactoryBase::<Factory>::null_value(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ))
        });
        let canonical_type = WasmModule::canonical_type((*this).module.arrow(), (*table).type_);
        let mut dispatch_table = DirectHandle::<WasmDispatchTable>::new();
        // TODO(clemensb): Make this configurable.
        let table_obj = WasmTableObject::make(
            (*this).isolate,
            direct_handle_tagged::<Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData>(
                WasmInstanceObject::trusted_data(
                    (*this).instance_object.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>((*this).isolate),
                ),
                (*this).isolate,
            ),
            (*table).type_,
            canonical_type,
            (*table).initial_size,
            (*table).has_maximum_size,
            (*table).maximum_size,
            DirectHandle::<Object>::from_direct_handle_heap_object(value),
            AddressType::I32,
            &raw mut dispatch_table,
            MaybeDirectHandle::<Map>::new(),
        );
        WasmDispatchTable::add_use((*this).isolate, dispatch_table, (*this).trusted_instance_data, table_index as i32);
        // Store the shortcut to the dispatch table.
        let old_dispatch_tables = DirectHandle::<ProtectedFixedArray>::with_object(
            WasmTrustedInstanceData::dispatch_tables((*this).trusted_instance_data.arrow().arrow().arrow()),
            (*this).isolate,
        );
        let old_dispatch_tables_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
                old_dispatch_tables.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
            ));
        let new_dispatch_tables =
            DirectHandle::<ProtectedFixedArray>::from_handle(FactoryBase::<Factory>::new_protected_fixed_array::<
                Isolate,
                Heap,
            >(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                table_index.wrapping_add(1),
            ));
        for i in 0..old_dispatch_tables_len {
            TaggedArrayBaseProtectedFixedArray::set_value_protected_fixed_array(
                new_dispatch_tables.arrow().arrow().arrow() as *mut TaggedArrayBaseProtectedFixedArray,
                i,
                TaggedArrayBaseProtectedFixedArray::get_protected_fixed_array(
                    old_dispatch_tables.arrow().arrow().arrow() as *const TaggedArrayBaseProtectedFixedArray,
                    i,
                ),
                DEFAULT_MODE,
            );
        }
        TaggedArrayBaseProtectedFixedArray::set_value_protected_fixed_array(
            new_dispatch_tables.arrow().arrow().arrow() as *mut TaggedArrayBaseProtectedFixedArray,
            table_index,
            TaggedSmiUnionTrustedObject::from_tagged::<WasmDispatchTable>(dispatch_table.deref()),
            DEFAULT_MODE,
        );
        if table_index == 0 {
            WasmTrustedInstanceData::set_dispatch_table0(
                (*this).trusted_instance_data.arrow().arrow().arrow(),
                dispatch_table.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        WasmTrustedInstanceData::set_dispatch_tables(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
            new_dispatch_tables.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if !function_indexes.is_null() {
            rt::object!(code_ref_scope = WasmCodeRefScope::construct());
            for i in 0..table_size {
                let function_index = *function_indexes.offset(i as isize) as u32;
                let function =
                    VectorWasmFunction::index(&raw mut (*(*this).module.arrow()).functions, function_index as usize);
                let sig_id = WasmModule::canonical_sig_id((*this).module.arrow(), (*function).sig_index);
                let mut entry = FunctionTargetAndImplicitArg::new(
                    (*this).isolate,
                    (*this).trusted_instance_data,
                    (*function).func_index as i32,
                );
                let mut maybe_wrapper = rt::room!(OptionalWasmWrapperHandle);
                if function_index < (*(*this).module.arrow()).num_imported_functions {
                    WasmDispatchTableForImports::maybe_get_wrapper_handle(
                        &raw mut maybe_wrapper,
                        WasmTrustedInstanceData::dispatch_table_for_imports(
                            (*this).trusted_instance_data.arrow().arrow().arrow(),
                        )
                        .arrow(),
                        function_index as i32,
                    );
                } else {
                    maybe_wrapper = OptionalWasmWrapperHandle::from_nullopt_t(NULLOPT);
                }
                let _maybe_wrapper = rt::guard(&raw mut maybe_wrapper);
                if OptionalWasmWrapperHandle::to_bool(&raw const maybe_wrapper) {
                    // !V8_ENABLE_DRUMBRAKE
                    WasmDispatchTable::set_for_wrapper(
                        get_dispatch_table((*this).trusted_instance_data, table_index).arrow(),
                        i as i32,
                        trusted_cast::<Tagged<TrustedObject>, Tagged<WasmImportData>, WasmImportData, TrustedObject>(
                            FunctionTargetAndImplicitArg::implicit_arg(&raw mut entry).deref(),
                        ),
                        <shared_ptr<WasmWrapperHandle>>::new_move(OptionalWasmWrapperHandle::deref_mut(
                            &raw mut maybe_wrapper,
                        )),
                        sig_id,
                        NewOrExistingEntry::NewEntry,
                    );
                } else {
                    // !V8_ENABLE_DRUMBRAKE
                    WasmDispatchTable::set_for_non_wrapper(
                        get_dispatch_table((*this).trusted_instance_data, table_index).arrow(),
                        i as i32,
                        trusted_cast::<
                            Tagged<TrustedObject>,
                            Tagged<WasmTrustedInstanceData>,
                            WasmTrustedInstanceData,
                            TrustedObject,
                        >(FunctionTargetAndImplicitArg::implicit_arg(&raw mut entry).deref()),
                        FunctionTargetAndImplicitArg::call_target(&raw mut entry),
                        sig_id,
                        NewOrExistingEntry::NewEntry,
                    );
                }
                WasmTableObject::set_function_table_placeholder(
                    (*this).isolate,
                    table_obj,
                    i as i32,
                    (*this).trusted_instance_data,
                    *function_indexes.offset(i as isize) as i32,
                );
            }
        }
        let old_tables = DirectHandle::<FixedArray>::with_object(
            WasmTrustedInstanceData::tables((*this).trusted_instance_data.arrow().arrow().arrow()),
            (*this).isolate,
        );
        let new_tables = DirectHandle::<FixedArray>::from_handle(Factory::copy_fixed_array_and_grow(
            Isolate::factory((*this).isolate),
            old_tables,
            1,
            AllocationType::Young,
        ));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            new_tables.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                old_tables.arrow().arrow().arrow() as *const FixedArrayBase,
            )),
            TaggedObject::from_tagged_impl(table_obj.deref().base.base),
            DEFAULT_MODE,
        );
        WasmTrustedInstanceData::set_tables(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
            new_tables.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn add_bytes(this: *mut Self, bytes: ConstVector<u8>) -> u32 {
        let old_bytes = NativeModule::wire_bytes((*this).native_module);
        let old_size = old_bytes.size() as u32;
        // Avoid placing strings at offset 0, this might be interpreted as "not
        // set", e.g. for function names.
        let bytes_offset: u32 = if old_size != 0 { old_size } else { 1 };
        let new_size = (bytes_offset as usize).wrapping_add(bytes.size());
        let mut new_bytes = rt::room!(UniqueArray<u8>);
        <UniqueArray<u8>>::make(&raw mut new_bytes, new_size);
        let _new_bytes = rt::guard(&raw mut new_bytes);
        if old_size > 0 {
            rt::memcpy(
                <UniqueArray<u8>>::begin(&raw const new_bytes) as *mut rt::c_void,
                old_bytes.begin() as *const rt::c_void,
                old_size as usize,
            );
        } else {
            // Set the unused byte. It is never decoded, but the bytes are used as the
            // key in the native module cache.
            *<UniqueArray<u8>>::index(&raw const new_bytes, 0) = 0;
        }
        rt::memcpy(
            <UniqueArray<u8>>::begin(&raw const new_bytes).offset(bytes_offset as isize) as *mut rt::c_void,
            bytes.begin() as *const rt::c_void,
            bytes.size(),
        );
        {
            rt::temp!(t, UniqueArray<u8, *const u8>);
            NativeModule::set_wire_bytes((*this).native_module, {
                UniqueArray::<u8, *const u8>::construct_2(t.p(), &raw mut new_bytes);
                t.live()
            });
        }
        bytes_offset
    }

    pub unsafe fn add_exception(this: *mut Self, sig: *const Signature<ValueType>) -> u32 {
        let index = VectorWasmTag::size(&raw const (*(*this).module.arrow()).tags) as u32;
        let object = &raw mut (*(*this).module.arrow()).tags;
        let a = Self::add_signature(this, sig);
        VectorWasmTag::emplace_back::<
            *const Signature<ValueType>,
            ModuleTypeIndex,
            *mut *const Signature<ValueType>,
            ModuleTypeIndex,
        >(object, sig, a);
        let tag = WasmExceptionTag::make((*this).isolate, index as i32);
        let mut table = DirectHandle::<TrustedFixedArray>::with_object(
            WasmTrustedInstanceData::tags_table((*this).trusted_instance_data.arrow().arrow().arrow()),
            (*this).isolate,
        );
        table = DirectHandle::<TrustedFixedArray>::from_handle(Factory::copy_trusted_fixed_array_and_grow(
            Isolate::factory((*this).isolate),
            table,
            1,
            AllocationType::Trusted,
        ));
        WasmTrustedInstanceData::set_tags_table(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
            table.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        TaggedArrayBaseTrustedFixedArray::set_value(
            table.arrow().arrow().arrow() as *mut TaggedArrayBaseTrustedFixedArray,
            index,
            TaggedObject::from_tagged_impl(tag.deref().base.base),
            DEFAULT_MODE,
        );
        index
    }

    pub unsafe fn add_passive_data_segment(this: *mut Self, bytes: ConstVector<u8>) -> u32 {
        let index = VectorWasmDataSegment::size(&raw const (*(*this).module.arrow()).data_segments) as u32;
        // Add a passive data segment. This isn't used by function compilation, but
        // but it keeps the index in sync. The data segment's source will not be
        // correct, since we don't store data in the module wire bytes.
        VectorWasmDataSegment::push_back_move_move_2(
            &raw mut (*(*this).module.arrow()).data_segments,
            &mut WasmDataSegment::passive_for_testing(),
        );
        // The num_declared_data_segments (from the DataCount section) is used
        // to validate the segment index, during function compilation.
        (*(*this).module.arrow()).num_declared_data_segments = index.wrapping_add(1);
        let new_data_segments = TrustedPodArray::<WireBytesRef>::make((*this).isolate, index.wrapping_add(1));
        for i in 0..index {
            PodArrayBase::<WireBytesRef, TrustedByteArray>::set(
                new_data_segments.arrow().arrow().arrow() as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
                i,
                &PodArrayBase::<WireBytesRef, TrustedByteArray>::get(
                    WasmTrustedInstanceData::data_segments((*this).trusted_instance_data.arrow().arrow().arrow())
                        .arrow() as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
                    i,
                ),
            );
        }
        let new_segment_offset = Self::add_bytes(this, bytes);
        PodArrayBase::<WireBytesRef, TrustedByteArray>::set(
            new_data_segments.arrow().arrow().arrow() as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
            index,
            &WireBytesRef::with_offset(new_segment_offset, bytes.size() as u32),
        );
        WasmTrustedInstanceData::set_data_segments(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
            new_data_segments.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        index
    }

    pub unsafe fn add_global(this: *mut Self, type_: ValueType) -> *const WasmGlobal {
        let size = type_.base.value_kind_size();
        (*this).global_offset = round_up_x_u32((*this).global_offset, size as isize); // align
        // Make sure that the returned pointer stays valid by pre-reserving enough
        // space.
        VectorWasmGlobal::reserve(&raw mut (*(*this).module.arrow()).globals, MAX_GLOBALS_SIZE as usize);
        VectorWasmGlobal::push_back_move_move_2(
            &raw mut (*(*this).module.arrow()).globals,
            &mut WasmGlobal {
                type_,
                mutability: true,
                init: ConstantExpression::new(),
                mutable_imported_global_index: (*this).global_offset,
                shared: StrongAlias::<SharedFlagTag, bool>::from_move(false),
                imported: false,
                exported: false,
                initializer_ends_with_struct_new: false,
            },
        );
        (*this).global_offset = (*this).global_offset.wrapping_add(size as u32);
        // limit number of globals.
        let _cmp = cmp_lt_impl_lhs_u32_2((*this).global_offset, MAX_GLOBALS_SIZE);
        rt::check!(_cmp, v8_fatal, c"global_offset_ < kMaxGlobalsSize");
        VectorWasmGlobal::back(&raw mut (*(*this).module.arrow()).globals)
    }

    pub unsafe fn init_instance_object(this: *mut Self) -> DirectHandle<WasmInstanceObject> {
        // Compute the estimate based on {MAX_FUNCTIONS} because we might still add
        // functions later. Assume 1k of code per function.
        let estimated_code_section_length = (MAX_FUNCTIONS * 1024) as i32;
        // Pretend to have `MAX_FUNCTIONS` already when allocating the `NativeModule`.
        (*(*this).module.arrow()).num_declared_functions = MAX_FUNCTIONS;
        let code_size_estimate = WasmCodeManager::estimate_native_module_code_size_i32(
            MAX_FUNCTIONS as i32,
            estimated_code_section_length as usize,
        );
        rt::scoped!(
            shared_ptr<NativeModule>,
            native_module = {
                rt::temp!(t, CompileTimeImports);
                WasmEngine::new_native_module(
                    get_wasm_engine(),
                    (*this).isolate,
                    (*this).enabled_features,
                    WasmDetectedFeatures::new(),
                    {
                        CompileTimeImports::construct(t.p());
                        t.live()
                    },
                    shared_ptr::<WasmModule, *const WasmModule>::from_shared_ptr_2((*this).module),
                    code_size_estimate,
                )
            }
        );
        // Reset the declared functions; functions will be added later in the test.
        (*(*this).module.arrow()).num_declared_functions = 0;
        NativeModule::set_wire_bytes(native_module.arrow(), &mut rt::scoped(UniqueArray::<u8, *const u8>::new()).0);
        CompilationState::set_compilation_id(NativeModule::compilation_state(native_module.arrow()), 0);
        let script = WasmEngine::get_or_create_script(
            get_wasm_engine(),
            (*this).isolate,
            &raw const native_module,
            *NO_SOURCE_URL.p(),
        );
        let globals_buffer = DirectHandle::<ByteArray>::from_handle(FactoryBase::<Factory>::new_byte_array(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            MAX_GLOBALS_SIZE,
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        ));
        fill_u8_ptr(
            <PrimitiveArrayBase<ByteArray, u8>>::begin(
                globals_buffer.arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
            ),
            <PrimitiveArrayBase<ByteArray, u8>>::end(
                globals_buffer.arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
            ),
            &0,
        );
        let module_object = WasmModuleObject::make((*this).isolate, script, MaybeDirectHandle::<Map>::new());
        (*this).native_module = native_module.get();
        let trusted_data = WasmTrustedInstanceData::make(
            (*this).isolate,
            module_object,
            <shared_ptr<NativeModule>>::new_move(&raw mut native_module),
            MaybeDirectHandle::<Map>::new(),
        );
        // TODO(42204563): Avoid crashing if the instance object is not available.
        check!(
            WasmTrustedInstanceData::has_instance_object(trusted_data.arrow().arrow().arrow()),
            c"trusted_data->has_instance_object()"
        );
        let instance_object = DirectHandle::<WasmInstanceObject>::with_object(
            WasmTrustedInstanceData::instance_object(trusted_data.arrow().arrow().arrow()),
            (*this).isolate,
        );
        WasmTrustedInstanceData::set_tags_table(
            trusted_data.arrow().arrow().arrow(),
            Factory::empty_trusted_fixed_array(Isolate::factory((*this).isolate)).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmTrustedInstanceData::set_untagged_globals_buffer(
            trusted_data.arrow().arrow().arrow(),
            globals_buffer.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let feedback_vector = FactoryBase::<Factory>::new_fixed_array_with_zeroes::<Isolate>(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            MAX_FUNCTIONS,
            AllocationType::Young,
        );
        WasmTrustedInstanceData::set_feedback_vectors(
            trusted_data.arrow().arrow().arrow(),
            feedback_vector.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        instance_object
    }
}

pub static NO_SOURCE_URL: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: rt::EMPTY.as_ptr(),
        __size: 0,
        _of: std::marker::PhantomData,
    });

impl WasmFunctionCompiler {
    pub unsafe fn build_vector(this: *mut Self, mut bytes: ConstVector<u8>) {
        let locals_size = LocalDeclEncoder::size(&raw const (*this).local_decls);
        let total_size = bytes.size().wrapping_add(locals_size).wrapping_add(1);
        let buffer = Zone::allocate_array_2::<u8>((*this).zone, total_size);
        // Prepend the local decls to the code.
        LocalDeclEncoder::emit(&raw const (*this).local_decls, buffer);
        // Emit the code.
        rt::memcpy(buffer.add(locals_size) as *mut rt::c_void, bytes.begin() as *const rt::c_void, bytes.size());
        // Append an extra end opcode.
        *buffer.add(total_size.wrapping_sub(1)) = EXPR_END as u8;
        bytes = vector_of_with_size::<*mut u8, Vector<u8>>(buffer, total_size).to_u8_vector();
        (*(*this).function).code =
            WireBytesRef::with_offset(TestingModuleBuilder::add_bytes((*this).builder, bytes), bytes.size() as u32);
        let native_module = WasmTrustedInstanceData::native_module(
            TestingModuleBuilder::trusted_instance_data((*this).builder).arrow().arrow().arrow(),
        );
        let wire_bytes = NativeModule::wire_bytes(native_module);
        rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
        let mut func_wire_bytes = rt::room!(UniqueArray<u8>);
        <UniqueArray<u8>>::new_for_overwrite(&raw mut func_wire_bytes, (*(*this).function).code.length() as usize);
        let _func_wire_bytes = rt::guard(&raw mut func_wire_bytes);
        rt::memcpy(
            <UniqueArray<u8>>::begin(&raw const func_wire_bytes) as *mut rt::c_void,
            wire_bytes.begin().offset((*(*this).function).code.offset() as isize) as *const rt::c_void,
            <UniqueArray<u8>>::size(&raw const func_wire_bytes),
        );
        let func_body = FunctionBody::new(
            (*(*this).function).sig,
            (*(*this).function).code.offset(),
            <UniqueArray<u8>>::begin(&raw const func_wire_bytes),
            <UniqueArray<u8>>::end(&raw const func_wire_bytes),
        );
        let for_debugging: ForDebugging =
            if !matches!(NativeModule::is_in_debug_state(native_module), DebugState::NotDebugging) {
                ForDebugging::ForDebugging
            } else {
                ForDebugging::NotForDebugging
            };
        let mut unused_detected_features = WasmDetectedFeatures::new();
        rt::object!(
            Result<*mut rt::c_void>,
            validation_result = validate_function_body(
                (*this).zone,
                env.enabled_features,
                env.module,
                &raw mut unused_detected_features,
                &raw const func_body
            )
        );
        if Result::<*mut rt::c_void>::failed(validation_result) {
            fatal!(
                c"Validation failed: %s".as_ptr(),
                <basic_string<i8>>::c_str(WasmError::message(Result::<*mut rt::c_void>::error(validation_result)))
            );
        }
        if FlagValues::WASM_JITLESS.to_bool() {
            return;
        }
        rt::object!(result = optional_2::<WasmCompilationResult, OptionalMoveBaseWasmCompilationResult>::construct());
        if TestingModuleBuilder::test_execution_tier((*this).builder) == test_execution_tier::LIFTOFF_FOR_FUZZING {
            {
                let mut t = rt::room!(LiftoffOptions);
                rt::temp!(t_2, WasmCompilationResult);
                execute_liftoff_compilation(t_2.p(), &raw mut env, &raw const func_body, {
                    t = LiftoffOptions {
                        func_index: (*(*this).function).func_index as i32,
                        for_debugging: ForDebugging::ForDebugging,
                        counter_updates: NativeModule::counter_updates(native_module),
                        detected_features: std::ptr::null_mut::<WasmDetectedFeatures>(),
                        breakpoints: ConstVector::<i32>::new(),
                        dead_breakpoints: ConstVector::<i32>::new(),
                        debug_sidetable: std::ptr::null_mut::<UniquePtrDebugSideTable>(),
                        max_steps: TestingModuleBuilder::max_steps_ptr((*this).builder),
                        deopt_info_bytecode_offset: u32::MAX,
                        deopt_location_kind: LocationKindForDeopt::None,
                    };
                    &raw const t
                });
                optional_2::<WasmCompilationResult, OptionalMoveBaseWasmCompilationResult>::emplace_wasm_compilation_result(result, t_2.live());
            }
        } else {
            let mut unit = WasmCompilationUnit::new(
                (*(*this).function).func_index as i32,
                TestingModuleBuilder::execution_tier((*this).builder),
                for_debugging,
                ALREADY_VALIDATED,
            );
            {
                rt::temp!(t, shared_ptr<WireBytesStorage>);
                rt::temp!(t_2, WasmCompilationResult);
                WasmCompilationUnit::execute_compilation(
                    t_2.p(),
                    &raw mut unit,
                    &raw mut env,
                    (*{
                        *t.p() =
                            CompilationState::get_wire_bytes_storage(NativeModule::compilation_state(native_module));
                        t.live()
                    })
                    .get(),
                    NativeModule::counter_updates(native_module),
                    &raw mut unused_detected_features,
                );
                optional_2::<WasmCompilationResult, OptionalMoveBaseWasmCompilationResult>::emplace_wasm_compilation_result(result, t_2.live());
            }
        }
        check!(
            WasmCompilationResult::succeeded(
                optional_2::<WasmCompilationResult, OptionalMoveBaseWasmCompilationResult>::arrow_mut(result)
            ),
            c"result->succeeded()"
        );
        let code = NativeModule::publish_code(
            native_module,
            NativeModule::add_compiled_code(
                native_module,
                optional_2::<WasmCompilationResult, OptionalMoveBaseWasmCompilationResult>::deref_mut_2(result),
            ),
        );
        let script = WasmModuleObject::script(
            WasmInstanceObject::module_object(
                TestingModuleBuilder::instance_object((*this).builder).arrow().arrow().arrow(),
            )
            .arrow(),
        );
        rt::scoped!(
            UniquePtrI8Array,
            source_url = String::to_c_string(
                cast::<TaggedObject, Tagged<String>, String, Object>(Script::name(script.arrow())).arrow(),
                std::ptr::null_mut::<usize>()
            )
        );
        if WasmCode::should_be_logged(Self::isolate(this)) {
            WasmCode::log_code(code, Self::isolate(this), source_url.get(), Script::id(script.arrow()));
        }
    }

    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        sig: *const Signature<ValueType>,
        builder: *mut TestingModuleBuilder,
        name: *const i8,
    ) {
        (*this).zone = zone;
        (*this).builder = builder;
        (*this).local_decls = LocalDeclEncoder::new(zone, sig);
        // Get a new function from the testing module.
        let index =
            TestingModuleBuilder::add_function(builder, sig, name, TestingModuleBuilderFunctionType::Wasm) as i32;
        (*this).function = TestingModuleBuilder::get_function_at((*this).builder, index);
    }

    pub unsafe fn destroy(this: *mut Self) {}
}

impl Destroy<(), (), (), 0, 0, 0> for WasmFunctionCompiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmFunctionCompiler::destroy(this) }
}

impl WasmRunnerBase {
    pub unsafe fn create_sig_with_return_type(
        this: *mut Self,
        return_type: MachineType,
        param_types: Vector<MachineType>,
    ) -> *mut Signature<ValueType> {
        let return_count = if return_type.IsNone() { 0i32 } else { 1i32 } as usize;
        let param_count = param_types.size();
        let mut sig_builder = SignatureBuilderFunctionSig::new_wasm_module_signature_storage(
            &raw mut (*TestingModuleBuilder::module(&raw const (*this).builder)).signature_storage,
            return_count,
            param_count,
        );
        // Convert machine types to local types, and check that there are no
        // MachineType::None()'s in the parameters.
        if return_count != 0 {
            SignatureBuilderFunctionSig::add_return(&raw mut sig_builder, ValueType::for_(return_type));
        }
        for param in rt::values(param_types.begin(), param_types.end()) {
            let _cmp = cmp_ne_impl(MachineType::None_(), param);
            rt::check!(_cmp, v8_fatal, c"MachineType::None() != param");
            SignatureBuilderFunctionSig::add_param(&raw mut sig_builder, ValueType::for_(param));
        }
        SignatureBuilderFunctionSig::get(&raw const sig_builder)
    }
}
