// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.cc, src/compiler/code-assembler.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{MB, SMI_SHIFT_SIZE};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::deque::deque;
use crate::lib::functional::function_6;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::map::{
    MapIteratorNodeCodeAssemblerVariableImpl, MapIteratorNodeVector, MapNodeCodeAssemblerVariableImpl, MapNodeVector,
    ne,
};
use crate::lib::memory::{ConstructWithAssembler, allocator, default_delete, make_unique_code_assembler, unique_ptr};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::set::SetCodeAssemblerVariableImpl;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_875_VALUE, source_location};
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::thread::yield_;
use crate::lib::tree::{TreeNodeNodeCodeAssemblerVariableImpl, __tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::utility::{PairCodeAssemblerVariableImplConst, make_pair, pair};
use crate::lib::vector::{VectorNodeVector, VectorStrPairI32, vector};
use crate::opaque::ValueTypeNode;
use crate::src::api::api::New;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, cmp_eq_impl_i32_usize, v8_fatal};
use crate::src::base::macros::{Use, arraysize, arraysize_2, bit_cast, use_};
use crate::src::base::platform::platform::OS;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::builtins::constants_table_builder::BuiltinsConstantsTableBuilder;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::code_stub_assembler::{TrustedCast, TrustedCastHeapObject, TrustedCastObject};
use crate::src::codegen::compiler::{CompilationJobStatus, OptimizedCompilationJob, TurbofanCompilationJob};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CallInterfaceDescriptor, FirstInvalidRegisterHelper, FirstInvalidRegisterHelper_2, JSTrampolineDescriptor,
    MAX_REGISTER_PARAMS, StaticCallInterfaceDescriptor,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, can_be_tagged_pointer};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::MachineSignature;
use crate::src::codegen::tnode::{
    BoolT, Float16RawBitsT, Float32T, Float64T, I8x16T, Int32T, Int64T, IntPtrT, IntegralT, JSDispatchHandleT,
    MachineTypeOf, PHI_MACHINE_REPRESENTATION_OF_JS_ANY, PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T, PairT, RawPtrT,
    TNode, Uint16T, Uint32T, Uint64T, Uint8T, UintPtrT, Word32T, Word64T, WordT,
};
use crate::src::common::globals::{
    AllocationType, BranchHint, GotoHint, JS_CALL_CLOSURE_PARAMETER_INDEX, SaveFPRegsMode, StubCallMode,
    js_parameter_count,
};
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::globals::MemoryAccessKind;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{
    AtomicLoadParameters, AtomicStoreParameters, MachineOperatorBuilder, TruncateKind,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{HeapObjectMatcher, Int32Matcher, Int64Matcher, ValueMatcher};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::raw_machine_assembler::{RawMachineAssembler, RawMachineLabel, RawMachineLabelType};
use crate::src::compiler::turbofan_graph::{GraphDecorator, TFGraph};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::logging::{cmp_eq_impl_compilation_job_status, cmp_eq_impl_isize_3};
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::counters::Counters;
use crate::src::numbers::conversions::double_to_smi_integer;
use crate::src::objects::casting;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{GlobalDictionary, NameDictionary, NumberDictionary};
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TrustedFixedArray, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
use crate::src::objects::hash_table::{EphemeronHashTable, NameToIndexHashTable};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_instruction_stream};
use crate::src::objects::hole::TheHole;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_collection::JSMapIterator;
use crate::src::objects::js_function::{JSFunction, JSWrappedFunction};
use crate::src::objects::js_generator::{
    AsyncGeneratorRequest, JSAsyncFunctionObject, JSAsyncGeneratorObject, JSGeneratorObject,
};
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::microtask::Microtask;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::{InterpreterData, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, String};
use crate::src::objects::struct_::{AccessorPair, ForInEnumeratorHolder, Tuple2};
use crate::src::objects::tagged::{TaggedObject, TaggedSmi, Weak};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::union::{
    JSAny, JSAnyNotSmi, JSCallable, JSPrototype, MaybeObject, Number, Numeric, Union, Union3, Union4, UnionHeapObject,
};
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
use crate::src::wasm::wasm_objects::{WasmInternalFunction, WasmTrustedInstanceData};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::ZoneSetCodeAssemblerVariableImpl;
use rt::offset_of;
#[cfg(feature = "builtins")]
use crate::src::base::macros::implicit_cast;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::codegen::tnode::MACHINE_TYPE_OF_VALUE_3;
#[cfg(feature = "builtins")]
use crate::src::ic::accessor_assembler::{CallRuntime, CallRuntimeObject, TailCallRuntime, TailCallRuntimeHeapObject};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::macros::bit_cast_2;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::ExternalPointerHandleT;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::feedback_cell::FeedbackCell;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_collection::JSWeakCollection;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_regexp::RegExpData;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::literal_objects::ArrayBoilerplateDescription;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::trusted_object::TrustedObject;
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_objects::{WasmExportedFunctionData, WasmImportData};
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_containers::CodeAssemblerVariableList;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_code_stub_assembler;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CheckBounds {
    Always,
    DebugOnly,
}

#[inline]
pub unsafe fn needs_bounds_check(check_bounds: CheckBounds) -> bool {
    match check_bounds {
        CheckBounds::Always => true,
        CheckBounds::DebugOnly => false,
    }
}

impl StoreToObjectWriteBarrier {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::None as i32 || number > Self::Full as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StoreToObjectWriteBarrier {
    None,
    Map,
    Full,
}

/// A "public" interface used by components outside of compiler directory to
/// create code objects with TurboFan's backend. This class is mostly a thin
/// shim around the RawMachineAssembler, and its primary job is to ensure that
/// the innards of the RawMachineAssembler and other compiler implementation
/// details don't leak outside of the compiler directory.
///
/// V8 components that need to generate low-level code using this interface
/// should include this header--and this header only--from the compiler
/// directory (this is actually enforced). Since all interesting data
/// structures are forward declared, it's not possible for clients to peek
/// inside the compiler internals.
///
/// In addition to providing isolation between TurboFan and code generation
/// clients, CodeAssembler also provides an abstraction for creating variables
/// and enhanced Label functionality to merge variable values along paths where
/// they have differing values, including loops.
///
/// The CodeAssembler itself is stateless (and instances are expected to be
/// temporary-scoped and short-lived); all its state is encapsulated into
/// a CodeAssemblerState instance.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssembler {
    pub state: *mut CodeAssemblerState,
}
const _: () = assert!(CodeAssembler::TARGET_PARAMETER_INDEX == -1);

/// A scheduler to ensure deterministic builtin compilation regardless of
/// v8_flags.concurrent_builtin_generation.
///
/// Builtin jobs are compiled in three (3) stages: prepare_job, execute_job, and
/// finalize_job.
///
/// prepare_job and finalize_job may allocate on the heap and must run on the
/// main thread. execute_job only allocates in the job's Zone and may run on a
/// helper thread. To ensure deterministic builds, there must be a total order
/// of all heap allocations across all spaces. In other words, there must be a
/// single total order of prepare_job and finalize_job calls.
///
/// This order is enforced by batching according to zone size. For each batch,
///
///   1. In ascending order of job->FinalizeOrder(), call PrepareJob for each
///      job.
///   2. Call ExecuteJob for each job in the batch in any order, possibly in
///      parallel.
///   3. In ascending order of job->FinalizeOrder(), call FinalizeJob for each
///      job.
///
/// Example use:
///
/// BuiltinCompilationScheduler scheduler;
/// scheduler.compile_code(job1);
/// scheduler.compile_code(job2);
/// scheduler.await_and_finalize_current_batch();
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCompilationScheduler {
    pub builtins_installed_count: i32,
    /// The sum of the size of Zones of all queued jobs.
    pub current_batch_zone_size: usize,
    /// Only used when !v8_flags.concurrent_builtin_generation. Used to keep the
    /// allocation order identical between generating builtins concurrently and
    /// non-concurrently for reproducible builds.
    pub main_thread_output_queue: deque<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
}

impl BuiltinCompilationScheduler {
    #[inline]
    pub unsafe fn builtins_installed_count(this: *const Self) -> i32 { (*this).builtins_installed_count }
}

impl rt::Destroy for BuiltinCompilationScheduler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinCompilationScheduler) { BuiltinCompilationScheduler::destroy(this) }
}

// ===========================================================================
// Base Assembler
// ===========================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerCheckedNode<PreviousType, const FROM_TYPED: bool, const ALLOW_DOWNCAST_TO_TRUSTED: bool = false>
{
    pub node: *mut Node,
    pub _of: std::marker::PhantomData<PreviousType>,
}

impl<PreviousType: Copy, const FROM_TYPED: bool, const ALLOW_DOWNCAST_TO_TRUSTED: bool>
    CodeAssemblerCheckedNode<PreviousType, FROM_TYPED, ALLOW_DOWNCAST_TO_TRUSTED>
{
    #[inline]
    pub unsafe fn new(node: *mut Node, p2: *mut CodeAssembler, p3: *const i8) -> Self {
        Self { node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn to_smi_t_node(this: *mut Self) -> TNode<Smi> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl<PreviousType: Copy, const FROM_TYPED: bool> CodeAssemblerCheckedNode<PreviousType, FROM_TYPED> {
    #[inline]
    pub unsafe fn to_native_context_t_node(this: *mut Self) -> TNode<NativeContext> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_fixed_array_t_node(this: *mut Self) -> TNode<FixedArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_number_dictionary_t_node(this: *mut Self) -> TNode<NumberDictionary> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_ordered_hash_map_t_node(this: *mut Self) -> TNode<OrderedHashMap> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_ordered_hash_set_t_node(this: *mut Self) -> TNode<OrderedHashSet> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_allocation_site_t_node(this: *mut Self) -> TNode<AllocationSite> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_async_generator_request_t_node(this: *mut Self) -> TNode<AsyncGeneratorRequest> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_byte_array_t_node(this: *mut Self) -> TNode<ByteArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_cell_t_node(this: *mut Self) -> TNode<Cell> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_closure_feedback_cell_array_t_node(this: *mut Self) -> TNode<ClosureFeedbackCellArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_context_t_node(this: *mut Self) -> TNode<Context> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_data_handler_t_node(this: *mut Self) -> TNode<DataHandler> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_descriptor_array_t_node(this: *mut Self) -> TNode<DescriptorArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_feedback_vector_t_node(this: *mut Self) -> TNode<FeedbackVector> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_fixed_array_base_t_node(this: *mut Self) -> TNode<FixedArrayBase> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_global_dictionary_t_node(this: *mut Self) -> TNode<GlobalDictionary> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_array_t_node(this: *mut Self) -> TNode<JSArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_function_t_node(this: *mut Self) -> TNode<JSFunction> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_object_t_node(this: *mut Self) -> TNode<JSObject> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_primitive_wrapper_t_node(this: *mut Self) -> TNode<JSPrimitiveWrapper> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_promise_t_node(this: *mut Self) -> TNode<JSPromise> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_proxy_t_node(this: *mut Self) -> TNode<JSProxy> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_receiver_t_node(this: *mut Self) -> TNode<JSReceiver> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_regexp_t_node(this: *mut Self) -> TNode<JSRegExp> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_map_t_node(this: *mut Self) -> TNode<Map> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_name_t_node(this: *mut Self) -> TNode<Name> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_name_dictionary_t_node(this: *mut Self) -> TNode<NameDictionary> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_string_t_node(this: *mut Self) -> TNode<String> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_callable_t_node(this: *mut Self) -> TNode<JSCallable> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_any_t_node(this: *mut Self) -> TNode<JSAny> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_wrapped_function_t_node(this: *mut Self) -> TNode<JSWrappedFunction> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_symbol_t_node(this: *mut Self) -> TNode<Symbol> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_array_list_t_node(this: *mut Self) -> TNode<ArrayList> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_heap_object_t_node(this: *mut Self) -> TNode<HeapObject> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_interceptor_info_t_node(this: *mut Self) -> TNode<InterceptorInfo> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_object_t_node(this: *mut Self) -> TNode<Object> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_any_not_smi_t_node(this: *mut Self) -> TNode<JSAnyNotSmi> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_prototype_t_node(this: *mut Self) -> TNode<JSPrototype> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_number_t_node(this: *mut Self) -> TNode<Number> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl<PreviousType: Copy> CodeAssemblerCheckedNode<PreviousType, true> {
    #[inline]
    pub unsafe fn to_fixed_double_array_t_node(this: *mut Self) -> TNode<FixedDoubleArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_accessor_pair_t_node(this: *mut Self) -> TNode<AccessorPair> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_bigint_t_node(this: *mut Self) -> TNode<BigInt> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_for_in_enumerator_holder_t_node(this: *mut Self) -> TNode<ForInEnumeratorHolder> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_function_template_info_t_node(this: *mut Self) -> TNode<FunctionTemplateInfo> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_heap_number_t_node(this: *mut Self) -> TNode<HeapNumber> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_array_buffer_view_t_node(this: *mut Self) -> TNode<JSArrayBufferView> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_typed_array_t_node(this: *mut Self) -> TNode<JSTypedArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_property_array_t_node(this: *mut Self) -> TNode<PropertyArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_property_cell_t_node(this: *mut Self) -> TNode<PropertyCell> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_property_descriptor_object_t_node(this: *mut Self) -> TNode<PropertyDescriptorObject> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_numeric_t_node(this: *mut Self) -> TNode<Numeric> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_weak_fixed_array_t_node(this: *mut Self) -> TNode<WeakFixedArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_seq_one_byte_string_t_node(this: *mut Self) -> TNode<SeqOneByteString> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl<PreviousType: Copy> CodeAssemblerCheckedNode<PreviousType, true, true> {
    #[inline]
    pub unsafe fn to_interpreter_data_t_node(this: *mut Self) -> TNode<InterpreterData> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_wasm_trusted_instance_data_t_node(this: *mut Self) -> TNode<WasmTrustedInstanceData> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl<const FROM_TYPED: bool> CodeAssemblerCheckedNode<Object, FROM_TYPED> {
    #[inline]
    pub unsafe fn to_boolean_t_node(this: *mut Self) -> TNode<Boolean> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_ephemeron_hash_table_t_node(this: *mut Self) -> TNode<EphemeronHashTable> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_array_buffer_t_node(this: *mut Self) -> TNode<JSArrayBuffer> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_async_function_object_t_node(this: *mut Self) -> TNode<JSAsyncFunctionObject> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_async_generator_object_t_node(this: *mut Self) -> TNode<JSAsyncGeneratorObject> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_generator_object_t_node(this: *mut Self) -> TNode<JSGeneratorObject> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_global_proxy_t_node(this: *mut Self) -> TNode<JSGlobalProxy> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_map_iterator_t_node(this: *mut Self) -> TNode<JSMapIterator> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_microtask_t_node(this: *mut Self) -> TNode<Microtask> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_name_to_index_hash_table_t_node(this: *mut Self) -> TNode<NameToIndexHashTable> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_object_boilerplate_description_t_node(this: *mut Self) -> TNode<ObjectBoilerplateDescription> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_regexp_match_info_t_node(this: *mut Self) -> TNode<RegExpMatchInfo> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_scope_info_t_node(this: *mut Self) -> TNode<ScopeInfo> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_shared_function_info_t_node(this: *mut Self) -> TNode<SharedFunctionInfo> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_transition_array_t_node(this: *mut Self) -> TNode<TransitionArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_feedback_vector_union_t_node(this: *mut Self) -> TNode<Union<FeedbackVector, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl<const FROM_TYPED: bool> CodeAssemblerCheckedNode<Object, FROM_TYPED, true> {
    #[inline]
    pub unsafe fn to_bytecode_array_t_node(this: *mut Self) -> TNode<BytecodeArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl<PreviousType: Copy, const FROM_TYPED: bool> CodeAssemblerCheckedNode<PreviousType, FROM_TYPED, true> {
    #[inline]
    pub unsafe fn to_code_t_node(this: *mut Self) -> TNode<Code> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_trusted_fixed_array_t_node(this: *mut Self) -> TNode<TrustedFixedArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_wasm_internal_function_t_node(this: *mut Self) -> TNode<WasmInternalFunction> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

/// Hack for supporting SourceLocation alongside template packs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageWithSourceLocation {
    pub message: *const i8,
    pub loc: SourceLocation,
}

impl MessageWithSourceLocation {
    /// Allow implicit construction, necessary for the hack.
    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new(message: *const i8, loc: SourceLocation) -> Self { Self { message, loc } }
}

impl CodeAssembler {
    #[inline]
    pub unsafe fn new(state: *mut CodeAssemblerState) -> Self { Self { state } }
}

#[cfg(not(feature = "libv8.so"))]
impl BuiltinCompilationScheduler {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            builtins_installed_count: 0,
            current_batch_zone_size: 0,
            main_thread_output_queue:
                deque::<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>::new(),
        }
    }
}

impl CodeAssembler {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn trusted_cast_impl(
        this: *mut Self,
        value: *mut Node,
        location: *const i8,
    ) -> CodeAssemblerCheckedNode<Object, false, true> {
        CodeAssemblerCheckedNode::<Object, false, true>::new(value, this, location)
    }

    #[inline]
    pub unsafe fn trusted_cast_impl_t_node<T: Copy>(
        this: *mut Self,
        value: TNode<T>,
        location: *const i8,
    ) -> CodeAssemblerCheckedNode<T, true, true> {
        CodeAssemblerCheckedNode::<T, true, true>::new(value.to_node_ptr(), this, location)
    }

    #[inline]
    pub unsafe fn unchecked_cast<T: Copy>(this: *mut Self, value: *mut Node) -> TNode<T> {
        TNode::<T>::unchecked_cast(value)
    }

    #[inline]
    pub unsafe fn unchecked_cast_t_node<U: Copy, T: Copy>(this: *mut Self, value: TNode<U>) -> TNode<T> {
        TNode::<T>::unchecked_cast(value.to_node_ptr())
    }

    /// reinterpret_cast<T>(v) has the power to cast even when the type of v is
    /// unrelated to T. Use with care.
    #[inline]
    pub unsafe fn reinterpret_cast<T: Copy>(this: *mut Self, value: *mut Node) -> TNode<T> {
        TNode::<T>::unchecked_cast(value)
    }

    #[inline]
    pub unsafe fn cast_t_node<T: Copy>(
        this: *mut Self,
        value: TNode<T>,
        location: *const i8,
    ) -> CodeAssemblerCheckedNode<T, true> {
        <CodeAssemblerCheckedNode<T, true>>::new(value.to_node_ptr(), this, location)
    }

    /// Since TrustedCasts are inherently unsafe the "legitimation" shall document
    /// the reasoning behind its safe use.
    #[inline]
    pub unsafe fn trusted_cast<U: Copy>(
        this: *mut Self,
        value: TNode<U>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<Code> {
        CodeAssemblerCheckedNode::<U, true, true>::to_code_t_node(&mut Self::trusted_cast_impl_t_node::<U>(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn trusted_cast_interpreter_data<U: Copy>(
        this: *mut Self,
        value: TNode<U>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<InterpreterData> {
        CodeAssemblerCheckedNode::<U, true, true>::to_interpreter_data_t_node(&mut Self::trusted_cast_impl_t_node::<U>(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn trusted_cast_wasm_trusted_instance_data<U: Copy>(
        this: *mut Self,
        value: TNode<U>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<WasmTrustedInstanceData> {
        CodeAssemblerCheckedNode::<U, true, true>::to_wasm_trusted_instance_data_t_node(
            &mut Self::trusted_cast_impl_t_node::<U>(this, value, location),
        )
    }

    #[inline]
    pub unsafe fn smi_constant(this: *mut Self, value: u32) -> TNode<Smi> { Self::smi_constant_i32(this, value as i32) }

    #[inline]
    pub unsafe fn heap_constant_no_hole<Type: Copy>(this: *mut Self, object: Handle<Type>) -> TNode<Type> {
        Self::unchecked_cast_t_node::<HeapObject, Type>(
            this,
            Self::untyped_heap_constant_no_hole(this, Handle::<HeapObject>::from_handle::<Type>(object)),
        )
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<T>
    where
        Self: TrustedCast<T>,
    {
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <Self as TrustedCast<T>>::trusted_cast(
            this,
            Self::untyped_parameter(this, value),
            c"TODO: Should we check parameters?".as_ptr(),
            message_dup,
        )
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(this: *mut Self, value: i32) -> TNode<T> {
        Self::unchecked_cast::<T>(this, Self::untyped_parameter(this, value))
    }

    #[inline]
    pub unsafe fn comment(this: *mut Self, message: MessageWithSourceLocation, args: *mut *const i8) {
        if !FlagValues::CODE_COMMENTS.to_bool() {
            return;
        }
        rt::object!(s = ostringstream::construct());
        use_!(
            Use::new::<ostream>(print_str(s as *mut ostream, message.message)),
            Use::new::<ostream>(print_str(s as *mut ostream, *args))
        );
        if message.loc.to_bool() {
            {
                rt::temp!(t, string);
                print_string(print_str(s as *mut ostream, c" - ".as_ptr()), {
                    SourceLocation::to_string(t.p(), &raw const message.loc);
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, string);
            ostringstream::str_move(t.p(), s);
            Self::emit_comment(this, t.live());
        }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn load_with_offset<Type: Copy>(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Type> {
        Self::unchecked_cast::<Type>(
            this,
            Self::load_machine_type_with_offset(this, MACHINE_TYPE_OF_VALUE_3, base, offset.to_node_ptr()),
        )
    }

    /// Projections
    #[inline]
    pub unsafe fn projection<T1: Copy, T2: Copy, T: Copy, const INDEX: i32>(
        this: *mut Self,
        value: TNode<PairT<T1, T2>>,
    ) -> TNode<T> {
        Self::unchecked_cast::<T>(this, Self::projection_i32(this, INDEX, value.to_node_ptr()))
    }

    /// Calls
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_function_id<T: Copy, U: Copy, T_2: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
    ) -> TNode<T_2>
    where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
    {
        Self::unchecked_cast::<T_2>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
                ]),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_function_id_2<T: Copy, T_2: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
    ) -> TNode<T_2>
    where
        TNode<Object>: New<TNode<T>, T>,
    {
        Self::unchecked_cast::<T_2>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                    implicit_cast::<Object>(args_2),
                ]),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_object_t_node<T: Copy, U: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<Object>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
    {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
                    implicit_cast::<Object>(args_3),
                ]),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_t_node<T: Copy, U: Copy, V: Copy, W: Copy, T_2: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
    ) -> TNode<T_2>
    where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V> + New<TNode<W>, W>,
    {
        Self::unchecked_cast::<T_2>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<V>, V>>::new(args_3)),
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<W>, W>>::new(args_4)),
                ]),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_object_function_id_t_node<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<Object>,
        args_4: TNode<V>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V>,
    {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<V>, V>>::new(args_4)),
                ]),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_object_function_id<T: Copy, T_2: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
    ) -> TNode<T_2>
    where
        TNode<Object>: New<TNode<T>, T>,
    {
        Self::unchecked_cast::<T_2>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args))]),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_object_object<T: Copy, T_2: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> TNode<T_2>
    where
        TNode<Object>: New<TNode<T>, T>,
    {
        Self::unchecked_cast::<T_2>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                    implicit_cast::<Object>(args_2),
                    implicit_cast::<Object>(args_3),
                ]),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_t_node_object<T: Copy, U: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
        args_3: TNode<U>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
    {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                    implicit_cast::<Object>(args_2),
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<U>, U>>::new(args_3)),
                ]),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_function_id_object<T: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<T>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<T>, T>,
    {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args_2)),
                ]),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_t_node_object_2<T: Copy, U: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<T>,
        args_4: TNode<U>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
    {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_2),
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args_3)),
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<U>, U>>::new(args_4)),
                ]),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_function_id_3<T: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) -> TNode<T> {
        Self::unchecked_cast::<T>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[implicit_cast::<Object>(args), implicit_cast::<Object>(args_2)]),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_object_function_id_2<T: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
    ) -> TNode<T> {
        Self::unchecked_cast::<T>(
            this,
            Self::call_runtime_impl(this, function, context, initializer_list::of(&[implicit_cast::<Object>(args)])),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_t_node_t_node<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V>,
    {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<V>, V>>::new(args_3)),
                ]),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_tagged_index_js_any<T: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<Object>,
        args_3: TNode<TaggedIndex>,
        args_4: TNode<T>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<T>, T>,
    {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args)),
                    implicit_cast::<Object>(args_2),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_3)),
                    implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args_4)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime<T: Copy>(this: *mut Self, function: FunctionId, context: TNode<Object>) -> TNode<T> {
        Self::unchecked_cast::<T>(
            this,
            Self::call_runtime_impl(this, function, context, initializer_list::<TNode<Object>>::new()),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime<T: Copy, U: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
    ) where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
    {
        let argc: i32 = 2;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_t_node_t_node_t_node<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
    ) where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V> + New<TNode<W>, W>,
    {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<V>, V>>::new(args_3)),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<W>, W>>::new(args_4)),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_object_t_node_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
    ) where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V> + New<TNode<W>, W>,
    {
        let argc: i32 = 6;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(args_3),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<U>, U>>::new(args_4)),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<V>, V>>::new(args_5)),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<W>, W>>::new(args_6)),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_t_node_t_node_object<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
        args_3: TNode<U>,
        args_4: TNode<V>,
    ) where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V>,
    {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<U>, U>>::new(args_3)),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<V>, V>>::new(args_4)),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_function_id_t_node<T: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
    ) where
        TNode<Object>: New<TNode<T>, T>,
    {
        let argc: i32 = 2;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast::<Object>(args_2),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_object_function_id<T: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
    ) where
        TNode<Object>: New<TNode<T>, T>,
    {
        let argc: i32 = 1;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args))]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_t_node_object_2<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<T>,
        args_3: TNode<U>,
        args_4: TNode<V>,
        args_5: TNode<Object>,
    ) where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V>,
    {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args_2)),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<U>, U>>::new(args_3)),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<V>, V>>::new(args_4)),
                implicit_cast::<Object>(args_5),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_t_node_object<T: Copy, U: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<T>,
        args_3: TNode<U>,
    ) where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
    {
        let argc: i32 = 3;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args_2)),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<U>, U>>::new(args_3)),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_t_node_t_node<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V>,
    {
        let argc: i32 = 3;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<V>, V>>::new(args_3)),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_object_object<T: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) where
        TNode<Object>: New<TNode<T>, T>,
    {
        let argc: i32 = 3;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(args_3),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_object_t_node<T: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<T>,
        args_3: TNode<Object>,
    ) where
        TNode<Object>: New<TNode<T>, T>,
    {
        let argc: i32 = 3;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args_2)),
                implicit_cast::<Object>(args_3),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_t_node_js_any<T: Copy>(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<Object>,
        args_3: TNode<T>,
    ) where
        TNode<Object>: New<TNode<T>, T>,
    {
        let argc: i32 = 3;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(<TNode<Object> as New<TNode<T>, T>>::new(args_3)),
            ]),
        );
    }

    ///
    /// If context passed to call_builtin is nullptr, it won't be passed to the
    /// builtin.
    #[inline]
    pub unsafe fn call_builtin<T: Copy, U: Copy, T_2: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
    ) -> TNode<T_2> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        let call = Self::call_stub_code::<T, U, T_2>(this, &callable.descriptor(), target, context, args, args_2);
        if maybe_needs_switch {
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_object<T: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
    ) -> TNode<Object> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        let call = Self::call_stub_object::<T>(this, &callable.descriptor(), target, context, args);
        if maybe_needs_switch {
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_t_node_object<T: Copy, U: Copy, V: Copy, T_2: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) -> TNode<T_2> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        let call = Self::call_stub_call_interface_descriptor::<T, U, V, T_2>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_2,
            args_3,
        );
        if maybe_needs_switch {
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_t_node_builtin<T: Copy, U: Copy, V: Copy, W: Copy, T_2: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
    ) -> TNode<T_2> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        let call = Self::call_stub::<T, U, V, W, T_2>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
        );
        if maybe_needs_switch {
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_t_node_t_node<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, T_2: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
        args_5: TNode<X>,
    ) -> TNode<T_2> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        let call = Self::call_stub_t_node::<T, U, V, W, X, T_2>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        if maybe_needs_switch {
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_t_node_t_node_object<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
    ) -> TNode<Object> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        let call = Self::call_stub_t_node_object::<T, U, V, W>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        if maybe_needs_switch {
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn tail_call_builtin_t_node_t_node<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_call_interface_descriptor::<T, U, V>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_t_node_object<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
        args_5: TNode<X>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub::<T, U, V, W, X>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_builtin<T: Copy, U: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_code::<T, U>(this, &callable.descriptor(), target, context, args, args_2);
    }

    #[inline]
    pub unsafe fn tail_call_builtin_object<T: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_object::<T>(this, &callable.descriptor(), target, context, args);
    }

    #[inline]
    pub unsafe fn tail_call_builtin<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_t_node_t_node::<T, U, V, W>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_t_node_builtin<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
        args_3: TNode<U>,
        args_4: TNode<V>,
        args_5: TNode<W>,
        args_6: TNode<X>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_t_node_object::<T, U, V, W, X>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
    }

    //
    // If context passed to call_stub is nullptr, it won't be passed to the stub.

    #[inline]
    pub unsafe fn call_stub_code<T: Copy, U: Copy, T_2: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
    ) -> TNode<T_2> {
        Self::unchecked_cast::<T_2>(
            this,
            Self::call_stub_r::<T, U>(
                this,
                StubCallMode::CallCodeObject,
                descriptor,
                TNode::<Object>::from_t_node_code(target),
                context,
                args,
                args_2,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_stub_object<T: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_object::<T>(
                this,
                StubCallMode::CallCodeObject,
                descriptor,
                TNode::<Object>::from_t_node_code(target),
                context,
                args,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_stub_call_interface_descriptor<T: Copy, U: Copy, V: Copy, T_2: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) -> TNode<T_2> {
        Self::unchecked_cast::<T_2>(
            this,
            Self::call_stub_r_call_interface_descriptor::<T, U, V>(
                this,
                StubCallMode::CallCodeObject,
                descriptor,
                TNode::<Object>::from_t_node_code(target),
                context,
                args,
                args_2,
                args_3,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_stub<T: Copy, U: Copy, V: Copy, W: Copy, T_2: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
    ) -> TNode<T_2> {
        Self::unchecked_cast::<T_2>(
            this,
            Self::call_stub_r_stub_call_mode::<T, U, V, W>(
                this,
                StubCallMode::CallCodeObject,
                descriptor,
                TNode::<Object>::from_t_node_code(target),
                context,
                args,
                args_2,
                args_3,
                args_4,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_stub_t_node<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, T_2: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
        args_5: TNode<X>,
    ) -> TNode<T_2> {
        Self::unchecked_cast::<T_2>(
            this,
            Self::call_stub_r_t_node_t_node::<T, U, V, W, X>(
                this,
                StubCallMode::CallCodeObject,
                descriptor,
                TNode::<Object>::from_t_node_code(target),
                context,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_stub_t_node_object<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_t_node_object::<T, U, V, W>(
                this,
                StubCallMode::CallCodeObject,
                descriptor,
                TNode::<Object>::from_t_node_code(target),
                context,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
            ),
        )
    }

    #[inline]
    pub unsafe fn tail_call_stub_call_interface_descriptor<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) {
        Self::tail_call_stub_impl(
            this,
            descriptor,
            target,
            context,
            initializer_list::of(&[args.to_node_ptr(), args_2.to_node_ptr(), args_3.to_node_ptr()]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
        args_5: TNode<X>,
    ) {
        Self::tail_call_stub_impl(
            this,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub_code<T: Copy, U: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
    ) {
        Self::tail_call_stub_impl(
            this,
            descriptor,
            target,
            context,
            initializer_list::of(&[args.to_node_ptr(), args_2.to_node_ptr()]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub_object<T: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
    ) {
        Self::tail_call_stub_impl(this, descriptor, target, context, initializer_list::of(&[args.to_node_ptr()]));
    }

    #[inline]
    pub unsafe fn tail_call_stub_t_node_t_node<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
    ) {
        Self::tail_call_stub_impl(
            this,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub_t_node_object<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
        args_3: TNode<U>,
        args_4: TNode<V>,
        args_5: TNode<W>,
        args_6: TNode<X>,
    ) {
        Self::tail_call_stub_impl(
            this,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_then_bytecode_dispatch_builtin<T: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: *mut Node,
        args: TNode<JSAny>,
        args_2: TNode<Word32T>,
        args_3: TNode<T>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_then_bytecode_dispatch_impl(
            this,
            &callable.descriptor(),
            target.to_node_ptr(),
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_then_bytecode_dispatch_node<T: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: *mut Node,
        args: TNode<JSAny>,
        args_2: TNode<Word32T>,
        args_3: TNode<T>,
        args_4: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_then_bytecode_dispatch_impl(
            this,
            &callable.descriptor(),
            target.to_node_ptr(),
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_then_bytecode_dispatch<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: *mut Node,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_then_bytecode_dispatch_impl(
            this,
            &callable.descriptor(),
            target.to_node_ptr(),
            context,
            initializer_list::of(&[args.to_node_ptr(), args_2.to_node_ptr(), args_3.to_node_ptr()]),
        );
    }

    /// LINT.IfChange
    /// Call the given JavaScript callable through one of the JS Call builtins.
    #[inline]
    pub unsafe fn call_js_builtin_<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<JSAny>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) -> TNode<JSAny> {
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {call_builtin} for example.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(3);
        let arity = Self::int32_constant(this, argc);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        <CodeAssemblerCheckedNode<Object, false>>::to_js_any_t_node(&mut Self::cast(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::<Object>::from_t_node_code(target),
                TNode::<Object>::from_t_node_context(context),
                function,
                optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                arity,
                optional::<TNode<JSDispatchHandleT>>::from_nullopt_t(NULLOPT),
                initializer_list::of(&[
                    receiver.to_node_ptr(),
                    args.to_node_ptr(),
                    args_2.to_node_ptr(),
                    args_3.to_node_ptr(),
                ]),
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn call_js_context<T: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<JSAny>,
        args: TNode<T>,
        args_2: TNode<T>,
    ) -> TNode<JSAny> {
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {call_builtin} for example.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(2);
        let arity = Self::int32_constant(this, argc);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        <CodeAssemblerCheckedNode<Object, false>>::to_js_any_t_node(&mut Self::cast(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::<Object>::from_t_node_code(target),
                TNode::<Object>::from_t_node_context(context),
                function,
                optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                arity,
                optional::<TNode<JSDispatchHandleT>>::from_nullopt_t(NULLOPT),
                initializer_list::of(&[receiver.to_node_ptr(), args.to_node_ptr(), args_2.to_node_ptr()]),
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn call_js<T: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<JSAny>,
        args: TNode<T>,
    ) -> TNode<JSAny> {
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {call_builtin} for example.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(1);
        let arity = Self::int32_constant(this, argc);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        <CodeAssemblerCheckedNode<Object, false>>::to_js_any_t_node(&mut Self::cast(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::<Object>::from_t_node_code(target),
                TNode::<Object>::from_t_node_context(context),
                function,
                optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                arity,
                optional::<TNode<JSDispatchHandleT>>::from_nullopt_t(NULLOPT),
                initializer_list::of(&[receiver.to_node_ptr(), args.to_node_ptr()]),
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn call_js_t_node<T: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<JSAny>,
        args: TNode<T>,
        args_2: TNode<T>,
        args_3: TNode<T>,
        args_4: TNode<T>,
    ) -> TNode<JSAny> {
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {call_builtin} for example.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(4);
        let arity = Self::int32_constant(this, argc);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        <CodeAssemblerCheckedNode<Object, false>>::to_js_any_t_node(&mut Self::cast(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::<Object>::from_t_node_code(target),
                TNode::<Object>::from_t_node_context(context),
                function,
                optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                arity,
                optional::<TNode<JSDispatchHandleT>>::from_nullopt_t(NULLOPT),
                initializer_list::of(&[
                    receiver.to_node_ptr(),
                    args.to_node_ptr(),
                    args_2.to_node_ptr(),
                    args_3.to_node_ptr(),
                    args_4.to_node_ptr(),
                ]),
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Call to a C function.
    #[inline]
    pub unsafe fn call_c_function_machine_type_pair_machine_type_optional<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, TNode<T>>,
        cargs_2: pair<MachineType, TNode<U>>,
        cargs_3: pair<MachineType, TNode<V>>,
        cargs_4: pair<MachineType, TNode<W>>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, *mut Node>::from_pair_copy::<T>(cargs),
                pair::<MachineType, *mut Node>::from_pair_copy::<U>(cargs_2),
                pair::<MachineType, *mut Node>::from_pair_copy::<V>(cargs_3),
                pair::<MachineType, *mut Node>::from_pair_copy::<W>(cargs_4),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, TNode<T>>,
        cargs_2: pair<MachineType, TNode<U>>,
        cargs_3: pair<MachineType, TNode<V>>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, *mut Node>::from_pair_copy::<T>(cargs),
                pair::<MachineType, *mut Node>::from_pair_copy::<U>(cargs_2),
                pair::<MachineType, *mut Node>::from_pair_copy::<V>(cargs_3),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_pair_node<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, TNode<T>>,
        cargs_2: pair<MachineType, TNode<U>>,
        cargs_3: pair<MachineType, TNode<V>>,
        cargs_4: pair<MachineType, TNode<W>>,
        cargs_5: pair<MachineType, TNode<X>>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, *mut Node>::from_pair_copy::<T>(cargs),
                pair::<MachineType, *mut Node>::from_pair_copy::<U>(cargs_2),
                pair::<MachineType, *mut Node>::from_pair_copy::<V>(cargs_3),
                pair::<MachineType, *mut Node>::from_pair_copy::<W>(cargs_4),
                pair::<MachineType, *mut Node>::from_pair_copy::<X>(cargs_5),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_optional<T: Copy>(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, TNode<T>>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            initializer_list::of(&[pair::<MachineType, *mut Node>::from_pair_copy::<T>(cargs)]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_pair_machine_type_pair_node<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
    >(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, TNode<ExternalReference>>,
        cargs_2: pair<MachineType, TNode<T>>,
        cargs_3: pair<MachineType, TNode<U>>,
        cargs_4: pair<MachineType, TNode<V>>,
        cargs_5: pair<MachineType, TNode<W>>,
        cargs_6: pair<MachineType, TNode<X>>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, *mut Node>::from_pair_copy::<ExternalReference>(cargs),
                pair::<MachineType, *mut Node>::from_pair_copy::<T>(cargs_2),
                pair::<MachineType, *mut Node>::from_pair_copy::<U>(cargs_3),
                pair::<MachineType, *mut Node>::from_pair_copy::<V>(cargs_4),
                pair::<MachineType, *mut Node>::from_pair_copy::<W>(cargs_5),
                pair::<MachineType, *mut Node>::from_pair_copy::<X>(cargs_6),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_node<T: Copy, U: Copy>(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, TNode<T>>,
        cargs_2: pair<MachineType, TNode<U>>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, *mut Node>::from_pair_copy::<T>(cargs),
                pair::<MachineType, *mut Node>::from_pair_copy::<U>(cargs_2),
            ]),
        )
    }

    /// Call to a C function, while saving/restoring caller registers.
    #[inline]
    pub unsafe fn call_c_function_with_caller_saved_registers_machine_type<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        mode: SaveFPRegsMode,
        cargs: pair<MachineType, TNode<T>>,
        cargs_2: pair<MachineType, TNode<U>>,
        cargs_3: pair<MachineType, TNode<V>>,
    ) -> *mut Node {
        Self::call_c_function_with_caller_saved_registers(
            this,
            function,
            return_type,
            mode,
            initializer_list::of(&[
                pair::<MachineType, *mut Node>::from_pair_copy::<T>(cargs),
                pair::<MachineType, *mut Node>::from_pair_copy::<U>(cargs_2),
                pair::<MachineType, *mut Node>::from_pair_copy::<V>(cargs_3),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r<T: Copy, U: Copy>(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[args.to_node_ptr(), args_2.to_node_ptr()]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_object<T: Copy>(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<T>,
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[args.to_node_ptr()]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_call_interface_descriptor<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[args.to_node_ptr(), args_2.to_node_ptr(), args_3.to_node_ptr()]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_stub_call_mode<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_t_node_t_node<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
        args_5: TNode<X>,
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_t_node_object<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
            ]),
        )
    }

    pub unsafe fn atomic_load64<Type: Copy>(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Type> {
        Self::unchecked_cast::<Type>(
            this,
            RawMachineAssembler::atomic_load64(
                Self::raw_assembler(this),
                AtomicLoadParameters::new(MachineType::Uint64(), order, MemoryAccessKind::Normal),
                base.to_node_ptr(),
                offset.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn atomic_add64<Type: Copy>(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        Self::unchecked_cast::<Type>(
            this,
            RawMachineAssembler::atomic_add64(
                Self::raw_assembler(this),
                base.to_node_ptr(),
                offset.to_node_ptr(),
                value.to_node_ptr(),
                value_high.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn atomic_sub64<Type: Copy>(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        Self::unchecked_cast::<Type>(
            this,
            RawMachineAssembler::atomic_sub64(
                Self::raw_assembler(this),
                base.to_node_ptr(),
                offset.to_node_ptr(),
                value.to_node_ptr(),
                value_high.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn atomic_and64<Type: Copy>(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        Self::unchecked_cast::<Type>(
            this,
            RawMachineAssembler::atomic_and64(
                Self::raw_assembler(this),
                base.to_node_ptr(),
                offset.to_node_ptr(),
                value.to_node_ptr(),
                value_high.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn atomic_or64<Type: Copy>(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        Self::unchecked_cast::<Type>(
            this,
            RawMachineAssembler::atomic_or64(
                Self::raw_assembler(this),
                base.to_node_ptr(),
                offset.to_node_ptr(),
                value.to_node_ptr(),
                value_high.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn atomic_xor64<Type: Copy>(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        Self::unchecked_cast::<Type>(
            this,
            RawMachineAssembler::atomic_xor64(
                Self::raw_assembler(this),
                base.to_node_ptr(),
                offset.to_node_ptr(),
                value.to_node_ptr(),
                value_high.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn atomic_exchange64<Type: Copy>(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        Self::unchecked_cast::<Type>(
            this,
            RawMachineAssembler::atomic_exchange64(
                Self::raw_assembler(this),
                base.to_node_ptr(),
                offset.to_node_ptr(),
                value.to_node_ptr(),
                value_high.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn atomic_compare_exchange64<Type: Copy>(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
        old_value: TNode<UintPtrT>,
        new_value: TNode<UintPtrT>,
        old_value_high: TNode<UintPtrT>,
        new_value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        // This uses uint64() intentionally: atomic_compare_exchange is not implemented
        // for int64(), which is fine because the machine instruction only cares
        // about words.
        Self::unchecked_cast::<Type>(
            this,
            RawMachineAssembler::atomic_compare_exchange64(
                Self::raw_assembler(this),
                base.to_node_ptr(),
                offset.to_node_ptr(),
                old_value.to_node_ptr(),
                old_value_high.to_node_ptr(),
                new_value.to_node_ptr(),
                new_value_high.to_node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn cast(
        this: *mut Self,
        value: *mut Node,
        location: *const i8,
    ) -> CodeAssemblerCheckedNode<Object, false> {
        <CodeAssemblerCheckedNode<Object, false>>::new(value, this, location)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint64_constant(this: *mut Self, value: usize) -> TNode<Uint64T> {
        Self::unsigned_word64_t(
            this,
            TNode::<Word64T>::from_t_node_int64_t(Self::int64_constant(
                this,
                bit_cast::<usize, isize>(&raw const value),
            )),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn unique_uint32_constant(this: *mut Self, value: i32) -> TNode<Uint32T> {
        Self::unsigned(
            this,
            TNode::<Word32T>::from_t_node_int32_t(Self::unique_int32_constant(
                this,
                bit_cast_2::<i32>(&raw const value),
            )),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint32_constant(this: *mut Self, value: u32) -> TNode<Uint32T> {
        Self::unsigned(
            this,
            TNode::<Word32T>::from_t_node_int32_t(Self::int32_constant(this, bit_cast::<u32, i32>(&raw const value))),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint64_high_word_constant(this: *mut Self, value: usize) -> TNode<Uint32T> {
        Self::uint32_constant(this, (value >> 32) as u32)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint64_high_word_constant_no_low_word(this: *mut Self, value: usize) -> TNode<Uint32T> {
        Self::uint64_high_word_constant(this, value)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint64_low_word_constant(this: *mut Self, value: usize) -> TNode<Uint32T> {
        Self::uint32_constant(this, value as u32)
    }

    #[inline]
    pub unsafe fn uint_ptr_constant(this: *mut Self, value: usize) -> TNode<UintPtrT> {
        Self::unsigned_word_t(
            this,
            TNode::<WordT>::from_t_node_int_ptr_t(Self::int_ptr_constant(
                this,
                bit_cast::<usize, isize>(&raw const value),
            )),
        )
    }

    #[inline]
    pub unsafe fn unique_uint_ptr_constant(this: *mut Self, value: usize) -> TNode<UintPtrT> {
        Self::unsigned_word_t(
            this,
            TNode::<WordT>::from_t_node_int_ptr_t(Self::unique_int_ptr_constant(
                this,
                bit_cast::<usize, isize>(&raw const value),
            )),
        )
    }

    #[inline]
    pub unsafe fn pointer_constant(this: *mut Self, value: *mut rt::c_void) -> TNode<RawPtrT> {
        Self::reinterpret_cast::<RawPtrT>(this, Self::int_ptr_constant(this, value as usize as isize).to_node_ptr())
    }

    #[inline]
    pub unsafe fn heap_constant_maybe_hole(this: *mut Self, object: Handle<HeapObject>) -> TNode<HeapObject> {
        Self::unchecked_cast_t_node::<HeapObject, HeapObject>(
            this,
            Self::untyped_heap_constant_maybe_hole(this, object),
        )
    }

    #[inline]
    pub unsafe fn int32_true_constant(this: *mut Self) -> TNode<BoolT> {
        Self::reinterpret_cast::<BoolT>(this, Self::int32_constant(this, 1).to_node_ptr())
    }

    #[inline]
    pub unsafe fn int32_false_constant(this: *mut Self) -> TNode<BoolT> {
        Self::reinterpret_cast::<BoolT>(this, Self::int32_constant(this, 0).to_node_ptr())
    }

    #[inline]
    pub unsafe fn bool_constant(this: *mut Self, value: bool) -> TNode<BoolT> {
        if value { Self::int32_true_constant(this) } else { Self::int32_false_constant(this) }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn external_pointer_handle_null_constant(this: *mut Self) -> TNode<ExternalPointerHandleT> {
        Self::reinterpret_cast::<ExternalPointerHandleT>(this, Self::uint32_constant(this, 0).to_node_ptr())
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn signed(this: *mut Self, x: TNode<Word32T>) -> TNode<Int32T> {
        Self::unchecked_cast_t_node::<Word32T, Int32T>(this, x)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn signed_word64_t(this: *mut Self, x: TNode<Word64T>) -> TNode<Int64T> {
        Self::unchecked_cast_t_node::<Word64T, Int64T>(this, x)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn signed_word_t(this: *mut Self, x: TNode<WordT>) -> TNode<IntPtrT> {
        Self::unchecked_cast_t_node::<WordT, IntPtrT>(this, x)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn unsigned(this: *mut Self, x: TNode<Word32T>) -> TNode<Uint32T> {
        Self::unchecked_cast_t_node::<Word32T, Uint32T>(this, x)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn unsigned_word64_t(this: *mut Self, x: TNode<Word64T>) -> TNode<Uint64T> {
        Self::unchecked_cast_t_node::<Word64T, Uint64T>(this, x)
    }

    #[inline]
    pub unsafe fn unsigned_word_t(this: *mut Self, x: TNode<WordT>) -> TNode<UintPtrT> {
        Self::unchecked_cast_t_node::<WordT, UintPtrT>(this, x)
    }

    pub const TARGET_PARAMETER_INDEX: i32 = JS_CALL_CLOSURE_PARAMETER_INDEX;

    #[inline]
    pub unsafe fn parameter_context(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Context> {
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_context_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn bind_code_assembler_exception_handler_label(
        this: *mut Self,
        label: *mut CodeAssemblerExceptionHandlerLabel,
        phis: *mut TNode<JSAny>,
    ) {
        Self::bind(
            this,
            CodeAssemblerParameterizedLabelBase::plain_label(label as *mut CodeAssemblerParameterizedLabelBase),
        );
        CodeAssemblerExceptionHandlerLabel::create_phis(label, phis);
    }

    #[inline]
    pub unsafe fn load_raw_ptr_t(this: *mut Self, base: *mut Node) -> TNode<RawPtrT> {
        Self::unchecked_cast::<RawPtrT>(this, Self::load_machine_type(this, MachineTypeOf::<RawPtrT>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_with_offset_raw_ptr_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<RawPtrT> {
        Self::unchecked_cast::<RawPtrT>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf::<RawPtrT>::VALUE, base, offset.to_node_ptr()),
        )
    }

    pub unsafe fn atomic_add_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode<Word32T> {
        Self::atomic_add(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_sub_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode<Word32T> {
        Self::atomic_sub(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_and_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode<Word32T> {
        Self::atomic_and(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_or_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode<Word32T> {
        Self::atomic_or(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_xor_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode<Word32T> {
        Self::atomic_xor(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    #[inline]
    pub unsafe fn word_shr(this: *mut Self, left: TNode<UintPtrT>, right: TNode<IntegralT>) -> TNode<UintPtrT> {
        Self::unsigned_word_t(this, Self::word_shr_word_t(this, TNode::<WordT>::from_t_node_uint_ptr_t(left), right))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word_sar(this: *mut Self, left: TNode<IntPtrT>, right: TNode<IntegralT>) -> TNode<IntPtrT> {
        Self::signed_word_t(this, Self::word_sar_word_t(this, TNode::<WordT>::from_t_node_int_ptr_t(left), right))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word_shl(this: *mut Self, left: TNode<IntPtrT>, right: TNode<IntegralT>) -> TNode<IntPtrT> {
        Self::signed_word_t(this, Self::word_shl_word_t(this, TNode::<WordT>::from_t_node_int_ptr_t(left), right))
    }

    #[inline]
    pub unsafe fn word_shl_uint_ptr_t(
        this: *mut Self,
        left: TNode<UintPtrT>,
        right: TNode<IntegralT>,
    ) -> TNode<UintPtrT> {
        Self::unsigned_word_t(this, Self::word_shl_word_t(this, TNode::<WordT>::from_t_node_uint_ptr_t(left), right))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_shl(this: *mut Self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        Self::signed(
            this,
            Self::word32_shl_word32_t(
                this,
                TNode::<Word32T>::from_t_node_int32_t(left),
                TNode::<Word32T>::from_t_node_int32_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_shl_uint32_t(this: *mut Self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        Self::unsigned(
            this,
            Self::word32_shl_word32_t(
                this,
                TNode::<Word32T>::from_t_node_uint32_t(left),
                TNode::<Word32T>::from_t_node_uint32_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_shr(this: *mut Self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        Self::unsigned(
            this,
            Self::word32_shr_word32_t(
                this,
                TNode::<Word32T>::from_t_node_uint32_t(left),
                TNode::<Word32T>::from_t_node_uint32_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_sar(this: *mut Self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        Self::signed(
            this,
            Self::word32_sar_word32_t(
                this,
                TNode::<Word32T>::from_t_node_int32_t(left),
                TNode::<Word32T>::from_t_node_int32_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word64_shl(this: *mut Self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::unsigned_word64_t(
            this,
            Self::word64_shl_word64_t(
                this,
                TNode::<Word64T>::from_t_node_uint64_t(left),
                TNode::<Word64T>::from_t_node_uint64_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word64_shr(this: *mut Self, left: TNode<Int64T>, right: TNode<Uint64T>) -> TNode<Int64T> {
        Self::signed_word64_t(
            this,
            Self::word64_shr_word64_t(
                this,
                TNode::<Word64T>::from_t_node_int64_t(left),
                TNode::<Word64T>::from_t_node_uint64_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word64_shr_uint64_t(this: *mut Self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::unsigned_word64_t(
            this,
            Self::word64_shr_word64_t(
                this,
                TNode::<Word64T>::from_t_node_uint64_t(left),
                TNode::<Word64T>::from_t_node_uint64_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word64_sar(this: *mut Self, left: TNode<Int64T>, right: TNode<Int64T>) -> TNode<Int64T> {
        Self::signed_word64_t(
            this,
            Self::word64_sar_word64_t(
                this,
                TNode::<Word64T>::from_t_node_int64_t(left),
                TNode::<Word64T>::from_t_node_int64_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word64_and(this: *mut Self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::unsigned_word64_t(
            this,
            Self::word64_and_word64_t(
                this,
                TNode::<Word64T>::from_t_node_uint64_t(left),
                TNode::<Word64T>::from_t_node_uint64_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word64_xor(this: *mut Self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::unsigned_word64_t(
            this,
            Self::word64_xor_word64_t(
                this,
                TNode::<Word64T>::from_t_node_uint64_t(left),
                TNode::<Word64T>::from_t_node_uint64_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word64_not(this: *mut Self, value: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::unsigned_word64_t(this, Self::word64_not_word64_t(this, TNode::<Word64T>::from_t_node_uint64_t(value)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word_and(this: *mut Self, left: TNode<IntPtrT>, right: TNode<IntPtrT>) -> TNode<IntPtrT> {
        Self::signed_word_t(
            this,
            Self::word_and_word_t(
                this,
                TNode::<WordT>::from_t_node_int_ptr_t(left),
                TNode::<WordT>::from_t_node_int_ptr_t(right),
            ),
        )
    }

    #[inline]
    pub unsafe fn word_and_uint_ptr_t(
        this: *mut Self,
        left: TNode<UintPtrT>,
        right: TNode<UintPtrT>,
    ) -> TNode<UintPtrT> {
        Self::unsigned_word_t(
            this,
            Self::word_and_word_t(
                this,
                TNode::<WordT>::from_t_node_uint_ptr_t(left),
                TNode::<WordT>::from_t_node_uint_ptr_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_and(this: *mut Self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        Self::signed(
            this,
            Self::word32_and_word32_t_word32_t(
                this,
                TNode::<Word32T>::from_t_node_int32_t(left),
                TNode::<Word32T>::from_t_node_int32_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_and_uint32_t(this: *mut Self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        Self::unsigned(
            this,
            Self::word32_and_word32_t_word32_t(
                this,
                TNode::<Word32T>::from_t_node_uint32_t(left),
                TNode::<Word32T>::from_t_node_uint32_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word_or(this: *mut Self, left: TNode<IntPtrT>, right: TNode<IntPtrT>) -> TNode<IntPtrT> {
        Self::signed_word_t(
            this,
            Self::word_or_word_t(
                this,
                TNode::<WordT>::from_t_node_int_ptr_t(left),
                TNode::<WordT>::from_t_node_int_ptr_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_or(this: *mut Self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        Self::signed(
            this,
            Self::word32_or_word32_t(
                this,
                TNode::<Word32T>::from_t_node_int32_t(left),
                TNode::<Word32T>::from_t_node_int32_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_or_uint32_t(this: *mut Self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        Self::unsigned(
            this,
            Self::word32_or_word32_t(
                this,
                TNode::<Word32T>::from_t_node_uint32_t(left),
                TNode::<Word32T>::from_t_node_uint32_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word_not(this: *mut Self, a: TNode<IntPtrT>) -> TNode<IntPtrT> {
        Self::signed_word_t(this, Self::word_not_word_t(this, TNode::<WordT>::from_t_node_int_ptr_t(a)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_bitwise_not(this: *mut Self, a: TNode<Int32T>) -> TNode<Int32T> {
        Self::signed(this, Self::word32_bitwise_not_word32_t(this, TNode::<Word32T>::from_t_node_int32_t(a)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_or_bool_t(this: *mut Self, left: TNode<BoolT>, right: TNode<BoolT>) -> TNode<BoolT> {
        Self::unchecked_cast_t_node::<Word32T, BoolT>(
            this,
            Self::word32_or_word32_t(this, TNode::<Word32T>::from_t_node(left), TNode::<Word32T>::from_t_node(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_and_bool_t(this: *mut Self, left: TNode<BoolT>, right: TNode<BoolT>) -> TNode<BoolT> {
        Self::unchecked_cast_t_node::<Word32T, BoolT>(
            this,
            Self::word32_and_word32_t_word32_t(
                this,
                TNode::<Word32T>::from_t_node(left),
                TNode::<Word32T>::from_t_node(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn int32_add(this: *mut Self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        Self::signed(
            this,
            Self::int32_add_word32_t(
                this,
                TNode::<Word32T>::from_t_node_int32_t(left),
                TNode::<Word32T>::from_t_node_int32_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint32_add(this: *mut Self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        Self::unsigned(
            this,
            Self::int32_add_word32_t(
                this,
                TNode::<Word32T>::from_t_node_uint32_t(left),
                TNode::<Word32T>::from_t_node_uint32_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint32_sub(this: *mut Self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        Self::unsigned(
            this,
            Self::int32_sub_word32_t(
                this,
                TNode::<Word32T>::from_t_node_uint32_t(left),
                TNode::<Word32T>::from_t_node_uint32_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn int32_sub(this: *mut Self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        Self::signed(
            this,
            Self::int32_sub_word32_t(
                this,
                TNode::<Word32T>::from_t_node_int32_t(left),
                TNode::<Word32T>::from_t_node_int32_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn int32_mul(this: *mut Self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        Self::signed(
            this,
            Self::int32_mul_word32_t(
                this,
                TNode::<Word32T>::from_t_node_int32_t(left),
                TNode::<Word32T>::from_t_node_int32_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint32_mul(this: *mut Self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        Self::unsigned(
            this,
            Self::int32_mul_word32_t(
                this,
                TNode::<Word32T>::from_t_node_uint32_t(left),
                TNode::<Word32T>::from_t_node_uint32_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint64_add(this: *mut Self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::unsigned_word64_t(
            this,
            Self::int64_add(
                this,
                TNode::<Word64T>::from_t_node_uint64_t(left),
                TNode::<Word64T>::from_t_node_uint64_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn int64_sub(this: *mut Self, left: TNode<Int64T>, right: TNode<Int64T>) -> TNode<Int64T> {
        Self::signed_word64_t(
            this,
            Self::int64_sub_word64_t(
                this,
                TNode::<Word64T>::from_t_node_int64_t(left),
                TNode::<Word64T>::from_t_node_int64_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint64_sub(this: *mut Self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::unsigned_word64_t(
            this,
            Self::int64_sub_word64_t(
                this,
                TNode::<Word64T>::from_t_node_uint64_t(left),
                TNode::<Word64T>::from_t_node_uint64_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint64_mul(this: *mut Self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::unsigned_word64_t(
            this,
            Self::int64_mul(
                this,
                TNode::<Word64T>::from_t_node_uint64_t(left),
                TNode::<Word64T>::from_t_node_uint64_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn int_ptr_add(this: *mut Self, left: TNode<IntPtrT>, right: TNode<IntPtrT>) -> TNode<IntPtrT> {
        Self::signed_word_t(
            this,
            Self::int_ptr_add_word_t(
                this,
                TNode::<WordT>::from_t_node_int_ptr_t(left),
                TNode::<WordT>::from_t_node_int_ptr_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn int_ptr_sub(this: *mut Self, left: TNode<IntPtrT>, right: TNode<IntPtrT>) -> TNode<IntPtrT> {
        Self::signed_word_t(
            this,
            Self::int_ptr_sub_word_t(
                this,
                TNode::<WordT>::from_t_node_int_ptr_t(left),
                TNode::<WordT>::from_t_node_int_ptr_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn int_ptr_mul(this: *mut Self, left: TNode<IntPtrT>, right: TNode<IntPtrT>) -> TNode<IntPtrT> {
        Self::signed_word_t(
            this,
            Self::int_ptr_mul_word_t(
                this,
                TNode::<WordT>::from_t_node_int_ptr_t(left),
                TNode::<WordT>::from_t_node_int_ptr_t(right),
            ),
        )
    }

    #[inline]
    pub unsafe fn uint_ptr_add(this: *mut Self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        Self::unsigned_word_t(
            this,
            Self::int_ptr_add_word_t(
                this,
                TNode::<WordT>::from_t_node_uint_ptr_t(left),
                TNode::<WordT>::from_t_node_uint_ptr_t(right),
            ),
        )
    }

    #[inline]
    pub unsafe fn uint_ptr_sub(this: *mut Self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        Self::unsigned_word_t(
            this,
            Self::int_ptr_sub_word_t(
                this,
                TNode::<WordT>::from_t_node_uint_ptr_t(left),
                TNode::<WordT>::from_t_node_uint_ptr_t(right),
            ),
        )
    }

    #[inline]
    pub unsafe fn raw_ptr_add(this: *mut Self, left: TNode<RawPtrT>, right: TNode<IntPtrT>) -> TNode<RawPtrT> {
        Self::reinterpret_cast::<RawPtrT>(
            this,
            Self::int_ptr_add_word_t(
                this,
                TNode::<WordT>::from_t_node_raw_ptr_t(left),
                TNode::<WordT>::from_t_node_int_ptr_t(right),
            )
            .to_node_ptr(),
        )
    }

    #[inline]
    pub unsafe fn raw_ptr_sub(this: *mut Self, left: TNode<RawPtrT>, right: TNode<IntPtrT>) -> TNode<RawPtrT> {
        Self::reinterpret_cast::<RawPtrT>(
            this,
            Self::int_ptr_sub_word_t(
                this,
                TNode::<WordT>::from_t_node_raw_ptr_t(left),
                TNode::<WordT>::from_t_node_int_ptr_t(right),
            )
            .to_node_ptr(),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn raw_ptr_sub_raw_ptr_t(
        this: *mut Self,
        left: TNode<RawPtrT>,
        right: TNode<RawPtrT>,
    ) -> TNode<IntPtrT> {
        Self::signed_word_t(
            this,
            Self::int_ptr_sub_word_t(
                this,
                TNode::<WordT>::from_t_node_raw_ptr_t(left),
                TNode::<WordT>::from_t_node_raw_ptr_t(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word_shr_int_ptr_t(this: *mut Self, value: TNode<IntPtrT>, shift: i32) -> TNode<IntPtrT> {
        Self::unchecked_cast_t_node::<WordT, IntPtrT>(
            this,
            Self::word_shr_word_t_i32(this, TNode::<WordT>::from_t_node_int_ptr_t(value), shift),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word_sar_i32(this: *mut Self, value: TNode<IntPtrT>, shift: i32) -> TNode<IntPtrT> {
        Self::unchecked_cast_t_node::<WordT, IntPtrT>(
            this,
            Self::word_sar_word_t_i32(this, TNode::<WordT>::from_t_node_int_ptr_t(value), shift),
        )
    }

    #[inline]
    pub unsafe fn word32_and_word32_t(this: *mut Self, left: TNode<Word32T>, right: i32) -> TNode<Word32T> {
        Self::word32_and_word32_t_word32_t(
            this,
            left,
            TNode::<Word32T>::from_t_node_int32_t(Self::int32_constant(this, right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_shl_i32(this: *mut Self, left: TNode<Int32T>, right: i32) -> TNode<Int32T> {
        Self::word32_shl(this, left, Self::int32_constant(this, right))
    }

    #[inline]
    pub unsafe fn word32_equal(this: *mut Self, left: TNode<Word32T>, right: i32) -> TNode<BoolT> {
        Self::word32_equal_word32_t(
            this,
            left,
            TNode::<Word32T>::from_t_node_int32_t(Self::int32_constant(this, right)),
        )
    }

    /// A specialized version of tail_call_builtin for builtins with JS linkage.
    /// The JS arguments (including receiver) must already be on the stack.
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_js_builtin(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        function: TNode<Object>,
        new_target: TNode<Object>,
        arg_count: TNode<Int32T>,
        dispatch_handle: TNode<JSDispatchHandleT>,
    ) {
        // Tail calling from a wasm builtin to a JS builtin is not supported because
        // of stack switching. Use a call instead so that we switch to the central
        // stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_t_node_t_node::<Object, Object, Int32T, JSDispatchHandleT>(
            this,
            &callable.descriptor(),
            target,
            context,
            function,
            new_target,
            arg_count,
            dispatch_handle,
        );
    }

    #[inline]
    pub unsafe fn state(this: *mut Self) -> *mut CodeAssemblerState { (*this).state }
}

impl rt::Destroy for CodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeAssembler) { CodeAssembler::destroy(this) }
}

pub type CodeAssemblerCheckedNodeHeapObject = CodeAssemblerCheckedNode<Union3<HeapObject, Smi, Weak<HeapObject>>, true>;

pub type CodeAssemblerCheckedNodeJSReceiver = CodeAssemblerCheckedNode<Union4<JSReceiver, Map, Tuple2, TheHole>, true>;

pub type CodeAssemblerCheckedNodeSmi = CodeAssemblerCheckedNode<Union<Smi, TrustedFixedArray>, true, true>;

impl<U: Copy> TrustedCastObject<U, Code> for CodeAssembler {
    #[inline(always)]
    unsafe fn trusted_cast(
        this: *mut Self,
        value: TNode<U>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<Code> {
        CodeAssembler::trusted_cast::<U>(this, value, legitimation, location)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TrustedCastHeapObject<TrustedObject, RegExpData>: trusted_cast(this: *mut Self, value: TNode<TrustedObject>, legitimation: *const i8, location: *const i8) -> TNode<RegExpData> = Self::trusted_cast_regexp_data);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TrustedCastObject<TrustedObject, WasmExportedFunctionData>: trusted_cast(this: *mut Self, value: TNode<TrustedObject>, legitimation: *const i8, location: *const i8) -> TNode<WasmExportedFunctionData> = Self::trusted_cast_wasm_exported_function_data);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TrustedCastObject<TrustedObject, WasmInternalFunction>: trusted_cast(this: *mut Self, value: TNode<TrustedObject>, legitimation: *const i8, location: *const i8) -> TNode<WasmInternalFunction> = Self::trusted_cast_wasm_internal_function);

impl<U: Copy> TrustedCastHeapObject<U, WasmTrustedInstanceData> for CodeAssembler {
    #[inline(always)]
    unsafe fn trusted_cast(
        this: *mut Self,
        value: TNode<U>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<WasmTrustedInstanceData> {
        CodeAssembler::trusted_cast_wasm_trusted_instance_data::<U>(this, value, legitimation, location)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TrustedCast<BytecodeArray>: trusted_cast(this: *mut Self, value: *mut Node, legitimation: *const i8, location: *const i8) -> TNode<BytecodeArray> = Self::trusted_cast_node_bytecode_array);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TrustedCast<Code>: trusted_cast(this: *mut Self, value: *mut Node, legitimation: *const i8, location: *const i8) -> TNode<Code> = Self::trusted_cast_node_code);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TrustedCast<Smi>: trusted_cast(this: *mut Self, value: *mut Node, legitimation: *const i8, location: *const i8) -> TNode<Smi> = Self::trusted_cast_node_smi);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TrustedCast<TrustedFixedArray>: trusted_cast(this: *mut Self, value: *mut Node, legitimation: *const i8, location: *const i8) -> TNode<TrustedFixedArray> = Self::trusted_cast_node_trusted_fixed_array);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TrustedCast<Union<Smi, TrustedFixedArray>>: trusted_cast(this: *mut Self, value: *mut Node, legitimation: *const i8, location: *const i8) -> TNode<Union<Smi, TrustedFixedArray>> = Self::trusted_cast_node_smi_union);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TrustedCast<Union<WasmImportData, WasmTrustedInstanceData>>: trusted_cast(this: *mut Self, value: *mut Node, legitimation: *const i8, location: *const i8) -> TNode<Union<WasmImportData, WasmTrustedInstanceData>> = Self::trusted_cast_node_wasm_import_data);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TrustedCast<WasmInternalFunction>: trusted_cast(this: *mut Self, value: *mut Node, legitimation: *const i8, location: *const i8) -> TNode<WasmInternalFunction> = Self::trusted_cast_node_wasm_internal_function);

macro_rules! cast {
    ($this:expr, $x:expr) => {
        <crate::src::compiler::code_assembler::CodeAssemblerCheckedNode<crate::src::objects::objects::Object, true>>::to_heap_object_t_node(&mut crate::src::compiler::code_assembler::CodeAssembler::cast_t_node::<crate::src::objects::objects::Object>($this as *mut crate::src::compiler::code_assembler::CodeAssembler, $x, rt::EMPTY.as_ptr()))
    };
}
pub(crate) use cast;

macro_rules! cast_2 {
    ($this:expr, $x:expr) => {
        <crate::src::compiler::code_assembler::CodeAssemblerCheckedNode<crate::src::objects::objects::Object, true>>::to_heap_object_t_node(&mut crate::src::compiler::code_assembler::CodeAssembler::cast_t_node::<crate::src::objects::objects::Object>(&raw mut (*$this).base.base_code_assembler, $x, rt::EMPTY.as_ptr()))
    };
}
pub(crate) use cast_2;

macro_rules! cast_3 {
    ($this:expr, $x:expr) => {
        <crate::src::compiler::code_assembler::CodeAssemblerCheckedNode<crate::src::objects::objects::Object, true>>::to_smi_t_node(&mut crate::src::compiler::code_assembler::CodeAssembler::cast_t_node::<crate::src::objects::objects::Object>($this as *mut crate::src::compiler::code_assembler::CodeAssembler, $x, rt::EMPTY.as_ptr()))
    };
}
pub(crate) use cast_3;

macro_rules! cast_4 {
    ($this:expr, $x:expr) => {
        <crate::src::compiler::code_assembler::CodeAssemblerCheckedNode<crate::src::objects::objects::Object, true>>::to_heap_object_t_node(&mut crate::src::compiler::code_assembler::CodeAssembler::cast_t_node::<crate::src::objects::objects::Object>(&raw mut (*$this).base.base.base_code_assembler, $x, rt::EMPTY.as_ptr()))
    };
}
pub(crate) use cast_4;

#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<AllocationSite>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<AllocationSite> = Self::parameter_allocation_site);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<ArrayBoilerplateDescription>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<ArrayBoilerplateDescription> = Self::parameter_array_boilerplate_description);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<Boolean>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Boolean> = Self::parameter_boolean);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<BytecodeArray>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<BytecodeArray> = Self::parameter::<BytecodeArray>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<Smi>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Smi> = Self::parameter::<Smi>);
rt::forward!(CodeAssembler as Parameter<Context>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Context> = Self::parameter_context);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<DataHandler>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<DataHandler> = Self::parameter_data_handler);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<EphemeronHashTable>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<EphemeronHashTable> = Self::parameter_ephemeron_hash_table);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<FeedbackCell>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<FeedbackCell> = Self::parameter_feedback_cell);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<FeedbackVector>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<FeedbackVector> = Self::parameter_feedback_vector);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<FixedArray>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<FixedArray> = Self::parameter_fixed_array);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<FixedArrayBase>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<FixedArrayBase> = Self::parameter_fixed_array_base);
#[cfg(feature = "cctest")]
rt::forward!(CodeAssembler as test_code_stub_assembler::Parameter<GlobalDictionary>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<GlobalDictionary> = Self::parameter_global_dictionary);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<HeapObject>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<HeapObject> = Self::parameter_heap_object);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<JSArray>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSArray> = Self::parameter_js_array);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<JSAsyncFunctionObject>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSAsyncFunctionObject> = Self::parameter_js_async_function_object);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<JSAsyncGeneratorObject>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSAsyncGeneratorObject> = Self::parameter_js_async_generator_object);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<JSFunction>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSFunction> = Self::parameter_js_function);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<JSGeneratorObject>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSGeneratorObject> = Self::parameter_js_generator_object);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<JSMapIterator>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSMapIterator> = Self::parameter_js_map_iterator);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<JSObject>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSObject> = Self::parameter_js_object);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<JSProxy>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSProxy> = Self::parameter_js_proxy);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<JSReceiver>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSReceiver> = Self::parameter_js_receiver);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<JSRegExp>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSRegExp> = Self::parameter_js_regexp);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<JSWeakCollection>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSWeakCollection> = Self::parameter_js_weak_collection);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<JSWrappedFunction>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSWrappedFunction> = Self::parameter_js_wrapped_function);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<Microtask>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Microtask> = Self::parameter_microtask);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<Name>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Name> = Self::parameter_name);
#[cfg(feature = "cctest")]
rt::forward!(CodeAssembler as test_code_stub_assembler::Parameter<NameDictionary>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<NameDictionary> = Self::parameter_name_dictionary);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<NativeContext>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<NativeContext> = Self::parameter_native_context);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<Object>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Object> = Self::parameter_object);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<ObjectBoilerplateDescription>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<ObjectBoilerplateDescription> = Self::parameter_object_boilerplate_description);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<OrderedHashMap>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<OrderedHashMap> = Self::parameter_ordered_hash_map);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<OrderedHashSet>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<OrderedHashSet> = Self::parameter_ordered_hash_set);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<RegExpMatchInfo>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<RegExpMatchInfo> = Self::parameter_regexp_match_info);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<SharedFunctionInfo>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<SharedFunctionInfo> = Self::parameter_shared_function_info);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<String>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<String> = Self::parameter_string);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<Symbol>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Symbol> = Self::parameter_symbol);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<TaggedIndex>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<TaggedIndex> = Self::parameter_tagged_index);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<Union<FeedbackVector, Undefined>>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Union<FeedbackVector, Undefined>> = Self::parameter_feedback_vector_union);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<JSAnyNotSmi>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSAnyNotSmi> = Self::parameter_js_any_not_smi);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<JSAny>: parameter(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSAny> = Self::parameter_js_any);

#[cfg(feature = "builtins")]
impl<T: Copy, U: Copy> CallRuntime<T, U, Object, TNode<T>, TNode<U>, TNode<Object>> for CodeAssembler
where
    TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
{
    #[inline(always)]
    unsafe fn call_runtime(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<Object>,
    ) -> TNode<Object> {
        CodeAssembler::call_runtime_object_t_node::<T, U>(this, function, context, args, args_2, args_3)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as CallRuntime<JSWeakCollection, Object, Smi, TNode<JSWeakCollection>, TNode<Object>, TNode<Smi>>: call_runtime(this: *mut Self, function: FunctionId, context: TNode<Object>, args: TNode<JSWeakCollection>, args_2: TNode<Object>, args_3: TNode<Smi>) -> TNode<Object> = Self::call_runtime_t_node_object::<JSWeakCollection, Smi>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as CallRuntime<JSAny, Object, JSAny, TNode<JSAny>, TNode<Object>, TNode<JSAny>>: call_runtime(this: *mut Self, function: FunctionId, context: TNode<Object>, args: TNode<JSAny>, args_2: TNode<Object>, args_3: TNode<JSAny>) -> TNode<Object> = Self::call_runtime_t_node_object::<JSAny, JSAny>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as CallRuntimeObject<Object, TaggedIndex, HeapObject, JSAny, Object, TNode<Object>, TNode<TaggedIndex>, TNode<HeapObject>, TNode<JSAny>, TNode<Object>>: call_runtime(this: *mut Self, function: FunctionId, context: TNode<Object>, args: TNode<Object>, args_2: TNode<TaggedIndex>, args_3: TNode<HeapObject>, args_4: TNode<JSAny>, args_5: TNode<Object>) -> TNode<Object> = Self::call_runtime_tagged_index_object);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as CallRuntime<Object, TaggedIndex, HeapObject, TNode<Object>, TNode<TaggedIndex>, TNode<HeapObject>>: call_runtime(this: *mut Self, function: FunctionId, context: TNode<Object>, args: TNode<Object>, args_2: TNode<TaggedIndex>, args_3: TNode<HeapObject>) -> TNode<Object> = Self::call_runtime_heap_object);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as CallRuntime<Smi, Name, HeapObject, TNode<Smi>, TNode<Name>, TNode<HeapObject>>: call_runtime(this: *mut Self, function: FunctionId, context: TNode<Object>, args: TNode<Smi>, args_2: TNode<Name>, args_3: TNode<HeapObject>) -> TNode<Object> = Self::call_runtime_t_node_t_node::<Smi, Name, HeapObject>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as CallRuntime<String, Smi, Smi, TNode<String>, TNode<Smi>, TNode<Smi>>: call_runtime(this: *mut Self, function: FunctionId, context: TNode<Object>, args: TNode<String>, args_2: TNode<Smi>, args_3: TNode<Smi>) -> TNode<Object> = Self::call_runtime_t_node_t_node::<String, Smi, Smi>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as CallRuntime<String, String, String, TNode<String>, TNode<String>, TNode<String>>: call_runtime(this: *mut Self, function: FunctionId, context: TNode<Object>, args: TNode<String>, args_2: TNode<String>, args_3: TNode<String>) -> TNode<Object> = Self::call_runtime_t_node_t_node::<String, String, String>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as CallRuntimeObject<JSAny, JSAny, Object, TaggedIndex, HeapObject, TNode<JSAny>, TNode<JSAny>, TNode<Object>, TNode<TaggedIndex>, TNode<HeapObject>>: call_runtime(this: *mut Self, function: FunctionId, context: TNode<Object>, args: TNode<JSAny>, args_2: TNode<JSAny>, args_3: TNode<Object>, args_4: TNode<TaggedIndex>, args_5: TNode<HeapObject>) -> TNode<Object> = Self::call_runtime_js_any);

#[cfg(feature = "builtins")]
impl<T: Copy, U: Copy, V: Copy>
    TailCallRuntimeHeapObject<Object, T, U, V, Object, TNode<Object>, TNode<T>, TNode<U>, TNode<V>, TNode<Object>>
    for CodeAssembler
where
    TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V>,
{
    #[inline(always)]
    unsafe fn tail_call_runtime(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<T>,
        args_3: TNode<U>,
        args_4: TNode<V>,
        args_5: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_t_node_object_2::<T, U, V>(
            this, function, context, args, args_2, args_3, args_4, args_5,
        )
    }
}

#[cfg(feature = "builtins")]
impl<T: Copy, U: Copy> TailCallRuntime<Object, T, U, TNode<Object>, TNode<T>, TNode<U>> for CodeAssembler
where
    TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
{
    #[inline(always)]
    unsafe fn tail_call_runtime(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<T>,
        args_3: TNode<U>,
    ) {
        CodeAssembler::tail_call_runtime_t_node_object::<T, U>(this, function, context, args, args_2, args_3)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TailCallRuntime<Smi, Name, HeapObject, TNode<Smi>, TNode<Name>, TNode<HeapObject>>: tail_call_runtime(this: *mut Self, function: FunctionId, context: TNode<Object>, args: TNode<Smi>, args_2: TNode<Name>, args_3: TNode<HeapObject>) = Self::tail_call_runtime_t_node_t_node::<Smi, Name, HeapObject>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TailCallRuntime<JSAny, TaggedIndex, FeedbackVector, TNode<JSAny>, TNode<TaggedIndex>, TNode<FeedbackVector>>: tail_call_runtime(this: *mut Self, function: FunctionId, context: TNode<Object>, args: TNode<JSAny>, args_2: TNode<TaggedIndex>, args_3: TNode<FeedbackVector>) = Self::tail_call_runtime_t_node_t_node::<JSAny, TaggedIndex, FeedbackVector>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TailCallRuntime<JSAny, Name, Object, TNode<JSAny>, TNode<Name>, TNode<Object>>: tail_call_runtime(this: *mut Self, function: FunctionId, context: TNode<Object>, args: TNode<JSAny>, args_2: TNode<Name>, args_3: TNode<Object>) = Self::tail_call_runtime_object_t_node::<Name>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TailCallRuntime<JSAny, JSAny, Object, TNode<JSAny>, TNode<JSAny>, TNode<Object>>: tail_call_runtime(this: *mut Self, function: FunctionId, context: TNode<Object>, args: TNode<JSAny>, args_2: TNode<JSAny>, args_3: TNode<Object>) = Self::tail_call_runtime_object_t_node::<JSAny>);

#[cfg(feature = "builtins")]
impl<T: Copy> TailCallRuntime<JSAny, Object, T, TNode<JSAny>, TNode<Object>, TNode<T>> for CodeAssembler
where
    TNode<Object>: New<TNode<T>, T>,
{
    #[inline(always)]
    unsafe fn tail_call_runtime(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<Object>,
        args_3: TNode<T>,
    ) {
        CodeAssembler::tail_call_runtime_t_node_js_any::<T>(this, function, context, args, args_2, args_3)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TailCallRuntimeHeapObject<JSAny, JSAny, Object, TaggedIndex, HeapObject, TNode<JSAny>, TNode<JSAny>, TNode<Object>, TNode<TaggedIndex>, TNode<HeapObject>>: tail_call_runtime(this: *mut Self, function: FunctionId, context: TNode<Object>, args: TNode<JSAny>, args_2: TNode<JSAny>, args_3: TNode<Object>, args_4: TNode<TaggedIndex>, args_5: TNode<HeapObject>) = Self::tail_call_runtime_object_js_any_js_any);

/// TODO(solanes, v8:6949): this class should be merged into
/// TypedCodeAssemblerVariable. It's required to be separate for
/// CodeAssemblerVariableLists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerVariable {
    pub impl_: *mut CodeAssemblerVariableImpl,
    pub state: *mut CodeAssemblerState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplComparator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedCodeAssemblerVariable<T> {
    pub base: CodeAssemblerVariable,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> TypedCodeAssemblerVariable<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeAssemblerVariable::destroy(this as *mut CodeAssemblerVariable); }

    #[inline]
    pub unsafe fn construct_with_initial_value<const N: u8>(
        this: *mut Self,
        initial_value: TNode<T>,
        assembler: *mut CodeAssembler,
    ) {
        CodeAssemblerVariable::construct_with_initial_value(
            this as *mut CodeAssemblerVariable,
            assembler,
            MachineRepresentation::from_raw(N),
            initial_value.to_node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn construct<const N: u8>(this: *mut Self, assembler: *mut CodeAssembler) {
        CodeAssemblerVariable::construct(
            this as *mut CodeAssemblerVariable,
            assembler,
            MachineRepresentation::from_raw(N),
        );
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> TNode<T> {
        TNode::<T>::unchecked_cast(CodeAssemblerVariable::value(this as *const CodeAssemblerVariable))
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, value: TNode<T>) {
        CodeAssemblerVariable::bind(this as *mut CodeAssemblerVariable, value.to_node_ptr());
    }
}

impl<T: Copy> rt::Destroy for TypedCodeAssemblerVariable<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedCodeAssemblerVariable<T>) { TypedCodeAssemblerVariable::<T>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerLabel {
    pub bound: bool,
    pub merge_count: usize,
    pub state: *mut CodeAssemblerState,
    pub label: *mut RawMachineLabel,
    /// Map of variables that need to be merged to their phi nodes (or placeholders
    /// for those phis).
    pub variable_phis: MapNodeCodeAssemblerVariableImpl,
    /// Map of variables to the list of value nodes that have been added from each
    /// merge path in their order of merging.
    pub variable_merges: MapNodeVector,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeAssemblerLabelType {
    Deferred,
    NonDeferred,
}

impl CodeAssemblerLabel {
    #[inline]
    pub unsafe fn construct(this: *mut Self, assembler: *mut CodeAssembler, type_: CodeAssemblerLabelType) {
        Self::construct_with_vars_count(this, assembler, 0, std::ptr::null::<*mut CodeAssemblerVariable>(), type_);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct_with_merged_variables(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        merged_variables: *const CodeAssemblerVariableList,
        type_: CodeAssemblerLabelType,
    ) {
        Self::construct_with_vars_count(
            this,
            assembler,
            CodeAssemblerVariableList::size(merged_variables),
            CodeAssemblerVariableList::index(merged_variables, 0),
            type_,
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct_with_vars(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        vars: initializer_list<*mut CodeAssemblerVariable>,
        type_: CodeAssemblerLabelType,
    ) {
        Self::construct_with_vars_count(this, assembler, vars.size(), vars.begin(), type_);
    }

    #[inline]
    pub unsafe fn construct_with_merged_variable(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        merged_variable: *mut CodeAssemblerVariable,
        type_: CodeAssemblerLabelType,
    ) {
        Self::construct_with_vars_count(this, assembler, 1, &raw const merged_variable, type_);
    }

    #[inline]
    pub unsafe fn is_bound(this: *const Self) -> bool { (*this).bound }

    #[inline]
    pub unsafe fn is_used(this: *const Self) -> bool { (*this).merge_count != 0 }
}

impl rt::Destroy for CodeAssemblerLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeAssemblerLabel) { CodeAssemblerLabel::destroy(this) }
}

rt::forward!(CodeAssemblerLabel as ConstructWithAssembler: construct(this: *mut Self, assembler: *mut CodeAssembler, type_: CodeAssemblerLabelType) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerParameterizedLabelBase {
    pub state: *mut CodeAssemblerState,
    pub phi_inputs: VectorNodeVector,
    pub phi_nodes: vector<*mut Node, allocator<*mut Node>>,
    pub plain_label: CodeAssemblerLabel,
}

impl CodeAssemblerParameterizedLabelBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeAssemblerLabel::destroy(&raw mut (*this).plain_label);
        vector::<*mut Node, allocator<*mut Node>>::destroy(&raw mut (*this).phi_nodes);
        VectorNodeVector::destroy_2(&raw mut (*this).phi_inputs);
    }

    #[inline]
    pub unsafe fn is_used(this: *const Self) -> bool { CodeAssemblerLabel::is_used(&raw const (*this).plain_label) }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        arity: usize,
        type_: CodeAssemblerLabelType,
    ) {
        (*this).state = CodeAssembler::state(assembler);
        (*this).phi_inputs = VectorNodeVector::with_n(arity);
        (*this).phi_nodes = vector::<*mut Node, allocator<*mut Node>>::new();
        CodeAssemblerLabel::construct(&raw mut (*this).plain_label, assembler, type_);
    }

    #[inline]
    pub unsafe fn plain_label(this: *mut Self) -> *mut CodeAssemblerLabel { &raw mut (*this).plain_label }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerExceptionHandlerLabel {
    pub base: CodeAssemblerParameterizedLabelBase,
}

impl CodeAssemblerExceptionHandlerLabel {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeAssemblerParameterizedLabelBase::destroy(this as *mut CodeAssemblerParameterizedLabelBase);
    }

    pub const ARITY: usize = 1;

    #[inline]
    pub unsafe fn construct(this: *mut Self, assembler: *mut CodeAssembler, type_: CodeAssemblerLabelType) {
        CodeAssemblerParameterizedLabelBase::construct(
            this as *mut CodeAssemblerParameterizedLabelBase,
            assembler,
            Self::ARITY,
            type_,
        );
    }

    #[inline]
    pub unsafe fn add_inputs(this: *mut Self, inputs: TNode<JSAny>) {
        CodeAssemblerParameterizedLabelBase::add_inputs(
            this as *mut CodeAssemblerParameterizedLabelBase,
            &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(initializer_list::of(&[
                inputs.to_node_ptr(),
            ])))
            .0,
        );
    }

    #[inline]
    pub unsafe fn create_phis(this: *mut Self, results: *mut TNode<JSAny>) {
        let phi_nodes = CodeAssemblerParameterizedLabelBase::create_phis(this as *mut CodeAssemblerParameterizedLabelBase, &mut rt::scoped(vector::<MachineRepresentation, allocator<MachineRepresentation>>::from_initializer_list_initializer_list(initializer_list::of(&[PHI_MACHINE_REPRESENTATION_OF_JS_ANY]))).0);
        let mut it = vector::<*mut Node, allocator<*mut Node>>::begin(phi_nodes);
        Self::assign_phi(results, *__wrap_iter::<*const *mut Node>::post_inc(&raw mut it, 0).deref());
    }

    #[inline]
    pub unsafe fn assign_phi(result: *mut TNode<JSAny>, phi: *mut Node) {
        if !phi.is_null() {
            *result = TNode::<JSAny>::unchecked_cast(phi);
        }
    }
}

rt::forward!(CodeAssemblerExceptionHandlerLabel as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(CodeAssemblerExceptionHandlerLabel as ConstructWithAssembler: construct(this: *mut Self, assembler: *mut CodeAssembler, type_: CodeAssemblerLabelType) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerState {
    pub raw_assembler: unique_ptr<RawMachineAssembler, default_delete<RawMachineAssembler>>,
    pub kind: CodeKind,
    pub name: *const i8,
    pub builtin: Builtin,
    pub code_generated: bool,
    pub variables: ZoneSetCodeAssemblerVariableImpl,
    pub call_prologue: function_6,
    pub call_epilogue: function_6,
    pub exception_handler_labels:
        vector<*mut CodeAssemblerExceptionHandlerLabel, allocator<*mut CodeAssemblerExceptionHandlerLabel>>,
    pub next_variable_id: u32,
    pub jsgraph: *mut JSGraph,
    /// Only used by CodeStubAssembler builtins.
    pub macro_call_stack: VectorStrPairI32,
}

impl CodeAssemblerState {
    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name }

    #[inline]
    pub unsafe fn next_variable_id(this: *mut Self) -> u32 {
        let v = (*this).next_variable_id;
        (*this).next_variable_id = v.wrapping_add(1);
        v
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedExceptionHandler {
    pub has_handler: bool,
    pub assembler: *mut CodeAssembler,
    pub compatibility_label: *mut CodeAssemblerLabel,
    pub label: unique_ptr<CodeAssemblerExceptionHandlerLabel, default_delete<CodeAssemblerExceptionHandlerLabel>>,
    pub exception: *mut TypedCodeAssemblerVariable<Object>,
}

impl rt::Destroy for ScopedExceptionHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedExceptionHandler) { ScopedExceptionHandler::destroy(this) }
}

impl CodeAssemblerState {
    /// Create with call_stub linkage.
    /// |result_size| specifies the number of results returned by the stub.
    /// TODO(rmcilroy): move result_size to the CallInterfaceDescriptor.
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        descriptor: *const CallInterfaceDescriptor,
        kind: CodeKind,
        name: *const i8,
        builtin: Builtin,
    ) {
        Self::construct_with_call_descriptor(
            this,
            isolate,
            zone,
            Linkage::get_stub_call_descriptor(
                zone,
                descriptor,
                (*descriptor).get_stack_parameter_count(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                StubCallMode::CallCodeObject,
            ),
            kind,
            name,
            builtin,
        );
    }

    pub unsafe fn construct_with_call_descriptor(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        call_descriptor: *mut CallDescriptor,
        kind: CodeKind,
        name: *const i8,
        builtin: Builtin,
    ) {
        let p = rt::operator_new(size_of::<RawMachineAssembler>()) as *mut RawMachineAssembler;
        RawMachineAssembler::construct(
            p,
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            call_descriptor,
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).raw_assembler = unique_ptr::<RawMachineAssembler, default_delete<RawMachineAssembler>>::with_p(p);
        (*this).kind = kind;
        (*this).name = name;
        (*this).builtin = builtin;
        (*this).code_generated = false;
        ZoneSetCodeAssemblerVariableImpl::construct(&raw mut (*this).variables, zone);
        (*this).call_prologue = function_6::new();
        (*this).call_epilogue = function_6::new();
        (*this).exception_handler_labels =
            vector::<*mut CodeAssemblerExceptionHandlerLabel, allocator<*mut CodeAssemblerExceptionHandlerLabel>>::new(
            );
        (*this).next_variable_id = 0;
        (*this).jsgraph = Zone::make_js_graph(
            zone,
            isolate,
            RawMachineAssembler::graph((*this).raw_assembler.arrow()),
            RawMachineAssembler::common((*this).raw_assembler.arrow()),
            Zone::make_zone::<JSOperatorBuilder>(zone, zone),
            RawMachineAssembler::simplified((*this).raw_assembler.arrow()),
            RawMachineAssembler::machine((*this).raw_assembler.arrow()),
        );
        (*this).macro_call_stack = VectorStrPairI32::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        VectorStrPairI32::destroy(&raw mut (*this).macro_call_stack);
        vector::<*mut CodeAssemblerExceptionHandlerLabel, allocator<*mut CodeAssemblerExceptionHandlerLabel>>::destroy(
            &raw mut (*this).exception_handler_labels,
        );
        function_6::destroy(&raw mut (*this).call_epilogue);
        function_6::destroy(&raw mut (*this).call_prologue);
        ZoneSetCodeAssemblerVariableImpl::destroy(&raw mut (*this).variables);
        unique_ptr::<RawMachineAssembler, default_delete<RawMachineAssembler>>::destroy_3(
            &raw mut (*this).raw_assembler,
        );
    }

    pub unsafe fn parameter_count(this: *const Self) -> i32 {
        RawMachineAssembler::parameter_count((*this).raw_assembler.arrow()) as i32
    }
}

impl CodeAssembler {
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CodeAssemblerState {
    pub unsafe fn inside_block(this: *mut Self) -> bool {
        RawMachineAssembler::inside_block((*this).raw_assembler.arrow())
    }

    pub unsafe fn set_initial_debug_information(this: *mut Self, msg: *const i8, file: *const i8, line: i32) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakOnNodeDecorator {
    pub base: GraphDecorator,
    pub node_id: u32,
}

impl BreakOnNodeDecorator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphDecorator::destroy(this as *mut GraphDecorator); }

    #[inline]
    pub unsafe fn new(node_id: u32) -> Self {
        let mut this = Self { base: GraphDecorator::new(), node_id };
        this.base.vptr = rt::table!(BREAK_ON_NODE_DECORATOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn decorate(this: *mut Self, node: *mut Node) {
        if Node::id(node) == (*this).node_id {
            OS::debug_break();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakOnNodeDecoratorVtable {
    pub destroy: unsafe fn(*mut BreakOnNodeDecorator),
    pub delete: unsafe fn(*mut BreakOnNodeDecorator),
    pub decorate: unsafe fn(*mut BreakOnNodeDecorator, *mut Node),
}

pub static BREAK_ON_NODE_DECORATOR_VTABLE: rt::Const<(rt::VTable<BreakOnNodeDecoratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BreakOnNodeDecoratorVtable {
            destroy: BreakOnNodeDecorator::destroy,
            delete: |p0| unsafe {
                BreakOnNodeDecorator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<BreakOnNodeDecorator>());
            },
            decorate: BreakOnNodeDecorator::decorate,
        },
    },));

impl CodeAssembler {
    pub unsafe fn break_on_node(this: *mut Self, node_id: i32) {
        let graph = RawMachineAssembler::graph(Self::raw_assembler(this));
        let zone = TFGraph::zone(graph);
        let decorator =
            Zone::make::<BreakOnNodeDecorator>(zone, BreakOnNodeDecorator::new(node_id as u32)) as *mut GraphDecorator;
        TFGraph::add_decorator(graph, decorator);
    }

    pub unsafe fn register_call_generation_callbacks(
        this: *mut Self,
        call_prologue: *const function_6,
        call_epilogue: *const function_6,
    ) {
        // The callback can be registered only once.
        function_6::assign(&raw mut (*(*this).state).call_prologue, call_prologue);
        function_6::assign(&raw mut (*(*this).state).call_epilogue, call_epilogue);
    }

    pub unsafe fn unregister_call_generation_callbacks(this: *mut Self) {
        function_6::assign_mutrtcvoid(&raw mut (*(*this).state).call_prologue, std::ptr::null_mut::<rt::c_void>());
        function_6::assign_mutrtcvoid(&raw mut (*(*this).state).call_epilogue, std::ptr::null_mut::<rt::c_void>());
    }

    /// Calls respective callback registered in the state.
    pub unsafe fn call_prologue(this: *mut Self) {
        if function_6::to_bool(&raw const (*(*this).state).call_prologue) {
            function_6::call(&raw const (*(*this).state).call_prologue);
        }
    }

    pub unsafe fn call_epilogue(this: *mut Self) {
        if function_6::to_bool(&raw const (*(*this).state).call_epilogue) {
            function_6::call(&raw const (*(*this).state).call_epilogue);
        }
    }

    pub unsafe fn word32_shift_is_safe(this: *const Self) -> bool {
        MachineOperatorBuilder::word32_shift_is_safe(RawMachineAssembler::machine(Self::raw_assembler(this)))
    }
}

impl BuiltinCompilationScheduler {
    pub unsafe fn destroy(this: *mut Self) {
        // Did you forget to call await_and_finalize_current_batch()?
        let _cmp = cmp_eq_impl_i32_usize(0, (*this).current_batch_zone_size);
        rt::check!(_cmp, v8_fatal, c"0 == current_batch_zone_size_");
        check!(
            deque::<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>::empty(
                &raw const (*this).main_thread_output_queue
            ),
            c"main_thread_output_queue_.empty()"
        );
        deque::<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>::destroy_2::<64, 64>(
            &raw mut (*this).main_thread_output_queue,
        );
    }

    pub unsafe fn compile_code(
        this: *mut Self,
        isolate: *mut Isolate,
        mut job: unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    ) {
        let _job = rt::guard(&raw mut job);
        let input_zone_batch_size: usize = 1536 * MB as usize;
        // This must be called from the main thread.
        let _cmp = cmp_eq_impl_compilation_job_status(
            CompilationJobStatus::SUCCEEDED,
            OptimizedCompilationJob::prepare_job(job.arrow() as *mut OptimizedCompilationJob, isolate),
        );
        rt::check!(_cmp, v8_fatal, c"CompilationJob::SUCCEEDED == job->PrepareJob(isolate)");
        if (*this).current_batch_zone_size >= input_zone_batch_size {
            Self::await_and_finalize_current_batch(this, isolate);
        }
        Self::queue_job(
            this,
            isolate,
            unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::new_move(&raw mut job),
        );
    }

    pub unsafe fn queue_job(
        this: *mut Self,
        isolate: *mut Isolate,
        mut job: unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    ) {
        let _job = rt::guard(&raw mut job);
        let v = Zone::allocation_size(OptimizedCompilationInfo::zone(TurbofanCompilationJob::compilation_info(
            job.arrow(),
        )));
        (*this).current_batch_zone_size = (*this).current_batch_zone_size.wrapping_add(v);
        if V8_FLAGS.concurrent_builtin_generation.to_bool() {
            let dispatcher = Isolate::optimizing_compile_dispatcher(isolate);
            // Spin until we can queue the job.
            while !OptimizingCompileDispatcher::try_queue_for_optimization(dispatcher, &raw mut job) {
                yield_();
            }
        } else {
            let _cmp = cmp_eq_impl_compilation_job_status(
                CompilationJobStatus::SUCCEEDED,
                OptimizedCompilationJob::execute_job(
                    job.arrow() as *mut OptimizedCompilationJob,
                    Counters::runtime_call_stats(Isolate::counters(isolate)),
                    Isolate::main_thread_local_isolate(isolate),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"CompilationJob::SUCCEEDED == job->ExecuteJob(isolate->counters()->runtime_call_stats(), isolate->main_thread_local_isolate())");
            if !V8_FLAGS.turbo_profiling.to_bool() {
                deque::<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>::push_back::<64>(
                    &raw mut (*this).main_thread_output_queue,
                    &raw mut job,
                );
            } else {
                // When profiling builtins for PGO, each builtin must be completely
                // generated one at a time (i.e. prepare_job, execute_job, and finalize_job)
                // instead of batched.
                Self::finalize_job_on_main_thread(this, isolate, job.get());
            }
        }
    }

    pub unsafe fn finalize_job_on_main_thread(
        this: *mut Self,
        isolate: *mut Isolate,
        job: *mut TurbofanCompilationJob,
    ) {
        let _cmp = cmp_eq_impl_compilation_job_status(
            CompilationJobStatus::SUCCEEDED,
            OptimizedCompilationJob::finalize_job(job as *mut OptimizedCompilationJob, isolate),
        );
        rt::check!(_cmp, v8_fatal, c"CompilationJob::SUCCEEDED == job->FinalizeJob(isolate)");
        (*this).builtins_installed_count = (*this).builtins_installed_count.wrapping_add(1);
    }

    pub unsafe fn await_and_finalize_current_batch(this: *mut Self, isolate: *mut Isolate) {
        if V8_FLAGS.concurrent_builtin_generation.to_bool() {
            let dispatcher = Isolate::optimizing_compile_dispatcher(isolate);
            OptimizingCompileDispatcher::wait_until_compilation_jobs_done(dispatcher);
            (*this).builtins_installed_count =
                OptimizingCompileDispatcher::install_generated_builtins(dispatcher, (*this).builtins_installed_count);
        } else {
            while !deque::<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>::empty(
                &raw const (*this).main_thread_output_queue,
            ) {
                Self::finalize_job_on_main_thread(
                    this,
                    isolate,
                    (*deque::<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>::front::<64>(
                        &raw mut (*this).main_thread_output_queue,
                    ))
                    .get(),
                );
                deque::<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>::pop_front_2::<64>(
                    &raw mut (*this).main_thread_output_queue,
                );
            }
        }
        (*this).current_batch_zone_size = 0;
    }
}

impl CodeAssembler {
    pub unsafe fn is64(this: *const Self) -> bool {
        MachineOperatorBuilder::is64(RawMachineAssembler::machine(Self::raw_assembler(this)))
    }

    pub unsafe fn is32(this: *const Self) -> bool {
        MachineOperatorBuilder::is32(RawMachineAssembler::machine(Self::raw_assembler(this)))
    }

    pub unsafe fn is_float64_round_up_supported(this: *const Self) -> bool {
        MachineOperatorBuilder::float64_round_up(RawMachineAssembler::machine(Self::raw_assembler(this))).is_supported()
    }

    pub unsafe fn is_float64_round_down_supported(this: *const Self) -> bool {
        MachineOperatorBuilder::float64_round_down(RawMachineAssembler::machine(Self::raw_assembler(this)))
            .is_supported()
    }

    pub unsafe fn is_float64_round_ties_even_supported(this: *const Self) -> bool {
        MachineOperatorBuilder::float64_round_ties_even(RawMachineAssembler::machine(Self::raw_assembler(this)))
            .is_supported()
    }

    pub unsafe fn is_float64_round_truncate_supported(this: *const Self) -> bool {
        MachineOperatorBuilder::float64_round_truncate(RawMachineAssembler::machine(Self::raw_assembler(this)))
            .is_supported()
    }

    pub unsafe fn is_truncate_float64_to_float16_raw_bits_supported(this: *const Self) -> bool {
        MachineOperatorBuilder::truncate_float64_to_float16_raw_bits(RawMachineAssembler::machine(Self::raw_assembler(
            this,
        )))
        .is_supported()
    }

    pub unsafe fn is_change_float16_raw_bits_to_float64_supported(this: *const Self) -> bool {
        MachineOperatorBuilder::change_float16_raw_bits_to_float64(RawMachineAssembler::machine(Self::raw_assembler(
            this,
        )))
        .is_supported()
    }

    pub unsafe fn is_int32_abs_with_overflow_supported(this: *const Self) -> bool {
        MachineOperatorBuilder::int32_abs_with_overflow(RawMachineAssembler::machine(Self::raw_assembler(this)))
            .is_supported()
    }

    pub unsafe fn is_int64_abs_with_overflow_supported(this: *const Self) -> bool {
        MachineOperatorBuilder::int64_abs_with_overflow(RawMachineAssembler::machine(Self::raw_assembler(this)))
            .is_supported()
    }

    pub unsafe fn is_int_ptr_abs_with_overflow_supported(this: *const Self) -> bool {
        if Self::is64(this) {
            Self::is_int64_abs_with_overflow_supported(this)
        } else {
            Self::is_int32_abs_with_overflow_supported(this)
        }
    }

    pub unsafe fn is_word32_popcnt_supported(this: *const Self) -> bool {
        MachineOperatorBuilder::word32_popcnt(RawMachineAssembler::machine(Self::raw_assembler(this))).is_supported()
    }

    pub unsafe fn is_word64_popcnt_supported(this: *const Self) -> bool {
        MachineOperatorBuilder::word64_popcnt(RawMachineAssembler::machine(Self::raw_assembler(this))).is_supported()
    }

    pub unsafe fn is_word32_ctz_supported(this: *const Self) -> bool {
        MachineOperatorBuilder::word32_ctz(RawMachineAssembler::machine(Self::raw_assembler(this))).is_supported()
    }

    pub unsafe fn is_word64_ctz_supported(this: *const Self) -> bool {
        MachineOperatorBuilder::word64_ctz(RawMachineAssembler::machine(Self::raw_assembler(this))).is_supported()
    }

    /// Constants.
    pub unsafe fn unique_int32_constant(this: *mut Self, value: i32) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(
            this,
            MachineGraph::unique_int32_constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn int32_constant(this: *mut Self, value: i32) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(
            this,
            MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn unique_int64_constant(this: *mut Self, value: isize) -> TNode<Int64T> {
        Self::unchecked_cast::<Int64T>(
            this,
            MachineGraph::unique_int64_constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn int64_constant(this: *mut Self, value: isize) -> TNode<Int64T> {
        Self::unchecked_cast::<Int64T>(
            this,
            MachineGraph::int64_constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn unique_int_ptr_constant(this: *mut Self, value: isize) -> TNode<IntPtrT> {
        Self::unchecked_cast::<IntPtrT>(
            this,
            MachineGraph::unique_int_ptr_constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn int_ptr_constant(this: *mut Self, value: isize) -> TNode<IntPtrT> {
        Self::unchecked_cast::<IntPtrT>(
            this,
            MachineGraph::int_ptr_constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn tagged_index_constant(this: *mut Self, value: isize) -> TNode<TaggedIndex> {
        Self::unchecked_cast::<TaggedIndex>(
            this,
            MachineGraph::tagged_index_constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn number_constant(this: *mut Self, value: f64) -> TNode<Number> {
        let mut smi_value: i32 = 0;
        if double_to_smi_integer(value, &raw mut smi_value) {
            Self::unchecked_cast_t_node::<Smi, Number>(this, Self::smi_constant_i32(this, smi_value))
        } else {
            // We allocate the heap number constant eagerly at this point instead of
            // deferring allocation to code generation
            // (see allocate_and_install_requested_heap_numbers) since that makes it easier
            // to generate constant lookups for embedded builtins.
            Self::unchecked_cast_t_node::<HeapNumber, Number>(
                this,
                Self::heap_constant_no_hole::<HeapNumber>(
                    this,
                    Factory::new_heap_number_for_code_assembler(Isolate::factory(Self::isolate(this)), value),
                ),
            )
        }
    }

    pub unsafe fn smi_constant_smi(this: *mut Self, value: TaggedSmi) -> TNode<Smi> {
        Self::unchecked_cast_t_node::<Smi, Smi>(
            this,
            Self::bitcast_word_to_tagged_signed(
                this,
                TNode::<WordT>::from_t_node_int_ptr_t(Self::int_ptr_constant(this, value.base.ptr() as isize)),
            ),
        )
    }

    pub unsafe fn smi_constant_i32(this: *mut Self, value: i32) -> TNode<Smi> {
        Self::smi_constant_smi(this, Smi::from_int(value))
    }

    pub unsafe fn canonicalize_embedded_builtins_constant_if_needed(this: *mut Self, object: Handle<HeapObject>) {
        // This must be called on the main thread so that the builtins constant
        // indices are reproducible from run to run of mksnapshot.
        let mut dummy_root = RootIndex::UndefinedValue;
        let mut dummy_builtin: Builtin = 0;
        if Isolate::is_generating_embedded_builtins(Self::isolate(this))
            && !RootsTable::is_root_handle(Isolate::roots_table(Self::isolate(this)), object, &raw mut dummy_root)
            && !Builtins::IsBuiltinHandle(Isolate::builtins(Self::isolate(this)), object, &raw mut dummy_builtin)
            && !is_instruction_stream(object.deref_heap_object())
        {
            BuiltinsConstantsTableBuilder::add_object(
                Isolate::builtins_constants_table_builder(Self::isolate(this)),
                Handle::<Object>::from_handle::<HeapObject>(object),
            );
        }
    }

    /// This emits an untyped heap constant that is never a hole.
    pub unsafe fn untyped_heap_constant_no_hole(this: *mut Self, object: Handle<HeapObject>) -> TNode<HeapObject> {
        // jsgraph()->heap_constant_no_hole does a CHECK that it is in fact a hole
        // value.
        Self::canonicalize_embedded_builtins_constant_if_needed(this, object);
        Self::unchecked_cast::<HeapObject>(this, JSGraph::heap_constant_no_hole(Self::jsgraph(this), object))
    }

    /// This is used to emit untyped heap constants that can be a hole value.
    /// Only use this if you really need to and cannot use *NoHole or *Hole.
    pub unsafe fn untyped_heap_constant_maybe_hole(this: *mut Self, object: Handle<HeapObject>) -> TNode<HeapObject> {
        Self::canonicalize_embedded_builtins_constant_if_needed(this, object);
        Self::unchecked_cast::<HeapObject>(this, JSGraph::heap_constant_maybe_hole(Self::jsgraph(this), object))
    }

    /// This is used to emit an untyped heap constant that can only be Hole values.
    pub unsafe fn untyped_heap_constant_hole(this: *mut Self, object: Handle<HeapObject>) -> TNode<HeapObject> {
        Self::canonicalize_embedded_builtins_constant_if_needed(this, object);
        Self::unchecked_cast::<HeapObject>(this, JSGraph::heap_constant_hole(Self::jsgraph(this), object))
    }

    pub unsafe fn string_constant(this: *mut Self, str_: *const i8) -> TNode<String> {
        let internalized_string =
            Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::internalize_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
                string_view::from_s(str_),
            ));
        Self::canonicalize_embedded_builtins_constant_if_needed(
            this,
            Handle::<HeapObject>::from_handle::<String>(internalized_string),
        );
        Self::unchecked_cast_t_node::<String, String>(
            this,
            Self::heap_constant_no_hole::<String>(this, internalized_string),
        )
    }

    pub unsafe fn boolean_constant(this: *mut Self, value: bool) -> TNode<Boolean> {
        let object = FactoryBase::<Factory>::to_boolean(
            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            value,
        );
        Self::unchecked_cast::<Boolean>(
            this,
            JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                casting::cast::<Handle<Boolean>, Handle<HeapObject>, HeapObject, Boolean>(object),
            ),
        )
    }

    pub unsafe fn external_constant(this: *mut Self, address: ExternalReference) -> TNode<ExternalReference> {
        Self::unchecked_cast::<ExternalReference>(
            this,
            RawMachineAssembler::external_constant(Self::raw_assembler(this), address),
        )
    }

    pub unsafe fn isolate_field(this: *mut Self, id: IsolateFieldId) -> TNode<ExternalReference> {
        Self::external_constant(this, ExternalReference::create(id))
    }

    pub unsafe fn float32_constant(this: *mut Self, value: f64) -> TNode<Float32T> {
        Self::unchecked_cast::<Float32T>(
            this,
            MachineGraph::float32_constant(Self::jsgraph(this) as *mut MachineGraph, value as f32),
        )
    }

    pub unsafe fn float64_constant(this: *mut Self, value: f64) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            MachineGraph::float64_constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn float64_constant_float64(this: *mut Self, value: Float64) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            MachineGraph::float64_constant_float64(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn is_map_offset_constant(this: *mut Self, node: *mut Node) -> bool {
        RawMachineAssembler::is_map_offset_constant(Self::raw_assembler(this), node)
    }

    pub unsafe fn try_to_int32_constant(this: *mut Self, node: TNode<IntegralT>, out_value: *mut i32) -> bool {
        let m = Int64Matcher::new(node.to_node_ptr());
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&raw const m.base)
            && Int64Matcher::is_in_range(&raw const m, &(i32::MIN as isize), &(i32::MAX as isize))
        {
            *out_value =
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&raw const m.base)
                    as i32;
            return true;
        }
        let m = Int32Matcher::new(node.to_node_ptr());
        if m.base.has_resolved_value_2() {
            *out_value =
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&raw const m.base);
            return true;
        }
        false
    }

    pub unsafe fn try_to_int64_constant(this: *mut Self, node: TNode<IntegralT>, out_value: *mut isize) -> bool {
        let m = Int64Matcher::new(node.to_node_ptr());
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&raw const m.base) {
            *out_value =
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&raw const m.base);
        }
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&raw const m.base)
    }

    pub unsafe fn try_to_smi_constant(this: *mut Self, tnode: TNode<Smi>, out_value: *mut TaggedSmi) -> bool {
        let mut node = tnode.to_node_ptr();
        if matches!(Node::opcode(node), IrOpcodeValue::BitcastWordToTaggedSigned) {
            node = Node::input_at(node, 0);
        }
        Self::try_to_smi_constant_integral_t(
            this,
            TNode::<IntegralT>::from_t_node_int_ptr_t(Self::reinterpret_cast::<IntPtrT>(this, tnode.to_node_ptr())),
            out_value,
        )
    }

    pub unsafe fn try_to_smi_constant_integral_t(
        this: *mut Self,
        node: TNode<IntegralT>,
        out_value: *mut TaggedSmi,
    ) -> bool {
        let m = Int64Matcher::new(node.to_node_ptr());
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&raw const m.base) {
            let value =
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&raw const m.base);
            // Make sure that the value is actually a smi
            let _cmp = cmp_eq_impl_isize_3(0, value & ((1 << SMI_SHIFT_SIZE) - 1));
            rt::check!(_cmp, v8_fatal, c"0 == value & ((static_cast<intptr_t>(1) << kSmiShiftSize) - 1)");
            *out_value = TaggedSmi::with_ptr(value as usize);
            return true;
        }
        false
    }

    pub unsafe fn try_to_int_ptr_constant(this: *mut Self, tnode: TNode<Smi>, out_value: *mut isize) -> bool {
        let mut node = tnode.to_node_ptr();
        if matches!(Node::opcode(node), IrOpcodeValue::BitcastWordToTaggedSigned)
            || matches!(Node::opcode(node), IrOpcodeValue::BitcastWordToTagged)
        {
            node = Node::input_at(node, 0);
        }
        Self::try_to_int_ptr_constant_integral_t(
            this,
            TNode::<IntegralT>::from_t_node_int_ptr_t(Self::reinterpret_cast::<IntPtrT>(this, tnode.to_node_ptr())),
            out_value,
        )
    }

    pub unsafe fn try_to_int_ptr_constant_integral_t(
        this: *mut Self,
        node: TNode<IntegralT>,
        out_value: *mut isize,
    ) -> bool {
        let m = Int64Matcher::new(node.to_node_ptr());
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&raw const m.base) {
            *out_value =
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&raw const m.base);
        }
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&raw const m.base)
    }

    pub unsafe fn is_undefined_constant(this: *mut Self, node: TNode<Object>) -> bool {
        let m = HeapObjectMatcher::new(node.to_node_ptr());
        HeapObjectMatcher::is(
            &raw const m,
            &Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                Self::isolate(this),
            )
                as *mut FactoryBase<Factory>)),
        )
    }

    pub unsafe fn is_null_constant(this: *mut Self, node: TNode<Object>) -> bool {
        let m = HeapObjectMatcher::new(node.to_node_ptr());
        HeapObjectMatcher::is(
            &raw const m,
            &Handle::<HeapObject>::from_handle::<Null>(FactoryBase::<Factory>::null_value(Isolate::factory(
                Self::isolate(this),
            )
                as *mut FactoryBase<Factory>)),
        )
    }

    pub unsafe fn untyped_parameter(this: *mut Self, index: i32) -> *mut Node {
        if index == Self::TARGET_PARAMETER_INDEX {
            return RawMachineAssembler::target_parameter(Self::raw_assembler(this));
        }
        RawMachineAssembler::parameter(Self::raw_assembler(this), index as usize)
    }

    pub unsafe fn is_js_function_call(this: *const Self) -> bool {
        let call_descriptor = RawMachineAssembler::call_descriptor(Self::raw_assembler(this));
        CallDescriptor::is_js_function_call(call_descriptor)
    }

    pub unsafe fn get_js_context_parameter(this: *mut Self) -> TNode<Context> {
        let call_descriptor = RawMachineAssembler::call_descriptor(Self::raw_assembler(this));
        Self::parameter_context(
            this,
            Linkage::get_js_call_context_param_index(CallDescriptor::js_parameter_count(call_descriptor) as i32),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_875_VALUE.p() }),
        )
    }

    pub unsafe fn get_js_dispatch_handle_parameter(this: *mut Self) -> TNode<JSDispatchHandleT> {
        let call_descriptor = RawMachineAssembler::call_descriptor(Self::raw_assembler(this));
        // In JS call descriptors, implicit register parameters (new.target, argc,
        // dispatch_handle, context) are indexed immediately after the formal JS stack
        // parameters (0 .. JSParameterCount() - 1).
        Self::unchecked_parameter::<JSDispatchHandleT>(
            this,
            Linkage::get_js_call_dispatch_handle_param_index(CallDescriptor::js_parameter_count(call_descriptor) as i32),
        )
    }

    pub unsafe fn is_at_start(this: *const Self) -> bool { RawMachineAssembler::is_at_start(Self::raw_assembler(this)) }

    /// Support for code with a "dynamic" parameter count.
    ///
    /// Code assembled by our code assembler always has a "static" parameter count
    /// as defined by the call descriptor for the code. This parameter count is
    /// known at compile time. However, some builtins also have a "dynamic"
    /// parameter count because they can be installed on different function
    /// objects with different parameter counts. In that case, the actual
    /// parameter count is only known at runtime. Examples of such builtins
    /// include the compile_lazy builtin and the InterpreterEntryTrampoline, or the
    /// generic JSToWasm wrappers. These builtins then may have to obtain the
    /// "dynamic" parameter count, for example to correctly remove all function
    /// arguments (including padding arguments) from the stack.
    pub unsafe fn has_dynamic_js_parameter_count(this: *mut Self) -> bool {
        !RawMachineAssembler::dynamic_js_parameter_count(Self::raw_assembler(this)).is_null()
    }

    pub unsafe fn dynamic_js_parameter_count(this: *mut Self) -> TNode<Uint16T> {
        Self::unchecked_cast::<Uint16T>(
            this,
            RawMachineAssembler::dynamic_js_parameter_count(Self::raw_assembler(this)),
        )
    }

    pub unsafe fn set_dynamic_js_parameter_count(this: *mut Self, parameter_count: TNode<Uint16T>) {
        // For code to support a dynamic parameter count, its static parameter count
        // must currently be zero (kDontAdaptArgumentsSentinel), i.e. varargs.
        // Otherwise we'd also need to ensure that the dynamic parameter count is not
        // smaller than the static one.
        RawMachineAssembler::set_dynamic_js_parameter_count(Self::raw_assembler(this), parameter_count.to_node_ptr());
    }

    pub unsafe fn return_(this: *mut Self, value: TNode<Object>) {
        RawMachineAssembler::return_(Self::raw_assembler(this), value.to_node_ptr());
    }

    pub unsafe fn return_with_value2(this: *mut Self, value1: TNode<Object>, value2: TNode<Object>) {
        RawMachineAssembler::return_with_v2(Self::raw_assembler(this), value1.to_node_ptr(), value2.to_node_ptr());
    }

    pub unsafe fn return_with_value2_and_value3(
        this: *mut Self,
        value1: TNode<Object>,
        value2: TNode<Object>,
        value3: TNode<Object>,
    ) {
        RawMachineAssembler::return_with_v2_and_v3(
            Self::raw_assembler(this),
            value1.to_node_ptr(),
            value2.to_node_ptr(),
            value3.to_node_ptr(),
        );
    }

    pub unsafe fn return_int32_t(this: *mut Self, value: TNode<Int32T>) {
        RawMachineAssembler::return_(Self::raw_assembler(this), value.to_node_ptr());
    }

    pub unsafe fn return_uint32_t(this: *mut Self, value: TNode<Uint32T>) {
        RawMachineAssembler::return_(Self::raw_assembler(this), value.to_node_ptr());
    }

    pub unsafe fn return_word_t(this: *mut Self, value: TNode<WordT>) {
        RawMachineAssembler::return_(Self::raw_assembler(this), value.to_node_ptr());
    }

    pub unsafe fn return_float32_t(this: *mut Self, value: TNode<Float32T>) {
        RawMachineAssembler::return_(Self::raw_assembler(this), value.to_node_ptr());
    }

    pub unsafe fn return_float64_t(this: *mut Self, value: TNode<Float64T>) {
        RawMachineAssembler::return_(Self::raw_assembler(this), value.to_node_ptr());
    }

    pub unsafe fn return_word_t_with_value2(this: *mut Self, value1: TNode<WordT>, value2: TNode<WordT>) {
        RawMachineAssembler::return_with_v2(Self::raw_assembler(this), value1.to_node_ptr(), value2.to_node_ptr());
    }

    pub unsafe fn return_word32_t(this: *mut Self, value1: TNode<Word32T>, value2: TNode<Word32T>) {
        RawMachineAssembler::return_with_v2(Self::raw_assembler(this), value1.to_node_ptr(), value2.to_node_ptr());
    }

    pub unsafe fn return_word_t_with_value2_object(this: *mut Self, value1: TNode<WordT>, value2: TNode<Object>) {
        RawMachineAssembler::return_with_v2(Self::raw_assembler(this), value1.to_node_ptr(), value2.to_node_ptr());
    }

    pub unsafe fn return_word32_t_object(this: *mut Self, value1: TNode<Word32T>, value2: TNode<Object>) {
        RawMachineAssembler::return_with_v2(Self::raw_assembler(this), value1.to_node_ptr(), value2.to_node_ptr());
    }

    pub unsafe fn pop_and_return(this: *mut Self, pop: *mut Node, value: *mut Node) {
        RawMachineAssembler::pop_and_return(Self::raw_assembler(this), pop, value);
    }

    pub unsafe fn pop_and_return_with_value2(
        this: *mut Self,
        pop: *mut Node,
        value1: *mut Node,
        value2: *mut Node,
        value3: *mut Node,
        value4: *mut Node,
    ) {
        RawMachineAssembler::pop_and_return_with_v2_and_v3_and_v4(
            Self::raw_assembler(this),
            pop,
            value1,
            value2,
            value3,
            value4,
        );
    }

    pub unsafe fn return_if(this: *mut Self, condition: TNode<BoolT>, value: TNode<Object>) {
        rt::object!(if_return = CodeAssemblerLabel::construct(this, CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_continue = CodeAssemblerLabel::construct(this, CodeAssemblerLabelType::NonDeferred));
        Self::branch_integral_t(
            this,
            TNode::<IntegralT>::from_t_node(condition),
            if_return,
            if_continue,
            BranchHint::None,
        );
        Self::bind(this, if_return);
        Self::return_(this, value);
        Self::bind(this, if_continue);
    }

    pub unsafe fn abort_csa_dcheck(this: *mut Self, message: *mut Node) {
        if BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) {
            // We switch to the central stack for abort_csa_dcheck because it requires a
            // large amount of stack space to push the stack trace.
            Self::switch_to_the_central_stack_if_needed(this);
        }
        RawMachineAssembler::abort_csa_dcheck(Self::raw_assembler(this), message);
    }

    pub unsafe fn debug_break(this: *mut Self) { RawMachineAssembler::debug_break(Self::raw_assembler(this)); }

    pub unsafe fn unreachable(this: *mut Self) { RawMachineAssembler::unreachable(Self::raw_assembler(this)); }

    pub unsafe fn emit_comment(this: *mut Self, str_: *mut string) {
        if !FlagValues::CODE_COMMENTS.to_bool() {
            return;
        }
        RawMachineAssembler::comment(Self::raw_assembler(this), str_);
    }

    pub unsafe fn static_assert(this: *mut Self, value: TNode<BoolT>, source: *const i8) {
        RawMachineAssembler::static_assert(Self::raw_assembler(this), value.to_node_ptr(), source);
    }

    /// The following methods refer to source positions in CSA or Torque code
    /// compiled during mksnapshot, not JS compiled at runtime.
    pub unsafe fn set_source_position(this: *mut Self, file: *const i8, line: i32) {
        RawMachineAssembler::set_current_external_source_position(
            Self::raw_assembler(this),
            pair::<*const i8, i32>::with_u1(file, line),
        );
    }

    pub unsafe fn push_source_position(this: *mut Self) {
        let position = RawMachineAssembler::get_current_external_source_position(Self::raw_assembler(this));
        VectorStrPairI32::push_back_copy(&raw mut (*(*this).state).macro_call_stack, position);
    }

    pub unsafe fn pop_source_position(this: *mut Self) {
        VectorStrPairI32::pop_back(&raw mut (*(*this).state).macro_call_stack);
    }

    pub unsafe fn get_macro_source_position_stack(this: *const Self) -> *const VectorStrPairI32 {
        &raw const (*(*this).state).macro_call_stack
    }

    pub unsafe fn bind(this: *mut Self, label: *mut CodeAssemblerLabel) { CodeAssemblerLabel::bind(label); }

    /// Access to the frame pointer.
    pub unsafe fn load_frame_pointer(this: *mut Self) -> TNode<RawPtrT> {
        Self::unchecked_cast::<RawPtrT>(this, RawMachineAssembler::load_frame_pointer(Self::raw_assembler(this)))
    }

    pub unsafe fn load_parent_frame_pointer(this: *mut Self) -> TNode<RawPtrT> {
        Self::unchecked_cast::<RawPtrT>(this, RawMachineAssembler::load_parent_frame_pointer(Self::raw_assembler(this)))
    }

    /// Access to the stack pointer.
    pub unsafe fn load_stack_pointer(this: *mut Self) -> TNode<RawPtrT> {
        Self::unchecked_cast::<RawPtrT>(this, RawMachineAssembler::load_stack_pointer(Self::raw_assembler(this)))
    }

    pub unsafe fn set_stack_pointer(this: *mut Self, ptr: TNode<RawPtrT>) {
        RawMachineAssembler::set_stack_pointer(Self::raw_assembler(this), ptr.to_node_ptr());
    }

    pub unsafe fn load_tagged_from_root_register(this: *mut Self, offset: TNode<IntPtrT>) -> TNode<Object> {
        Self::bitcast_word_to_tagged(
            this,
            TNode::<WordT>::from_t_node_raw_ptr_t(Self::load_pointer_from_root_register(this, offset)),
        )
    }

    pub unsafe fn load_pointer_from_root_register(this: *mut Self, offset: TNode<IntPtrT>) -> TNode<RawPtrT> {
        Self::unchecked_cast::<RawPtrT>(
            this,
            Self::load_machine_type_with_offset(
                this,
                MachineType::IntPtr(),
                RawMachineAssembler::load_root_register(Self::raw_assembler(this)),
                offset.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn load_uint8_from_root_register(this: *mut Self, offset: TNode<IntPtrT>) -> TNode<Uint8T> {
        Self::unchecked_cast::<Uint8T>(
            this,
            Self::load_machine_type_with_offset(
                this,
                MachineType::Uint8(),
                RawMachineAssembler::load_root_register(Self::raw_assembler(this)),
                offset.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn stack_slot_ptr(this: *mut Self, size: i32, alignment: i32) -> TNode<RawPtrT> {
        Self::unchecked_cast::<RawPtrT>(
            this,
            RawMachineAssembler::stack_slot_i32(Self::raw_assembler(this), size, alignment),
        )
    }

    pub unsafe fn float32_add(this: *mut Self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<Float32T> {
        Self::unchecked_cast::<Float32T>(
            this,
            RawMachineAssembler::float32_add(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float32_equal(this: *mut Self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::float32_equal(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float32_greater_than(this: *mut Self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::float32_greater_than(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float32_greater_than_or_equal(
        this: *mut Self,
        a: TNode<Float32T>,
        b: TNode<Float32T>,
    ) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::float32_greater_than_or_equal(
                Self::raw_assembler(this),
                a.to_node_ptr(),
                b.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn float32_less_than(this: *mut Self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::float32_less_than(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float32_less_than_or_equal(this: *mut Self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::float32_less_than_or_equal(
                Self::raw_assembler(this),
                a.to_node_ptr(),
                b.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn float32_mul(this: *mut Self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<Float32T> {
        Self::unchecked_cast::<Float32T>(
            this,
            RawMachineAssembler::float32_mul(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float32_sub(this: *mut Self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<Float32T> {
        Self::unchecked_cast::<Float32T>(
            this,
            RawMachineAssembler::float32_sub(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_add(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_add(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_atan2(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_atan2(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_div(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_div(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_equal(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::float64_equal(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_greater_than(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::float64_greater_than(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_greater_than_or_equal(
        this: *mut Self,
        a: TNode<Float64T>,
        b: TNode<Float64T>,
    ) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::float64_greater_than_or_equal(
                Self::raw_assembler(this),
                a.to_node_ptr(),
                b.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn float64_insert_high_word32(
        this: *mut Self,
        a: TNode<Float64T>,
        b: TNode<Word32T>,
    ) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_insert_high_word32(
                Self::raw_assembler(this),
                a.to_node_ptr(),
                b.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn float64_insert_low_word32(this: *mut Self, a: TNode<Float64T>, b: TNode<Word32T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_insert_low_word32(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_less_than(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::float64_less_than(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_less_than_or_equal(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::float64_less_than_or_equal(
                Self::raw_assembler(this),
                a.to_node_ptr(),
                b.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn float64_max(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_max(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_min(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_min(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_mod(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_mod(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_mul(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_mul(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_not_equal(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::float64_not_equal(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_pow(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_pow(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_sub(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_sub(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn i8x16_eq(this: *mut Self, a: TNode<I8x16T>, b: TNode<I8x16T>) -> TNode<I8x16T> {
        Self::unchecked_cast::<I8x16T>(
            this,
            RawMachineAssembler::i8x16_eq(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int32_add_word32_t(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::int32_add(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int32_add_with_overflow(
        this: *mut Self,
        a: TNode<Int32T>,
        b: TNode<Int32T>,
    ) -> TNode<PairT<Int32T, BoolT>> {
        Self::unchecked_cast::<PairT<Int32T, BoolT>>(
            this,
            RawMachineAssembler::int32_add_with_overflow(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int32_div(this: *mut Self, a: TNode<Int32T>, b: TNode<Int32T>) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(
            this,
            RawMachineAssembler::int32_div(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int32_greater_than(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::int32_greater_than(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int32_greater_than_or_equal(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::int32_greater_than_or_equal(
                Self::raw_assembler(this),
                a.to_node_ptr(),
                b.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn int32_less_than(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::int32_less_than(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int32_less_than_or_equal(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::int32_less_than_or_equal(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int32_mod(this: *mut Self, a: TNode<Int32T>, b: TNode<Int32T>) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(
            this,
            RawMachineAssembler::int32_mod(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int32_mul_word32_t(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::int32_mul(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int32_mul_with_overflow(
        this: *mut Self,
        a: TNode<Int32T>,
        b: TNode<Int32T>,
    ) -> TNode<PairT<Int32T, BoolT>> {
        Self::unchecked_cast::<PairT<Int32T, BoolT>>(
            this,
            RawMachineAssembler::int32_mul_with_overflow(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int32_sub_word32_t(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::int32_sub(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int32_sub_with_overflow(
        this: *mut Self,
        a: TNode<Int32T>,
        b: TNode<Int32T>,
    ) -> TNode<PairT<Int32T, BoolT>> {
        Self::unchecked_cast::<PairT<Int32T, BoolT>>(
            this,
            RawMachineAssembler::int32_sub_with_overflow(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int64_add(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::unchecked_cast::<Word64T>(
            this,
            RawMachineAssembler::int64_add(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int64_div(this: *mut Self, a: TNode<Int64T>, b: TNode<Int64T>) -> TNode<Int64T> {
        Self::unchecked_cast::<Int64T>(
            this,
            RawMachineAssembler::int64_div(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int64_mod(this: *mut Self, a: TNode<Int64T>, b: TNode<Int64T>) -> TNode<Int64T> {
        Self::unchecked_cast::<Int64T>(
            this,
            RawMachineAssembler::int64_mod(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int64_mul(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::unchecked_cast::<Word64T>(
            this,
            RawMachineAssembler::int64_mul(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int64_mul_high(this: *mut Self, a: TNode<Int64T>, b: TNode<Int64T>) -> TNode<Int64T> {
        Self::unchecked_cast::<Int64T>(
            this,
            RawMachineAssembler::int64_mul_high(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int64_sub_word64_t(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::unchecked_cast::<Word64T>(
            this,
            RawMachineAssembler::int64_sub(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int64_sub_with_overflow(
        this: *mut Self,
        a: TNode<Int64T>,
        b: TNode<Int64T>,
    ) -> TNode<PairT<Int64T, BoolT>> {
        Self::unchecked_cast::<PairT<Int64T, BoolT>>(
            this,
            RawMachineAssembler::int64_sub_with_overflow(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_add_word_t(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        Self::unchecked_cast::<WordT>(
            this,
            RawMachineAssembler::int_ptr_add(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_add_with_overflow(
        this: *mut Self,
        a: TNode<IntPtrT>,
        b: TNode<IntPtrT>,
    ) -> TNode<PairT<IntPtrT, BoolT>> {
        Self::unchecked_cast::<PairT<IntPtrT, BoolT>>(
            this,
            RawMachineAssembler::int_ptr_add_with_overflow(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_div(this: *mut Self, a: TNode<IntPtrT>, b: TNode<IntPtrT>) -> TNode<IntPtrT> {
        Self::unchecked_cast::<IntPtrT>(
            this,
            RawMachineAssembler::int_ptr_div(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_greater_than(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::int_ptr_greater_than(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_greater_than_or_equal(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::int_ptr_greater_than_or_equal(
                Self::raw_assembler(this),
                a.to_node_ptr(),
                b.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn int_ptr_less_than(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::int_ptr_less_than(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_less_than_or_equal(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::int_ptr_less_than_or_equal(
                Self::raw_assembler(this),
                a.to_node_ptr(),
                b.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn int_ptr_mod(this: *mut Self, a: TNode<IntPtrT>, b: TNode<IntPtrT>) -> TNode<IntPtrT> {
        Self::unchecked_cast::<IntPtrT>(
            this,
            RawMachineAssembler::int_ptr_mod(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_mul_word_t(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        Self::unchecked_cast::<WordT>(
            this,
            RawMachineAssembler::int_ptr_mul(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_mul_high(this: *mut Self, a: TNode<IntPtrT>, b: TNode<IntPtrT>) -> TNode<IntPtrT> {
        Self::unchecked_cast::<IntPtrT>(
            this,
            RawMachineAssembler::int_ptr_mul_high(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_mul_with_overflow(
        this: *mut Self,
        a: TNode<IntPtrT>,
        b: TNode<IntPtrT>,
    ) -> TNode<PairT<IntPtrT, BoolT>> {
        Self::unchecked_cast::<PairT<IntPtrT, BoolT>>(
            this,
            RawMachineAssembler::int_ptr_mul_with_overflow(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_sub_word_t(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        Self::unchecked_cast::<WordT>(
            this,
            RawMachineAssembler::int_ptr_sub(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_sub_with_overflow(
        this: *mut Self,
        a: TNode<IntPtrT>,
        b: TNode<IntPtrT>,
    ) -> TNode<PairT<IntPtrT, BoolT>> {
        Self::unchecked_cast::<PairT<IntPtrT, BoolT>>(
            this,
            RawMachineAssembler::int_ptr_sub_with_overflow(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint32_div(this: *mut Self, a: TNode<Uint32T>, b: TNode<Uint32T>) -> TNode<Uint32T> {
        Self::unchecked_cast::<Uint32T>(
            this,
            RawMachineAssembler::uint32_div(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint32_greater_than(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::uint32_greater_than(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint32_greater_than_or_equal(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::uint32_greater_than_or_equal(
                Self::raw_assembler(this),
                a.to_node_ptr(),
                b.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn uint32_less_than(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::uint32_less_than(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint32_less_than_or_equal(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::uint32_less_than_or_equal(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint32_mod(this: *mut Self, a: TNode<Uint32T>, b: TNode<Uint32T>) -> TNode<Uint32T> {
        Self::unchecked_cast::<Uint32T>(
            this,
            RawMachineAssembler::uint32_mod(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint64_greater_than(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::uint64_greater_than(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint64_greater_than_or_equal(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::uint64_greater_than_or_equal(
                Self::raw_assembler(this),
                a.to_node_ptr(),
                b.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn uint64_less_than(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::uint64_less_than(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint64_less_than_or_equal(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::uint64_less_than_or_equal(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint64_mul_high(this: *mut Self, a: TNode<Uint64T>, b: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::unchecked_cast::<Uint64T>(
            this,
            RawMachineAssembler::uint64_mul_high(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint_ptr_greater_than(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::uint_ptr_greater_than(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint_ptr_greater_than_or_equal(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::uint_ptr_greater_than_or_equal(
                Self::raw_assembler(this),
                a.to_node_ptr(),
                b.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn uint_ptr_less_than(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::uint_ptr_less_than(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint_ptr_less_than_or_equal(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::uint_ptr_less_than_or_equal(
                Self::raw_assembler(this),
                a.to_node_ptr(),
                b.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn uint_ptr_mul_high(this: *mut Self, a: TNode<UintPtrT>, b: TNode<UintPtrT>) -> TNode<UintPtrT> {
        Self::unchecked_cast::<UintPtrT>(
            this,
            RawMachineAssembler::uint_ptr_mul_high(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word32_and_word32_t_word32_t(
        this: *mut Self,
        a: TNode<Word32T>,
        b: TNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::word32_and(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word32_or_word32_t(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::word32_or(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word32_ror(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::word32_ror(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word32_sar_word32_t(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::word32_sar(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word32_sar_shift_out_zeros(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::word32_sar_shift_out_zeros(
                Self::raw_assembler(this),
                a.to_node_ptr(),
                b.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn word32_shl_word32_t(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::word32_shl(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word32_shr_word32_t(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::word32_shr(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word32_xor(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::word32_xor(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word64_and_word64_t(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::unchecked_cast::<Word64T>(
            this,
            RawMachineAssembler::word64_and(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word64_or(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::unchecked_cast::<Word64T>(
            this,
            RawMachineAssembler::word64_or(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word64_sar_word64_t(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::unchecked_cast::<Word64T>(
            this,
            RawMachineAssembler::word64_sar(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word64_shl_word64_t(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::unchecked_cast::<Word64T>(
            this,
            RawMachineAssembler::word64_shl(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word64_shr_word64_t(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::unchecked_cast::<Word64T>(
            this,
            RawMachineAssembler::word64_shr(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word64_xor_word64_t(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::unchecked_cast::<Word64T>(
            this,
            RawMachineAssembler::word64_xor(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word_and_word_t(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        Self::unchecked_cast::<WordT>(
            this,
            RawMachineAssembler::word_and(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word_or_word_t(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        Self::unchecked_cast::<WordT>(
            this,
            RawMachineAssembler::word_or(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word_ror(this: *mut Self, a: TNode<WordT>, b: TNode<IntegralT>) -> TNode<WordT> {
        Self::unchecked_cast::<WordT>(
            this,
            RawMachineAssembler::word_ror(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word_sar_word_t(this: *mut Self, a: TNode<WordT>, b: TNode<IntegralT>) -> TNode<WordT> {
        Self::unchecked_cast::<WordT>(
            this,
            RawMachineAssembler::word_sar(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word_sar_shift_out_zeros(this: *mut Self, a: TNode<WordT>, b: TNode<IntegralT>) -> TNode<WordT> {
        Self::unchecked_cast::<WordT>(
            this,
            RawMachineAssembler::word_sar_shift_out_zeros(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word_shl_word_t(this: *mut Self, a: TNode<WordT>, b: TNode<IntegralT>) -> TNode<WordT> {
        Self::unchecked_cast::<WordT>(
            this,
            RawMachineAssembler::word_shl(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word_shr_word_t(this: *mut Self, a: TNode<WordT>, b: TNode<IntegralT>) -> TNode<WordT> {
        Self::unchecked_cast::<WordT>(
            this,
            RawMachineAssembler::word_shr(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word_xor(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        Self::unchecked_cast::<WordT>(
            this,
            RawMachineAssembler::word_xor(Self::raw_assembler(this), a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    /// Pairwise operations for 32bit.
    pub unsafe fn int32_pair_add(
        this: *mut Self,
        lhs_lo_word: TNode<Word32T>,
        lhs_hi_word: TNode<Word32T>,
        rhs_lo_word: TNode<Word32T>,
        rhs_hi_word: TNode<Word32T>,
    ) -> TNode<PairT<Word32T, Word32T>> {
        Self::unchecked_cast::<PairT<Word32T, Word32T>>(
            this,
            RawMachineAssembler::int32_pair_add(
                Self::raw_assembler(this),
                lhs_lo_word.to_node_ptr(),
                lhs_hi_word.to_node_ptr(),
                rhs_lo_word.to_node_ptr(),
                rhs_hi_word.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn int32_pair_sub(
        this: *mut Self,
        lhs_lo_word: TNode<Word32T>,
        lhs_hi_word: TNode<Word32T>,
        rhs_lo_word: TNode<Word32T>,
        rhs_hi_word: TNode<Word32T>,
    ) -> TNode<PairT<Word32T, Word32T>> {
        Self::unchecked_cast::<PairT<Word32T, Word32T>>(
            this,
            RawMachineAssembler::int32_pair_sub(
                Self::raw_assembler(this),
                lhs_lo_word.to_node_ptr(),
                lhs_hi_word.to_node_ptr(),
                rhs_lo_word.to_node_ptr(),
                rhs_hi_word.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn word_shl_word_t_i32(this: *mut Self, value: TNode<WordT>, shift: i32) -> TNode<WordT> {
        if shift != 0 {
            Self::word_shl_word_t(
                this,
                value,
                TNode::<IntegralT>::from_t_node_int_ptr_t(Self::int_ptr_constant(this, shift as isize)),
            )
        } else {
            value
        }
    }

    pub unsafe fn word_shr_word_t_i32(this: *mut Self, value: TNode<WordT>, shift: i32) -> TNode<WordT> {
        if shift != 0 {
            Self::word_shr_word_t(
                this,
                value,
                TNode::<IntegralT>::from_t_node_int_ptr_t(Self::int_ptr_constant(this, shift as isize)),
            )
        } else {
            value
        }
    }

    pub unsafe fn word_sar_word_t_i32(this: *mut Self, value: TNode<WordT>, shift: i32) -> TNode<WordT> {
        if shift != 0 {
            Self::word_sar_word_t(
                this,
                value,
                TNode::<IntegralT>::from_t_node_int_ptr_t(Self::int_ptr_constant(this, shift as isize)),
            )
        } else {
            value
        }
    }

    pub unsafe fn word32_shr_word32_t_i32(this: *mut Self, value: TNode<Word32T>, shift: i32) -> TNode<Word32T> {
        if shift != 0 {
            Self::word32_shr_word32_t(
                this,
                value,
                TNode::<Word32T>::from_t_node_int32_t(Self::int32_constant(this, shift)),
            )
        } else {
            value
        }
    }

    pub unsafe fn word32_sar_word32_t_i32(this: *mut Self, value: TNode<Word32T>, shift: i32) -> TNode<Word32T> {
        if shift != 0 {
            Self::word32_sar_word32_t(
                this,
                value,
                TNode::<Word32T>::from_t_node_int32_t(Self::int32_constant(this, shift)),
            )
        } else {
            value
        }
    }

    pub unsafe fn int_ptr_equal(this: *mut Self, left: TNode<WordT>, right: TNode<WordT>) -> TNode<BoolT> {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if Self::try_to_int_ptr_constant_integral_t(this, TNode::<IntegralT>::from_t_node_word_t(left), &raw mut lhs)
            && Self::try_to_int_ptr_constant_integral_t(
                this,
                TNode::<IntegralT>::from_t_node_word_t(right),
                &raw mut rhs,
            )
        {
            return Self::bool_constant(this, lhs == rhs);
        }
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::int_ptr_equal(Self::raw_assembler(this), left.to_node_ptr(), right.to_node_ptr()),
        )
    }

    pub unsafe fn word_equal(this: *mut Self, left: TNode<WordT>, right: TNode<WordT>) -> TNode<BoolT> {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if Self::try_to_int_ptr_constant_integral_t(this, TNode::<IntegralT>::from_t_node_word_t(left), &raw mut lhs)
            && Self::try_to_int_ptr_constant_integral_t(
                this,
                TNode::<IntegralT>::from_t_node_word_t(right),
                &raw mut rhs,
            )
        {
            return Self::bool_constant(this, lhs == rhs);
        }
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::word_equal(Self::raw_assembler(this), left.to_node_ptr(), right.to_node_ptr()),
        )
    }

    pub unsafe fn word_not_equal(this: *mut Self, left: TNode<WordT>, right: TNode<WordT>) -> TNode<BoolT> {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if Self::try_to_int_ptr_constant_integral_t(this, TNode::<IntegralT>::from_t_node_word_t(left), &raw mut lhs)
            && Self::try_to_int_ptr_constant_integral_t(
                this,
                TNode::<IntegralT>::from_t_node_word_t(right),
                &raw mut rhs,
            )
        {
            return Self::bool_constant(this, lhs != rhs);
        }
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::word_not_equal(Self::raw_assembler(this), left.to_node_ptr(), right.to_node_ptr()),
        )
    }

    pub unsafe fn word32_equal_word32_t(this: *mut Self, left: TNode<Word32T>, right: TNode<Word32T>) -> TNode<BoolT> {
        let mut lhs: i32 = 0;
        let mut rhs: i32 = 0;
        if Self::try_to_int32_constant(this, TNode::<IntegralT>::from_t_node_word32_t(left), &raw mut lhs)
            && Self::try_to_int32_constant(this, TNode::<IntegralT>::from_t_node_word32_t(right), &raw mut rhs)
        {
            return Self::bool_constant(this, lhs == rhs);
        }
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::word32_equal(Self::raw_assembler(this), left.to_node_ptr(), right.to_node_ptr()),
        )
    }

    pub unsafe fn word32_not_equal(this: *mut Self, left: TNode<Word32T>, right: TNode<Word32T>) -> TNode<BoolT> {
        let mut lhs: i32 = 0;
        let mut rhs: i32 = 0;
        if Self::try_to_int32_constant(this, TNode::<IntegralT>::from_t_node_word32_t(left), &raw mut lhs)
            && Self::try_to_int32_constant(this, TNode::<IntegralT>::from_t_node_word32_t(right), &raw mut rhs)
        {
            return Self::bool_constant(this, lhs != rhs);
        }
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::word32_not_equal(Self::raw_assembler(this), left.to_node_ptr(), right.to_node_ptr()),
        )
    }

    pub unsafe fn word64_equal(this: *mut Self, left: TNode<Word64T>, right: TNode<Word64T>) -> TNode<BoolT> {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if Self::try_to_int64_constant(this, TNode::<IntegralT>::from_t_node_word64_t(left), &raw mut lhs)
            && Self::try_to_int64_constant(this, TNode::<IntegralT>::from_t_node_word64_t(right), &raw mut rhs)
        {
            return Self::bool_constant(this, lhs == rhs);
        }
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::word64_equal(Self::raw_assembler(this), left.to_node_ptr(), right.to_node_ptr()),
        )
    }

    pub unsafe fn word64_not_equal(this: *mut Self, left: TNode<Word64T>, right: TNode<Word64T>) -> TNode<BoolT> {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if Self::try_to_int64_constant(this, TNode::<IntegralT>::from_t_node_word64_t(left), &raw mut lhs)
            && Self::try_to_int64_constant(this, TNode::<IntegralT>::from_t_node_word64_t(right), &raw mut rhs)
        {
            return Self::bool_constant(this, lhs != rhs);
        }
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::word64_not_equal(Self::raw_assembler(this), left.to_node_ptr(), right.to_node_ptr()),
        )
    }

    /// No-op on 32-bit, otherwise zero extend.
    pub unsafe fn change_uint32_to_word(this: *mut Self, value: TNode<Word32T>) -> TNode<UintPtrT> {
        if MachineOperatorBuilder::is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::unchecked_cast::<UintPtrT>(
                this,
                RawMachineAssembler::change_uint32_to_uint64(Self::raw_assembler(this), value.to_node_ptr()),
            );
        }
        Self::reinterpret_cast::<UintPtrT>(this, value.to_node_ptr())
    }

    /// No-op on 32-bit, otherwise sign extend.
    pub unsafe fn change_int32_to_int_ptr(this: *mut Self, value: TNode<Word32T>) -> TNode<IntPtrT> {
        if MachineOperatorBuilder::is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::unchecked_cast::<IntPtrT>(
                this,
                RawMachineAssembler::change_int32_to_int64(Self::raw_assembler(this), value.to_node_ptr()),
            );
        }
        Self::reinterpret_cast::<IntPtrT>(this, value.to_node_ptr())
    }

    /// Changes a double to an inptr_t for pointer arithmetic outside of Smi range.
    /// Assumes that the double can be exactly represented as an int.
    pub unsafe fn change_float64_to_int_ptr(this: *mut Self, value: TNode<Float64T>) -> TNode<IntPtrT> {
        if MachineOperatorBuilder::is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::unchecked_cast::<IntPtrT>(
                this,
                RawMachineAssembler::change_float64_to_int64(Self::raw_assembler(this), value.to_node_ptr()),
            );
        }
        Self::unchecked_cast::<IntPtrT>(
            this,
            RawMachineAssembler::change_float64_to_int32(Self::raw_assembler(this), value.to_node_ptr()),
        )
    }

    pub unsafe fn change_float64_to_uint_ptr(this: *mut Self, value: TNode<Float64T>) -> TNode<UintPtrT> {
        if MachineOperatorBuilder::is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::unchecked_cast::<UintPtrT>(
                this,
                RawMachineAssembler::change_float64_to_uint64(Self::raw_assembler(this), value.to_node_ptr()),
            );
        }
        Self::unchecked_cast::<UintPtrT>(
            this,
            RawMachineAssembler::change_float64_to_uint32(Self::raw_assembler(this), value.to_node_ptr()),
        )
    }

    /// Same in the opposite direction.
    pub unsafe fn change_uint_ptr_to_float64(this: *mut Self, value: TNode<UintPtrT>) -> TNode<Float64T> {
        if MachineOperatorBuilder::is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::change_uint64_to_float64(this, Self::reinterpret_cast::<Uint64T>(this, value.to_node_ptr()));
        }
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::change_uint32_to_float64(Self::raw_assembler(this), value.to_node_ptr()),
        )
    }

    pub unsafe fn change_uint64_to_float64(this: *mut Self, value: TNode<Uint64T>) -> TNode<Float64T> {
        // TODO(turbofan): Maybe we should introduce a change_uint64_to_float64
        // machine operator to TurboFan here?
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::round_uint64_to_float64(Self::raw_assembler(this), value.to_node_ptr()),
        )
    }

    /// Changes an intptr_t to a double, e.g. for storing an element index
    /// outside Smi range in a HeapNumber. Lossless on 32-bit,
    /// rounds on 64-bit (which doesn't affect valid element indices).
    pub unsafe fn round_int_ptr_to_float64(this: *mut Self, value: *mut Node) -> TNode<Float64T> {
        if MachineOperatorBuilder::is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::unchecked_cast::<Float64T>(
                this,
                RawMachineAssembler::round_int64_to_float64(Self::raw_assembler(this), value),
            );
        }
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::change_int32_to_float64(Self::raw_assembler(this), value),
        )
    }

    /// Truncates a float to a 32-bit integer. If the float is outside of 32-bit
    /// range, make sure that overflow detection is easy. In particular, return
    /// int_min instead of int_max on arm platforms by using parameter
    /// SetOverflowToMin.
    pub unsafe fn truncate_float32_to_int32(this: *mut Self, value: TNode<Float32T>) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(
            this,
            RawMachineAssembler::truncate_float32_to_int32(
                Self::raw_assembler(this),
                value.to_node_ptr(),
                TruncateKind::SetOverflowToMin,
            ),
        )
    }

    pub unsafe fn truncate_float64_to_int64(this: *mut Self, value: TNode<Float64T>) -> TNode<Int64T> {
        Self::unchecked_cast::<Int64T>(
            this,
            RawMachineAssembler::truncate_float64_to_int64(
                Self::raw_assembler(this),
                value.to_node_ptr(),
                TruncateKind::SetOverflowToMin,
            ),
        )
    }

    pub unsafe fn bitcast_float32_to_int32(this: *mut Self, a: TNode<Float32T>) -> TNode<Uint32T> {
        Self::unchecked_cast::<Uint32T>(
            this,
            RawMachineAssembler::bitcast_float32_to_int32(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn bitcast_float64_to_int64(this: *mut Self, a: TNode<Float64T>) -> TNode<Int64T> {
        Self::unchecked_cast::<Int64T>(
            this,
            RawMachineAssembler::bitcast_float64_to_int64(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn bitcast_int32_to_float32(this: *mut Self, a: TNode<Word32T>) -> TNode<Float32T> {
        Self::unchecked_cast::<Float32T>(
            this,
            RawMachineAssembler::bitcast_int32_to_float32(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn bitcast_int64_to_float64(this: *mut Self, a: TNode<Int64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::bitcast_int64_to_float64(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn bitcast_maybe_object_to_word(this: *mut Self, a: TNode<MaybeObject>) -> TNode<IntPtrT> {
        Self::unchecked_cast::<IntPtrT>(
            this,
            RawMachineAssembler::bitcast_maybe_object_to_word(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn bitcast_tagged_to_word(this: *mut Self, a: TNode<Object>) -> TNode<IntPtrT> {
        Self::unchecked_cast::<IntPtrT>(
            this,
            RawMachineAssembler::bitcast_tagged_to_word(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn bitcast_tagged_to_word_for_tag_and_smi_bits(
        this: *mut Self,
        a: TNode<UnionHeapObject>,
    ) -> TNode<IntPtrT> {
        Self::unchecked_cast::<IntPtrT>(
            this,
            RawMachineAssembler::bitcast_tagged_to_word_for_tag_and_smi_bits(
                Self::raw_assembler(this),
                a.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn bitcast_word_to_tagged(this: *mut Self, a: TNode<WordT>) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            RawMachineAssembler::bitcast_word_to_tagged(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn bitcast_word_to_tagged_signed(this: *mut Self, a: TNode<WordT>) -> TNode<Smi> {
        Self::unchecked_cast::<Smi>(
            this,
            RawMachineAssembler::bitcast_word_to_tagged_signed(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn change_float16_raw_bits_to_float64(this: *mut Self, a: TNode<Float16RawBitsT>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::change_float16_raw_bits_to_float64(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn change_float32_to_float64(this: *mut Self, a: TNode<Float32T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::change_float32_to_float64(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn change_float64_to_int64(this: *mut Self, a: TNode<Float64T>) -> TNode<Int64T> {
        Self::unchecked_cast::<Int64T>(
            this,
            RawMachineAssembler::change_float64_to_int64(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn change_float64_to_uint32(this: *mut Self, a: TNode<Float64T>) -> TNode<Uint32T> {
        Self::unchecked_cast::<Uint32T>(
            this,
            RawMachineAssembler::change_float64_to_uint32(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn change_float64_to_uint64(this: *mut Self, a: TNode<Float64T>) -> TNode<Uint64T> {
        Self::unchecked_cast::<Uint64T>(
            this,
            RawMachineAssembler::change_float64_to_uint64(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn change_int32_to_float64(this: *mut Self, a: TNode<Int32T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::change_int32_to_float64(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn change_int32_to_int64(this: *mut Self, a: TNode<Int32T>) -> TNode<Int64T> {
        Self::unchecked_cast::<Int64T>(
            this,
            RawMachineAssembler::change_int32_to_int64(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn change_int64_to_float64(this: *mut Self, a: TNode<Int64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::change_int64_to_float64(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn change_uint32_to_float64(this: *mut Self, a: TNode<Word32T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::change_uint32_to_float64(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn change_uint32_to_uint64(this: *mut Self, a: TNode<Word32T>) -> TNode<Uint64T> {
        Self::unchecked_cast::<Uint64T>(
            this,
            RawMachineAssembler::change_uint32_to_uint64(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float32_abs(this: *mut Self, a: TNode<Float32T>) -> TNode<Float32T> {
        Self::unchecked_cast::<Float32T>(
            this,
            RawMachineAssembler::float32_abs(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_abs(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_abs(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_acos(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_acos(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_acosh(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_acosh(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_asin(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_asin(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_asinh(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_asinh(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_atan(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_atan(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_atanh(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_atanh(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_cbrt(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_cbrt(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_cos(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_cos(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_cosh(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_cosh(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_exp(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_exp(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_expm1(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_expm1(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_extract_high_word32(this: *mut Self, a: TNode<Float64T>) -> TNode<Uint32T> {
        Self::unchecked_cast::<Uint32T>(
            this,
            RawMachineAssembler::float64_extract_high_word32(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_extract_low_word32(this: *mut Self, a: TNode<Float64T>) -> TNode<Uint32T> {
        Self::unchecked_cast::<Uint32T>(
            this,
            RawMachineAssembler::float64_extract_low_word32(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_log(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_log(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_log10(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_log10(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_log1p(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_log1p(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_log2(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_log2(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_neg(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_neg(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_round_down(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_round_down(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_round_ties_even(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_round_ties_even(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_round_truncate(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_round_truncate(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_round_up(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_round_up(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_silence_nan(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_silence_nan(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_sin(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_sin(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_sinh(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_sinh(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_sqrt(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_sqrt(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_tan(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_tan(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn float64_tanh(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            RawMachineAssembler::float64_tanh(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn i8x16_bit_mask(this: *mut Self, a: TNode<I8x16T>) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(
            this,
            RawMachineAssembler::i8x16_bit_mask(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn i8x16_splat(this: *mut Self, a: TNode<Int32T>) -> TNode<I8x16T> {
        Self::unchecked_cast::<I8x16T>(
            this,
            RawMachineAssembler::i8x16_splat(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn int32_abs_with_overflow(this: *mut Self, a: TNode<Int32T>) -> TNode<PairT<Int32T, BoolT>> {
        Self::unchecked_cast::<PairT<Int32T, BoolT>>(
            this,
            RawMachineAssembler::int32_abs_with_overflow(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn int64_abs_with_overflow(this: *mut Self, a: TNode<Int64T>) -> TNode<PairT<Int64T, BoolT>> {
        Self::unchecked_cast::<PairT<Int64T, BoolT>>(
            this,
            RawMachineAssembler::int64_abs_with_overflow(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_abs_with_overflow(this: *mut Self, a: TNode<IntPtrT>) -> TNode<PairT<IntPtrT, BoolT>> {
        Self::unchecked_cast::<PairT<IntPtrT, BoolT>>(
            this,
            RawMachineAssembler::int_ptr_abs_with_overflow(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn round_float64_to_int32(this: *mut Self, a: TNode<Float64T>) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(
            this,
            RawMachineAssembler::round_float64_to_int32(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn round_int32_to_float32(this: *mut Self, a: TNode<Int32T>) -> TNode<Float32T> {
        Self::unchecked_cast::<Float32T>(
            this,
            RawMachineAssembler::round_int32_to_float32(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn stack_pointer_greater_than(this: *mut Self, a: TNode<WordT>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::stack_pointer_greater_than(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn truncate_float64_to_float16_raw_bits(this: *mut Self, a: TNode<Float64T>) -> TNode<Float16RawBitsT> {
        Self::unchecked_cast::<Float16RawBitsT>(
            this,
            RawMachineAssembler::truncate_float64_to_float16_raw_bits(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn truncate_float64_to_float32(this: *mut Self, a: TNode<Float64T>) -> TNode<Float32T> {
        Self::unchecked_cast::<Float32T>(
            this,
            RawMachineAssembler::truncate_float64_to_float32(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn truncate_float64_to_word32(this: *mut Self, a: TNode<Float64T>) -> TNode<Uint32T> {
        Self::unchecked_cast::<Uint32T>(
            this,
            RawMachineAssembler::truncate_float64_to_word32(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn truncate_int64_to_int32(this: *mut Self, a: TNode<Int64T>) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(
            this,
            RawMachineAssembler::truncate_int64_to_int32(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn word32_binary_not(this: *mut Self, a: TNode<Word32T>) -> TNode<BoolT> {
        Self::unchecked_cast::<BoolT>(
            this,
            RawMachineAssembler::word32_binary_not(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn word32_bitwise_not_word32_t(this: *mut Self, a: TNode<Word32T>) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::word32_bitwise_not(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn word32_clz(this: *mut Self, a: TNode<Word32T>) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(
            this,
            RawMachineAssembler::word32_clz(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn word32_ctz(this: *mut Self, a: TNode<Word32T>) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(
            this,
            RawMachineAssembler::word32_ctz(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn word32_popcnt(this: *mut Self, a: TNode<Word32T>) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(
            this,
            RawMachineAssembler::word32_popcnt(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn word64_clz(this: *mut Self, a: TNode<Word64T>) -> TNode<Int64T> {
        Self::unchecked_cast::<Int64T>(
            this,
            RawMachineAssembler::word64_clz(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn word64_ctz(this: *mut Self, a: TNode<Word64T>) -> TNode<Int64T> {
        Self::unchecked_cast::<Int64T>(
            this,
            RawMachineAssembler::word64_ctz(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn word64_not_word64_t(this: *mut Self, a: TNode<Word64T>) -> TNode<Word64T> {
        Self::unchecked_cast::<Word64T>(
            this,
            RawMachineAssembler::word64_not(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn word64_popcnt(this: *mut Self, a: TNode<Word64T>) -> TNode<Int64T> {
        Self::unchecked_cast::<Int64T>(
            this,
            RawMachineAssembler::word64_popcnt(Self::raw_assembler(this), a.to_node_ptr()),
        )
    }

    pub unsafe fn word_not_word_t(this: *mut Self, a: TNode<WordT>) -> TNode<WordT> {
        Self::unchecked_cast::<WordT>(this, RawMachineAssembler::word_not(Self::raw_assembler(this), a.to_node_ptr()))
    }

    /// Load raw memory location.
    pub unsafe fn load_machine_type(this: *mut Self, type_: MachineType, base: *mut Node) -> *mut Node {
        RawMachineAssembler::load(Self::raw_assembler(this), type_, base)
    }

    pub unsafe fn load_machine_type_with_offset(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        RawMachineAssembler::load_with_index(Self::raw_assembler(this), type_, base, offset)
    }

    pub unsafe fn load_immutable_machine_type(this: *mut Self, type_: MachineType, base: *mut Node) -> *mut Node {
        RawMachineAssembler::load_immutable(Self::raw_assembler(this), type_, base)
    }

    pub unsafe fn load_immutable_machine_type_with_offset(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        RawMachineAssembler::load_immutable_with_index(Self::raw_assembler(this), type_, base, offset)
    }

    /// Load uncompressed tagged value from (most likely off JS heap) memory
    /// location.
    pub unsafe fn load_full_tagged(this: *mut Self, base: *mut Node) -> TNode<Object> {
        Self::bitcast_word_to_tagged(this, TNode::<WordT>::from_t_node_raw_ptr_t(Self::load_raw_ptr_t(this, base)))
    }

    pub unsafe fn load_full_tagged_with_offset(
        this: *mut Self,
        base: *mut Node,
        offset: TNode<IntPtrT>,
    ) -> TNode<Object> {
        // Please use load_from_object(MachineType::map_in_header(), object,
        // int_ptr_constant(-kHeapObjectTag)) instead.
        Self::bitcast_word_to_tagged(
            this,
            TNode::<WordT>::from_t_node_raw_ptr_t(Self::load_with_offset_raw_ptr_t(
                this,
                base,
                TNode::<WordT>::from_t_node_int_ptr_t(offset),
            )),
        )
    }

    pub unsafe fn atomic_load_machine_type(
        this: *mut Self,
        type_: MachineType,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> *mut Node {
        RawMachineAssembler::atomic_load(
            Self::raw_assembler(this),
            AtomicLoadParameters::new(type_, order, MemoryAccessKind::Normal),
            base.to_node_ptr(),
            offset.to_node_ptr(),
        )
    }

    pub unsafe fn load_from_object(
        this: *mut Self,
        type_: MachineType,
        object: TNode<Object>,
        offset: TNode<IntPtrT>,
    ) -> *mut Node {
        RawMachineAssembler::load_from_object(
            Self::raw_assembler(this),
            type_,
            object.to_node_ptr(),
            offset.to_node_ptr(),
        )
    }

    pub unsafe fn load_protected_pointer_from_object(
        this: *mut Self,
        object: TNode<Object>,
        offset: TNode<IntPtrT>,
    ) -> *mut Node {
        RawMachineAssembler::load_protected_pointer_from_object(
            Self::raw_assembler(this),
            object.to_node_ptr(),
            offset.to_node_ptr(),
        )
    }

    pub unsafe fn load_root_map_word(this: *mut Self, root_index: RootIndex) -> TNode<UnionHeapObject> {
        TNode::from_t_node_object(Self::load_root(this, root_index))
    }

    /// Load a value from the root array.
    /// If map packing is enabled, load_root for a root map returns the unpacked map
    /// word (i.e., the map). Use load_root_map_word to obtain the packed map word
    /// instead.
    pub unsafe fn load_root(this: *mut Self, root_index: RootIndex) -> TNode<Object> {
        if RootsTable::is_immortal_immovable(root_index) {
            let root = Isolate::root_handle(Self::isolate(this), root_index);
            if is_smi_object(root.deref_object()) {
                return TNode::from_t_node_smi(Self::smi_constant_smi(
                    this,
                    casting::cast::<TaggedObject, TaggedSmi, Smi, Object>(root.deref_object()),
                ));
            } else {
                return TNode::from_t_node_heap_object(Self::heap_constant_maybe_hole(
                    this,
                    casting::cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(root),
                ));
            }
        }
        let roots_table = Self::isolate_field(this, IsolateFieldId::RootsTable);
        let offset = RootsTable::offset_of(root_index);
        Self::unchecked_cast_t_node::<Object, Object>(
            this,
            Self::load_full_tagged_with_offset(
                this,
                roots_table.to_node_ptr(),
                Self::int_ptr_constant(this, offset as isize),
            ),
        )
    }

    pub unsafe fn unaligned_load_machine_type(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> *mut Node {
        RawMachineAssembler::unaligned_load(Self::raw_assembler(this), type_, base.to_node_ptr(), offset.to_node_ptr())
    }

    /// Store value to raw memory location.
    pub unsafe fn store(this: *mut Self, base: *mut Node, value: *mut Node) {
        RawMachineAssembler::store(
            Self::raw_assembler(this),
            MachineRepresentation::Tagged,
            base,
            value,
            WriteBarrierKind::FullWriteBarrier,
        );
    }

    pub unsafe fn store_to_object(
        this: *mut Self,
        rep: MachineRepresentation,
        object: TNode<Object>,
        offset: TNode<IntPtrT>,
        value: *mut Node,
        write_barrier: StoreToObjectWriteBarrier,
    ) {
        let mut write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
        match write_barrier {
            StoreToObjectWriteBarrier::Full => {
                write_barrier_kind = WriteBarrierKind::FullWriteBarrier;
            }
            StoreToObjectWriteBarrier::Map => {
                write_barrier_kind = WriteBarrierKind::MapWriteBarrier;
            }
            StoreToObjectWriteBarrier::None => {
                if can_be_tagged_pointer(rep) {
                    write_barrier_kind = WriteBarrierKind::AssertNoWriteBarrier;
                } else {
                    write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
                }
            }
        }
        RawMachineAssembler::store_to_object(
            Self::raw_assembler(this),
            rep,
            object.to_node_ptr(),
            offset.to_node_ptr(),
            value,
            write_barrier_kind,
        );
    }

    pub unsafe fn optimized_store_field(
        this: *mut Self,
        rep: MachineRepresentation,
        object: TNode<HeapObject>,
        offset: i32,
        value: *mut Node,
    ) {
        RawMachineAssembler::optimized_store_field(
            Self::raw_assembler(this),
            rep,
            object.to_node_ptr(),
            offset,
            value,
            WriteBarrierKind::FullWriteBarrier,
        );
    }

    pub unsafe fn optimized_store_trusted_pointer_field(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
        tag: TrustedPointerTag,
        value: *mut Node,
    ) {
        RawMachineAssembler::optimized_store_trusted_pointer_field(
            Self::raw_assembler(this),
            object.to_node_ptr(),
            offset,
            tag,
            value,
            WriteBarrierKind::TrustedPointerWriteBarrier,
        );
    }

    pub unsafe fn optimized_store_trusted_pointer_field_no_write_barrier(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
        tag: TrustedPointerTag,
        value: *mut Node,
    ) {
        RawMachineAssembler::optimized_store_trusted_pointer_field(
            Self::raw_assembler(this),
            object.to_node_ptr(),
            offset,
            tag,
            value,
            WriteBarrierKind::NoWriteBarrier,
        );
    }

    pub unsafe fn optimized_store_field_assert_no_write_barrier(
        this: *mut Self,
        rep: MachineRepresentation,
        object: TNode<HeapObject>,
        offset: i32,
        value: *mut Node,
    ) {
        RawMachineAssembler::optimized_store_field(
            Self::raw_assembler(this),
            rep,
            object.to_node_ptr(),
            offset,
            value,
            WriteBarrierKind::AssertNoWriteBarrier,
        );
    }

    pub unsafe fn optimized_store_field_unsafe_no_write_barrier(
        this: *mut Self,
        rep: MachineRepresentation,
        object: TNode<HeapObject>,
        offset: i32,
        value: *mut Node,
    ) {
        RawMachineAssembler::optimized_store_field(
            Self::raw_assembler(this),
            rep,
            object.to_node_ptr(),
            offset,
            value,
            WriteBarrierKind::NoWriteBarrier,
        );
    }

    pub unsafe fn optimized_store_map(this: *mut Self, object: TNode<HeapObject>, map: TNode<Map>) {
        RawMachineAssembler::optimized_store_map(
            Self::raw_assembler(this),
            object.to_node_ptr(),
            map.to_node_ptr(),
            WriteBarrierKind::MapWriteBarrier,
        );
    }

    pub unsafe fn store_with_value(this: *mut Self, base: *mut Node, offset: *mut Node, value: *mut Node) {
        // Please use optimized_store_map(base, value) instead.
        RawMachineAssembler::store_node(
            Self::raw_assembler(this),
            MachineRepresentation::Tagged,
            base,
            offset,
            value,
            WriteBarrierKind::FullWriteBarrier,
        );
    }

    pub unsafe fn store_ephemeron_key(this: *mut Self, base: *mut Node, offset: *mut Node, value: *mut Node) {
        RawMachineAssembler::store_node(
            Self::raw_assembler(this),
            MachineRepresentation::Tagged,
            base,
            offset,
            value,
            WriteBarrierKind::EphemeronKeyWriteBarrier,
        );
    }

    pub unsafe fn store_no_write_barrier(
        this: *mut Self,
        rep: MachineRepresentation,
        base: *mut Node,
        value: *mut Node,
    ) {
        RawMachineAssembler::store(
            Self::raw_assembler(this),
            rep,
            base,
            value,
            if can_be_tagged_pointer(rep) {
                WriteBarrierKind::AssertNoWriteBarrier
            } else {
                WriteBarrierKind::NoWriteBarrier
            },
        );
    }

    pub unsafe fn store_no_write_barrier_with_value(
        this: *mut Self,
        rep: MachineRepresentation,
        base: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) {
        // Please use optimized_store_map(base, value) instead.
        RawMachineAssembler::store_node(
            Self::raw_assembler(this),
            rep,
            base,
            offset,
            value,
            if can_be_tagged_pointer(rep) {
                WriteBarrierKind::AssertNoWriteBarrier
            } else {
                WriteBarrierKind::NoWriteBarrier
            },
        );
    }

    pub unsafe fn unaligned_store_no_write_barrier(
        this: *mut Self,
        rep: MachineRepresentation,
        base: TNode<BytecodeArray>,
        offset: TNode<IntPtrT>,
        value: *mut Node,
    ) {
        if Self::unaligned_store_supported(this, rep) {
            RawMachineAssembler::store_node(
                Self::raw_assembler(this),
                rep,
                base.to_node_ptr(),
                offset.to_node_ptr(),
                value,
                if can_be_tagged_pointer(rep) {
                    WriteBarrierKind::AssertNoWriteBarrier
                } else {
                    WriteBarrierKind::NoWriteBarrier
                },
            );
        } else {
            let base_raw =
                Self::bitcast_tagged_to_word(this, TNode::<Object>::from_t_node_bytecode_array(base)).to_node_ptr();
            RawMachineAssembler::unaligned_store_with_value(
                Self::raw_assembler(this),
                rep,
                base_raw,
                offset.to_node_ptr(),
                value,
            );
        }
    }

    pub unsafe fn unsafe_store_no_write_barrier(
        this: *mut Self,
        rep: MachineRepresentation,
        base: *mut Node,
        value: *mut Node,
    ) {
        RawMachineAssembler::store(Self::raw_assembler(this), rep, base, value, WriteBarrierKind::NoWriteBarrier);
    }

    pub unsafe fn unsafe_store_no_write_barrier_with_value(
        this: *mut Self,
        rep: MachineRepresentation,
        base: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) {
        // Please use optimized_store_map(base, value) instead.
        RawMachineAssembler::store_node(
            Self::raw_assembler(this),
            rep,
            base,
            offset,
            value,
            WriteBarrierKind::NoWriteBarrier,
        );
    }

    /// Stores uncompressed tagged value to (most likely off JS heap) memory
    /// location without write barrier.
    pub unsafe fn store_full_tagged_no_write_barrier(
        this: *mut Self,
        base: TNode<RawPtrT>,
        tagged_value: TNode<Object>,
    ) {
        Self::store_no_write_barrier(
            this,
            MachineType::PointerRepresentation(),
            base.to_node_ptr(),
            Self::bitcast_tagged_to_word(this, tagged_value).to_node_ptr(),
        );
    }

    pub unsafe fn store_full_tagged_no_write_barrier_int_ptr_t(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<IntPtrT>,
        tagged_value: TNode<Object>,
    ) {
        // Please use optimized_store_map(base, tagged_value) instead.
        Self::store_no_write_barrier_with_value(
            this,
            MachineType::PointerRepresentation(),
            base.to_node_ptr(),
            offset.to_node_ptr(),
            Self::bitcast_tagged_to_word(this, tagged_value).to_node_ptr(),
        );
    }

    pub unsafe fn atomic_store(
        this: *mut Self,
        rep: MachineRepresentation,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
        value: TNode<Word32T>,
    ) {
        RawMachineAssembler::atomic_store(
            Self::raw_assembler(this),
            AtomicStoreParameters::new(rep, WriteBarrierKind::NoWriteBarrier, order, MemoryAccessKind::Normal),
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
        );
    }

    /// {value_high} is used for 64-bit stores on 32-bit platforms, must be
    /// nullptr in other cases.
    pub unsafe fn atomic_store64(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) {
        RawMachineAssembler::atomic_store64(
            Self::raw_assembler(this),
            AtomicStoreParameters::new(
                MachineRepresentation::Word64,
                WriteBarrierKind::NoWriteBarrier,
                order,
                MemoryAccessKind::Normal,
            ),
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
            value_high.to_node_ptr(),
        );
    }

    pub unsafe fn atomic_add(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::atomic_add(
                Self::raw_assembler(this),
                type_,
                base.to_node_ptr(),
                offset.to_node_ptr(),
                value.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn atomic_sub(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::atomic_sub(
                Self::raw_assembler(this),
                type_,
                base.to_node_ptr(),
                offset.to_node_ptr(),
                value.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn atomic_and(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::atomic_and(
                Self::raw_assembler(this),
                type_,
                base.to_node_ptr(),
                offset.to_node_ptr(),
                value.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn atomic_or(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::atomic_or(
                Self::raw_assembler(this),
                type_,
                base.to_node_ptr(),
                offset.to_node_ptr(),
                value.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn atomic_xor(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::atomic_xor(
                Self::raw_assembler(this),
                type_,
                base.to_node_ptr(),
                offset.to_node_ptr(),
                value.to_node_ptr(),
            ),
        )
    }

    /// Exchange value at raw memory location
    pub unsafe fn atomic_exchange(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::atomic_exchange(
                Self::raw_assembler(this),
                type_,
                base.to_node_ptr(),
                offset.to_node_ptr(),
                value.to_node_ptr(),
            ),
        )
    }

    /// Compare and Exchange value at raw memory location
    pub unsafe fn atomic_compare_exchange(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
        old_value: TNode<Word32T>,
        new_value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::unchecked_cast::<Word32T>(
            this,
            RawMachineAssembler::atomic_compare_exchange(
                Self::raw_assembler(this),
                type_,
                base.to_node_ptr(),
                offset.to_node_ptr(),
                old_value.to_node_ptr(),
                new_value.to_node_ptr(),
            ),
        )
    }

    pub unsafe fn memory_barrier(this: *mut Self, order: AtomicMemoryOrder) {
        RawMachineAssembler::memory_barrier(Self::raw_assembler(this), order);
    }

    /// Store a value to the root array.
    pub unsafe fn store_root(this: *mut Self, root_index: RootIndex, value: TNode<Object>) {
        let roots_table = Self::isolate_field(this, IsolateFieldId::RootsTable);
        let offset = RootsTable::offset_of(root_index);
        Self::store_full_tagged_no_write_barrier_int_ptr_t(
            this,
            TNode::<RawPtrT>::from_t_node_external_reference(roots_table),
            Self::int_ptr_constant(this, offset as isize),
            value,
        );
    }

    /// No-op that guarantees that the value is kept alive till this point even
    /// if GC happens.
    pub unsafe fn retain(this: *mut Self, value: TNode<Object>) {
        RawMachineAssembler::retain(Self::raw_assembler(this), value.to_node_ptr());
    }

    pub unsafe fn projection_i32(this: *mut Self, index: i32, value: *mut Node) -> *mut Node {
        RawMachineAssembler::projection(Self::raw_assembler(this), index, value)
    }

    /// Optimized memory operations that map to Turbofan simplified nodes.
    pub unsafe fn optimized_allocate(
        this: *mut Self,
        size: TNode<IntPtrT>,
        allocation: AllocationType,
    ) -> TNode<HeapObject> {
        Self::unchecked_cast::<HeapObject>(
            this,
            RawMachineAssembler::optimized_allocate(Self::raw_assembler(this), size.to_node_ptr(), allocation),
        )
    }

    pub unsafe fn handle_exception(this: *mut Self, node: *mut Node) {
        if vector::<*mut CodeAssemblerExceptionHandlerLabel, allocator<*mut CodeAssemblerExceptionHandlerLabel>>::empty(
            &raw const (*(*this).state).exception_handler_labels,
        ) {
            return;
        }
        let label = *vector::<
            *mut CodeAssemblerExceptionHandlerLabel,
            allocator<*mut CodeAssemblerExceptionHandlerLabel>,
        >::back_mut(&raw mut (*(*this).state).exception_handler_labels);
        if Operator::has_property(Node::op(node), OperatorProperty::NoThrow) {
            return;
        }
        rt::object!(success = CodeAssemblerLabel::construct(this, CodeAssemblerLabelType::NonDeferred));
        rt::object!(exception = CodeAssemblerLabel::construct(this, CodeAssemblerLabelType::Deferred));
        CodeAssemblerLabel::merge_variables(success);
        CodeAssemblerLabel::merge_variables(exception);
        RawMachineAssembler::continuations(Self::raw_assembler(this), node, (*success).label, (*exception).label);
        Self::bind(this, exception);
        let op = CommonOperatorBuilder::if_exception(RawMachineAssembler::common(Self::raw_assembler(this)));
        let exception_value = RawMachineAssembler::add_node_with_n1_node(Self::raw_assembler(this), op, node, node);
        CodeAssemblerExceptionHandlerLabel::add_inputs(
            label,
            <CodeAssemblerCheckedNode<Object, false>>::to_js_any_t_node(&mut Self::cast(
                this,
                exception_value,
                rt::EMPTY.as_ptr(),
            )),
        );
        Self::goto(
            this,
            CodeAssemblerParameterizedLabelBase::plain_label(label as *mut CodeAssemblerParameterizedLabelBase),
        );
        Self::bind(this, success);
        RawMachineAssembler::add_node_with_n1(
            Self::raw_assembler(this),
            CommonOperatorBuilder::if_success(RawMachineAssembler::common(Self::raw_assembler(this))),
            node,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeArray<const MAX_SIZE: usize> {
    pub arr: [*mut Node; MAX_SIZE],
    pub ptr: *mut *mut Node,
}

impl<const MAX_SIZE: usize> NodeArray<MAX_SIZE> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { (*this).ptr = &raw mut (*this).arr as *mut *mut Node; }

    #[inline]
    pub unsafe fn add(this: *mut Self, node: *mut Node) {
        let v = (*this).ptr;
        (*this).ptr = v.add(1);
        *v = node;
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const *mut Node { &raw const (*this).arr as *const *mut Node }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        rt::ptr_diff((*this).ptr, &raw const (*this).arr as *const *mut Node) as i32
    }
}

impl CodeAssembler {
    pub unsafe fn call_runtime_impl(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: initializer_list<TNode<Object>>,
    ) -> *mut Node {
        let result_size = (*Runtime::function_for_id(function)).result_size as i32;
        let switch_to_the_central_stack = matches!(
            (*(*this).state).kind,
            CodeKind::WASM_FUNCTION | CodeKind::WASM_TO_JS_FUNCTION | CodeKind::JS_TO_WASM_FUNCTION
        ) || (*(*this).state).builtin == builtin::JSToWasmWrapper
            || (*(*this).state).builtin == builtin::JSToWasmHandleReturns
            || (*(*this).state).builtin == builtin::WasmToJsWrapperCSA
            || BuiltinLookup::is_wasm_builtin_id((*(*this).state).builtin);
        let centry = Builtins::RuntimeCEntry(result_size, switch_to_the_central_stack);
        let centry_code = Self::heap_constant_no_hole::<Code>(
            this,
            Builtins::code_handle(Isolate::builtins(Self::isolate(this)), centry),
        );
        let argc = args.size() as i32;
        let call_descriptor = Linkage::get_runtime_call_descriptor(
            Self::zone(this),
            function,
            argc,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(if Runtime::may_allocate(function) {
                CallDescriptorFlag::NoFlags
            } else {
                CallDescriptorFlag::NoAllocate
            }),
            LazyDeoptOnThrow::new(false),
        );
        let ref_ = Self::external_constant(this, ExternalReference::create_function_id(function));
        let arity = Self::int32_constant(this, argc);
        rt::local!(inputs = NodeArray::<11>::construct());
        NodeArray::<11>::add(inputs, centry_code.to_node_ptr());
        for arg in rt::each(args.begin(), args.end()) {
            NodeArray::<11>::add(inputs, (*arg).to_node_ptr());
        }
        NodeArray::<11>::add(inputs, ref_.to_node_ptr());
        NodeArray::<11>::add(inputs, arity.to_node_ptr());
        NodeArray::<11>::add(inputs, context.to_node_ptr());
        Self::call_prologue(this);
        let return_value = RawMachineAssembler::call_n(
            Self::raw_assembler(this),
            call_descriptor,
            NodeArray::<11>::size(inputs),
            NodeArray::<11>::data(inputs),
        );
        Self::handle_exception(this, return_value);
        Self::call_epilogue(this);
        return_value
    }

    pub unsafe fn builtin(this: *mut Self) -> Builtin { (*Self::state(this)).builtin }

    pub unsafe fn switch_to_the_central_stack(this: *mut Self) -> TNode<RawPtrT> {
        let do_switch = Self::external_constant(this, ExternalReference::wasm_switch_to_the_central_stack_for_js());
        let central_stack_sp =
            TNode::<RawPtrT>::unchecked_cast(Self::call_c_function_node::<ExternalReference, RawPtrT>(
                this,
                do_switch.to_node_ptr(),
                optional::<MachineType>::from_v(MachineType::Pointer()),
                make_pair::<MachineType, TNode<ExternalReference>>(
                    MachineType::Pointer(),
                    Self::external_constant(this, ExternalReference::isolate_address()),
                ),
                make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), Self::load_frame_pointer(this)),
            ));
        let old_sp = Self::load_stack_pointer(this);
        Self::set_stack_pointer(this, central_stack_sp);
        old_sp
    }

    /// Switch the SP back to the secondary stack after switching to the central
    /// stack.
    pub unsafe fn switch_from_the_central_stack(this: *mut Self, old_sp: TNode<RawPtrT>) {
        let do_switch = Self::external_constant(this, ExternalReference::wasm_switch_from_the_central_stack_for_js());
        rt::object!(skip = CodeAssemblerLabel::construct(this, CodeAssemblerLabelType::NonDeferred));
        Self::goto_if(
            this,
            TNode::<IntegralT>::from_t_node(Self::int_ptr_equal(
                this,
                TNode::<WordT>::from_t_node_raw_ptr_t(old_sp),
                TNode::<WordT>::from_t_node_uint_ptr_t(Self::uint_ptr_constant(this, 0)),
            )),
            skip,
            GotoHint::None,
        );
        Self::call_c_function_machine_type_optional::<ExternalReference>(
            this,
            do_switch.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::Pointer()),
            make_pair::<MachineType, TNode<ExternalReference>>(
                MachineType::Pointer(),
                Self::external_constant(this, ExternalReference::isolate_address()),
            ),
        );
        Self::set_stack_pointer(this, old_sp);
        Self::goto(this, skip);
        Self::bind(this, skip);
    }

    /// If the current code is running on a secondary stack, move the stack pointer
    /// to the central stack (but not the frame pointer) and adjust the stack
    /// limit. Returns the old stack pointer, or nullptr if no switch was
    /// performed.
    pub unsafe fn switch_to_the_central_stack_if_needed(this: *mut Self) -> TNode<RawPtrT> {
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            old_sp = TypedCodeAssemblerVariable::<RawPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(Self::pointer_constant(this, std::ptr::null_mut::<rt::c_void>()), this)
        );
        rt::object!(no_switch = CodeAssemblerLabel::construct(this, CodeAssemblerLabelType::NonDeferred));
        rt::object!(end = CodeAssemblerLabel::construct(this, CodeAssemblerLabelType::NonDeferred)); // -> return value of the call (kTaggedPointer)
        let is_on_central_stack_flag = Self::load_uint8_from_root_register(
            this,
            Self::int_ptr_constant(this, IsolateData::is_on_central_stack_flag_offset() as isize),
        );
        Self::goto_if(
            this,
            TNode::<IntegralT>::from_t_node_uint8_t(is_on_central_stack_flag),
            no_switch,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<RawPtrT>::assign(old_sp, Self::switch_to_the_central_stack(this));
        Self::goto(this, no_switch);
        Self::bind(this, no_switch);
        TypedCodeAssemblerVariable::<RawPtrT>::value(old_sp)
    }

    pub unsafe fn tail_call_runtime_impl(
        this: *mut Self,
        function: FunctionId,
        arity: TNode<Int32T>,
        context: TNode<Object>,
        args: initializer_list<TNode<Object>>,
    ) {
        let result_size = (*Runtime::function_for_id(function)).result_size as i32;
        let switch_to_the_central_stack = matches!(
            (*(*this).state).kind,
            CodeKind::WASM_FUNCTION | CodeKind::WASM_TO_JS_FUNCTION | CodeKind::JS_TO_WASM_FUNCTION
        ) || (*(*this).state).builtin == builtin::JSToWasmWrapper
            || (*(*this).state).builtin == builtin::JSToWasmHandleReturns
            || (*(*this).state).builtin == builtin::WasmToJsWrapperCSA
            || BuiltinLookup::is_wasm_builtin_id((*(*this).state).builtin);
        let centry = Builtins::RuntimeCEntry(result_size, switch_to_the_central_stack);
        let centry_code = Self::heap_constant_no_hole::<Code>(
            this,
            Builtins::code_handle(Isolate::builtins(Self::isolate(this)), centry),
        );
        let argc = args.size() as i32;
        let call_descriptor = Linkage::get_runtime_call_descriptor(
            Self::zone(this),
            function,
            argc,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            LazyDeoptOnThrow::new(false),
        );
        let ref_ = Self::external_constant(this, ExternalReference::create_function_id(function));
        rt::local!(inputs = NodeArray::<10>::construct());
        NodeArray::<10>::add(inputs, centry_code.to_node_ptr());
        for arg in rt::each(args.begin(), args.end()) {
            NodeArray::<10>::add(inputs, (*arg).to_node_ptr());
        }
        NodeArray::<10>::add(inputs, ref_.to_node_ptr());
        NodeArray::<10>::add(inputs, arity.to_node_ptr());
        NodeArray::<10>::add(inputs, context.to_node_ptr());
        RawMachineAssembler::tail_call_n(
            Self::raw_assembler(this),
            call_descriptor,
            NodeArray::<10>::size(inputs),
            NodeArray::<10>::data(inputs),
        );
    }

    /// LINT.IfChange
    pub unsafe fn call_stub_n(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        // implicit nodes are target and optionally context.
        let implicit_nodes: i32 = if (*descriptor).has_context_parameter() { 2 } else { 1 };
        let argc = input_count.wrapping_sub(implicit_nodes);
        // Extra arguments not mentioned in the descriptor are passed on the stack.
        let stack_parameter_count = argc.wrapping_sub((*descriptor).get_register_parameter_count());
        let call_descriptor = Linkage::get_stub_call_descriptor(
            Self::zone(this),
            descriptor,
            stack_parameter_count,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            call_mode,
        );
        Self::call_prologue(this);
        let return_value = RawMachineAssembler::call_n(Self::raw_assembler(this), call_descriptor, input_count, inputs);
        Self::handle_exception(this, return_value);
        Self::call_epilogue(this);
        return_value
    }

    // LINT.ThenChange(/src/codegen/turboshaft-builtins-assembler-inl.h)

    pub unsafe fn tail_call_stub_impl(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: initializer_list<*mut Node>,
    ) {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            Self::zone(this),
            descriptor,
            (*descriptor).get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        rt::local!(inputs = NodeArray::<13>::construct());
        NodeArray::<13>::add(inputs, target.to_node_ptr());
        for arg in rt::values(args.begin(), args.end()) {
            NodeArray::<13>::add(inputs, arg);
        }
        if (*descriptor).has_context_parameter() {
            NodeArray::<13>::add(inputs, context.to_node_ptr());
        }
        RawMachineAssembler::tail_call_n(
            Self::raw_assembler(this),
            call_descriptor,
            NodeArray::<13>::size(inputs),
            NodeArray::<13>::data(inputs),
        );
    }

    pub unsafe fn call_stub_r_impl(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: initializer_list<*mut Node>,
    ) -> *mut Node {
        rt::local!(inputs = NodeArray::<12>::construct());
        NodeArray::<12>::add(inputs, target.to_node_ptr());
        for arg in rt::values(args.begin(), args.end()) {
            NodeArray::<12>::add(inputs, arg);
        }
        if (*descriptor).has_context_parameter() {
            NodeArray::<12>::add(inputs, context.to_node_ptr());
        }
        Self::call_stub_n(this, call_mode, descriptor, NodeArray::<12>::size(inputs), NodeArray::<12>::data(inputs))
    }

    /// LINT.IfChange
    pub unsafe fn call_js_stub_impl(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        function: TNode<Object>,
        mut new_target: optional<TNode<Object>>,
        arity: TNode<Int32T>,
        mut dispatch_handle: optional<TNode<JSDispatchHandleT>>,
        args: initializer_list<*mut Node>,
    ) -> *mut Node {
        rt::local!(inputs = NodeArray::<16>::construct());
        NodeArray::<16>::add(inputs, target.to_node_ptr());
        NodeArray::<16>::add(inputs, function.to_node_ptr());
        if new_target.to_bool() {
            NodeArray::<16>::add(inputs, (*optional::<TNode<Object>>::deref_mut(&raw mut new_target)).to_node_ptr());
        }
        NodeArray::<16>::add(inputs, arity.to_node_ptr());
        if dispatch_handle.to_bool() {
            NodeArray::<16>::add(
                inputs,
                (*optional::<TNode<JSDispatchHandleT>>::deref_mut(&raw mut dispatch_handle)).to_node_ptr(),
            );
        }
        for arg in rt::values(args.begin(), args.end()) {
            NodeArray::<16>::add(inputs, arg);
        }
        // Context argument is implicit so isn't counted.
        if (*descriptor).has_context_parameter() {
            NodeArray::<16>::add(inputs, context.to_node_ptr());
        }
        Self::call_stub_n(
            this,
            StubCallMode::CallCodeObject,
            descriptor,
            NodeArray::<16>::size(inputs),
            NodeArray::<16>::data(inputs),
        )
    }

    // LINT.ThenChange(/src/codegen/turboshaft-builtins-assembler-inl.h)

    pub unsafe fn tail_call_stub_then_bytecode_dispatch_impl(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: *mut Node,
        context: *mut Node,
        args: initializer_list<*mut Node>,
    ) {
        let argc = args.size() as i32;
        // Extra arguments not mentioned in the descriptor are passed on the stack.
        let stack_parameter_count = argc.wrapping_sub((*descriptor).get_register_parameter_count());
        let call_descriptor = Linkage::get_stub_call_descriptor(
            Self::zone(this),
            descriptor,
            stack_parameter_count,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        rt::local!(inputs = NodeArray::<8>::construct());
        NodeArray::<8>::add(inputs, target);
        for arg in rt::values(args.begin(), args.end()) {
            NodeArray::<8>::add(inputs, arg);
        }
        NodeArray::<8>::add(inputs, context);
        RawMachineAssembler::tail_call_n(
            Self::raw_assembler(this),
            call_descriptor,
            NodeArray::<8>::size(inputs),
            NodeArray::<8>::data(inputs),
        );
    }

    pub unsafe fn tail_call_bytecode_dispatch(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<RawPtrT>,
        args: TNode<Object>,
        args_2: TNode<IntPtrT>,
        args_3: TNode<BytecodeArray>,
        args_4: TNode<ExternalReference>,
    ) {
        let call_descriptor = Linkage::get_bytecode_dispatch_call_descriptor(
            Self::zone(this),
            descriptor,
            (*descriptor).get_stack_parameter_count(),
        );
        let mut nodes: [*mut Node; 5] = [
            target.to_node_ptr(),
            args.to_node_ptr(),
            args_2.to_node_ptr(),
            args_3.to_node_ptr(),
            args_4.to_node_ptr(),
        ];
        let _cmp = cmp_eq_impl_i32_usize((*descriptor).get_parameter_count().wrapping_add(1), arraysize!(nodes));
        rt::check!(_cmp, v8_fatal, c"descriptor.GetParameterCount() + 1 == (sizeof(ArraySizeHelper(nodes)))");
        RawMachineAssembler::tail_call_n(
            Self::raw_assembler(this),
            call_descriptor,
            arraysize_2!(nodes),
            &raw mut nodes as *const *mut Node,
        );
    }

    /// Tailcalls to the given code object with js_call linkage. The JS arguments
    /// (including receiver) are supposed to be already on the stack.
    /// This is a building block for implementing trampoline stubs that are
    /// installed instead of code objects with js_call linkage.
    /// Note that no arguments adaption is going on here - all the JavaScript
    /// arguments are left on the stack unmodified. Therefore, this tail call can
    /// only be used after arguments adaptation has been performed already.
    pub unsafe fn tail_call_js_code(
        this: *mut Self,
        code: TNode<Code>,
        context: TNode<Context>,
        function: TNode<JSFunction>,
        new_target: TNode<Object>,
        arg_count: TNode<Int32T>,
        dispatch_handle: TNode<JSDispatchHandleT>,
    ) {
        let descriptor = JSTrampolineDescriptor::new();
        let call_descriptor = Linkage::get_stub_call_descriptor(
            Self::zone(this),
            &raw const descriptor.base.base.base,
            StaticCallInterfaceDescriptor::<JSTrampolineDescriptor>::get_stack_parameter_count::<
                4,
                FirstInvalidRegisterHelper<4, 1>,
                FirstInvalidRegisterHelper<4, 2>,
                2,
                FirstInvalidRegisterHelper<4, 3>,
                3,
                FirstInvalidRegisterHelper_2<4>,
                4,
                (),
                0,
                (),
                0,
                JSTrampolineDescriptor,
                { MAX_REGISTER_PARAMS },
            >(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::FixedTargetRegister),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let mut nodes: [*mut Node; 6] = [
            code.to_node_ptr(),
            function.to_node_ptr(),
            new_target.to_node_ptr(),
            arg_count.to_node_ptr(),
            dispatch_handle.to_node_ptr(),
            context.to_node_ptr(),
        ];
        // + 2 for code and context.
        let _cmp = cmp_eq_impl_i32_usize(
            StaticCallInterfaceDescriptor::<JSTrampolineDescriptor>::get_parameter_count().wrapping_add(2),
            arraysize!(nodes),
        );
        rt::check!(_cmp, v8_fatal, c"descriptor.GetParameterCount() + 2 == (sizeof(ArraySizeHelper(nodes)))");
        RawMachineAssembler::tail_call_n(
            Self::raw_assembler(this),
            call_descriptor,
            arraysize_2!(nodes),
            &raw mut nodes as *const *mut Node,
        );
    }

    pub unsafe fn call_c_function_n(
        this: *mut Self,
        signature: *mut MachineSignature,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        let call_descriptor = Linkage::get_simplified_c_descriptor(
            Self::zone(this),
            signature,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        RawMachineAssembler::call_n(Self::raw_assembler(this), call_descriptor, input_count, inputs)
    }

    pub unsafe fn call_c_function_with_args(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        args: initializer_list<pair<MachineType, *mut Node>>,
    ) -> *mut Node {
        RawMachineAssembler::call_c_function_with_args(Self::raw_assembler(this), function, return_type, args)
    }

    pub unsafe fn call_c_function_without_function_descriptor(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        args: initializer_list<pair<MachineType, *mut Node>>,
    ) -> *mut Node {
        RawMachineAssembler::call_c_function_without_function_descriptor(
            Self::raw_assembler(this),
            function,
            return_type,
            args,
        )
    }

    pub unsafe fn call_c_function_with_caller_saved_registers(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        mode: SaveFPRegsMode,
        args: initializer_list<pair<MachineType, *mut Node>>,
    ) -> *mut Node {
        RawMachineAssembler::call_c_function_with_caller_saved_registers(
            Self::raw_assembler(this),
            function,
            return_type,
            mode,
            args,
        )
    }

    pub unsafe fn goto(this: *mut Self, label: *mut CodeAssemblerLabel) {
        CodeAssemblerLabel::merge_variables(label);
        RawMachineAssembler::goto(Self::raw_assembler(this), (*label).label);
    }

    pub unsafe fn goto_if(
        this: *mut Self,
        condition: TNode<IntegralT>,
        true_label: *mut CodeAssemblerLabel,
        goto_hint: GotoHint,
    ) {
        rt::object!(false_label = CodeAssemblerLabel::construct(this, CodeAssemblerLabelType::NonDeferred));
        let mut branch_hint = BranchHint::None;
        if matches!(goto_hint, GotoHint::Label) {
            branch_hint = BranchHint::True;
        } else if matches!(goto_hint, GotoHint::Fallthrough) {
            branch_hint = BranchHint::False;
        }
        Self::branch_integral_t(this, condition, true_label, false_label, branch_hint);
        Self::bind(this, false_label);
    }

    pub unsafe fn goto_if_not(
        this: *mut Self,
        condition: TNode<IntegralT>,
        false_label: *mut CodeAssemblerLabel,
        goto_hint: GotoHint,
    ) {
        rt::object!(true_label = CodeAssemblerLabel::construct(this, CodeAssemblerLabelType::NonDeferred));
        let mut branch_hint = BranchHint::None;
        if matches!(goto_hint, GotoHint::Label) {
            branch_hint = BranchHint::False;
        } else if matches!(goto_hint, GotoHint::Fallthrough) {
            branch_hint = BranchHint::True;
        }
        Self::branch_integral_t(this, condition, true_label, false_label, branch_hint);
        Self::bind(this, true_label);
    }

    pub unsafe fn branch_integral_t(
        this: *mut Self,
        condition: TNode<IntegralT>,
        true_label: *mut CodeAssemblerLabel,
        false_label: *mut CodeAssemblerLabel,
        branch_hint: BranchHint,
    ) {
        let mut constant: i32 = 0;
        if Self::try_to_int32_constant(this, condition, &raw mut constant) {
            if (CodeAssemblerLabel::is_used(true_label) || CodeAssemblerLabel::is_bound(true_label))
                && (CodeAssemblerLabel::is_used(false_label) || CodeAssemblerLabel::is_bound(false_label))
            {
                Self::goto(this, if constant != 0 { true_label } else { false_label });
                return;
            }
        }
        CodeAssemblerLabel::merge_variables(true_label);
        CodeAssemblerLabel::merge_variables(false_label);
        RawMachineAssembler::branch(
            Self::raw_assembler(this),
            condition.to_node_ptr(),
            (*true_label).label,
            (*false_label).label,
            branch_hint,
        );
    }

    pub unsafe fn branch(
        this: *mut Self,
        condition: TNode<BoolT>,
        true_body: *const function_6,
        false_body: *const function_6,
    ) {
        let mut constant: i32 = 0;
        if Self::try_to_int32_constant(this, TNode::<IntegralT>::from_t_node(condition), &raw mut constant) {
            if constant != 0 {
                function_6::call(true_body);
            } else {
                function_6::call(false_body);
            }
            return;
        }
        rt::object!(vtrue = CodeAssemblerLabel::construct(this, CodeAssemblerLabelType::NonDeferred));
        rt::object!(vfalse = CodeAssemblerLabel::construct(this, CodeAssemblerLabelType::NonDeferred));
        Self::branch_integral_t(this, TNode::<IntegralT>::from_t_node(condition), vtrue, vfalse, BranchHint::None);
        Self::bind(this, vtrue);
        function_6::call(true_body);
        Self::bind(this, vfalse);
        function_6::call(false_body);
    }

    pub unsafe fn branch_code_assembler_label(
        this: *mut Self,
        condition: TNode<BoolT>,
        true_label: *mut CodeAssemblerLabel,
        false_body: *const function_6,
    ) {
        let mut constant: i32 = 0;
        if Self::try_to_int32_constant(this, TNode::<IntegralT>::from_t_node(condition), &raw mut constant) {
            if constant != 0 {
                Self::goto(this, true_label);
            } else {
                function_6::call(false_body);
            }
            return;
        }
        rt::object!(vfalse = CodeAssemblerLabel::construct(this, CodeAssemblerLabelType::NonDeferred));
        Self::branch_integral_t(this, TNode::<IntegralT>::from_t_node(condition), true_label, vfalse, BranchHint::None);
        Self::bind(this, vfalse);
        function_6::call(false_body);
    }

    pub unsafe fn branch_code_assembler_label_fn(
        this: *mut Self,
        condition: TNode<BoolT>,
        true_body: *const function_6,
        false_label: *mut CodeAssemblerLabel,
    ) {
        let mut constant: i32 = 0;
        if Self::try_to_int32_constant(this, TNode::<IntegralT>::from_t_node(condition), &raw mut constant) {
            if constant != 0 {
                function_6::call(true_body);
            } else {
                Self::goto(this, false_label);
            }
            return;
        }
        rt::object!(vtrue = CodeAssemblerLabel::construct(this, CodeAssemblerLabelType::NonDeferred));
        Self::branch_integral_t(this, TNode::<IntegralT>::from_t_node(condition), vtrue, false_label, BranchHint::None);
        Self::bind(this, vtrue);
        function_6::call(true_body);
    }

    pub unsafe fn switch_i32(
        this: *mut Self,
        index: *mut Node,
        default_label: *mut CodeAssemblerLabel,
        case_values: *const i32,
        case_labels: *mut *mut CodeAssemblerLabel,
        case_count: usize,
    ) {
        let labels = Zone::allocate_array::<*mut RawMachineLabel>(Self::zone(this), case_count);
        for i in 0..case_count {
            *labels.add(i) = (**case_labels.add(i)).label;
            CodeAssemblerLabel::merge_variables(*case_labels.add(i));
        }
        CodeAssemblerLabel::merge_variables(default_label);
        RawMachineAssembler::switch(
            Self::raw_assembler(this),
            index,
            (*default_label).label,
            case_values,
            labels,
            case_count,
        );
    }

    pub unsafe fn switch(
        this: *mut Self,
        index: *mut Node,
        default_label: *mut CodeAssemblerLabel,
        cases: *const initializer_list<pair<InstanceType, *mut CodeAssemblerLabel>>,
    ) {
        let case_count = (*cases).size();
        let labels = Zone::allocate_array::<*mut RawMachineLabel>(Self::zone(this), case_count);
        let mut i: usize = 0;
        rt::object!(SmallVector<i32, 8>, case_values = <SmallVector<i32, 8>>::construct_with_size::<{ INLINE_SIZE_8 }>(case_count, rt::zeroed!(allocator<i32>)));
        for at_1 in rt::each((*cases).begin(), (*cases).end()) {
            let pair { first: value, second: label } = *at_1;
            *labels.add(i) = (*label).label;
            CodeAssemblerLabel::merge_variables(label);
            *<SmallVector<i32, 8>>::index_mut(case_values, i) = value as i32;
            i = i.wrapping_add(1);
        }
        CodeAssemblerLabel::merge_variables(default_label);
        RawMachineAssembler::switch(
            Self::raw_assembler(this),
            index,
            (*default_label).label,
            <SmallVector<i32, 8>>::data_mut(case_values),
            labels,
            case_count,
        );
    }

    pub unsafe fn unaligned_load_supported(this: *const Self, rep: MachineRepresentation) -> bool {
        MachineOperatorBuilder::unaligned_load_supported(RawMachineAssembler::machine(Self::raw_assembler(this)), rep)
    }

    pub unsafe fn unaligned_store_supported(this: *const Self, rep: MachineRepresentation) -> bool {
        MachineOperatorBuilder::unaligned_store_supported(RawMachineAssembler::machine(Self::raw_assembler(this)), rep)
    }

    /// RawMachineAssembler delegate helpers:
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { RawMachineAssembler::isolate(Self::raw_assembler(this)) }

    /// Helpers which delegate to RawMachineAssembler.
    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory(Self::isolate(this)) }

    pub unsafe fn zone(this: *const Self) -> *mut Zone { RawMachineAssembler::zone(Self::raw_assembler(this)) }

    pub unsafe fn is_exception_handler_active(this: *const Self) -> bool {
        !vector::<*mut CodeAssemblerExceptionHandlerLabel, allocator<*mut CodeAssemblerExceptionHandlerLabel>>::empty(
            &raw const (*(*this).state).exception_handler_labels,
        )
    }

    pub unsafe fn raw_assembler(this: *const Self) -> *mut RawMachineAssembler { (*(*this).state).raw_assembler.get() }

    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*(*this).state).jsgraph }
}

/// The core implementation of Variable is stored through an indirection so
/// that it can outlive the often block-scoped Variable declarations. This is
/// needed to ensure that variable binding and merging through phis can
/// properly be verified.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerVariableImpl {
    pub value: *mut Node,
    pub rep: MachineRepresentation,
    pub var_id: u32,
}

impl CodeAssemblerVariableImpl {
    #[inline]
    pub unsafe fn new(rep: MachineRepresentation, id: u32) -> Self {
        Self { value: std::ptr::null_mut::<Node>(), rep, var_id: id }
    }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.var_id < other.var_id }
}

impl ImplComparator {
    pub unsafe fn call(
        this: *const Self,
        a: *const CodeAssemblerVariableImpl,
        b: *const CodeAssemblerVariableImpl,
    ) -> bool {
        (*a).lt(*b)
    }
}

impl CodeAssemblerVariable {
    pub unsafe fn construct(this: *mut Self, assembler: *mut CodeAssembler, rep: MachineRepresentation) {
        (*this).impl_ = Zone::make::<CodeAssemblerVariableImpl>(
            CodeAssembler::zone(assembler),
            CodeAssemblerVariableImpl::new(rep, CodeAssemblerState::next_variable_id(CodeAssembler::state(assembler))),
        );
        (*this).state = CodeAssembler::state(assembler);
        SetCodeAssemblerVariableImpl::insert_copy(&raw mut (*(*this).state).variables.base, &raw const (*this).impl_);
    }

    pub unsafe fn construct_with_initial_value(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        rep: MachineRepresentation,
        initial_value: *mut Node,
    ) {
        Self::construct(this, assembler, rep);
        Self::bind(this, initial_value);
    }

    pub unsafe fn destroy(this: *mut Self) {
        SetCodeAssemblerVariableImpl::erase_k(&raw mut (*(*this).state).variables.base, &raw const (*this).impl_);
    }

    pub unsafe fn bind(this: *mut Self, value: *mut Node) { (*(*this).impl_).value = value; }

    pub unsafe fn value(this: *const Self) -> *mut Node { (*(*this).impl_).value }

    pub unsafe fn rep(this: *const Self) -> MachineRepresentation { (*(*this).impl_).rep }

    pub unsafe fn is_bound(this: *const Self) -> bool { !(*(*this).impl_).value.is_null() }
}

pub unsafe fn print_code_assembler_variable_impl(
    os: *mut ostream,
    impl_: *const CodeAssemblerVariableImpl,
) -> *mut ostream {
    os
}

pub unsafe fn print_code_assembler_variable(os: *mut ostream, variable: *const CodeAssemblerVariable) -> *mut ostream {
    os
}

impl CodeAssemblerLabel {
    pub unsafe fn construct_with_vars_count(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        vars_count: usize,
        vars: *const *mut CodeAssemblerVariable,
        type_: CodeAssemblerLabelType,
    ) {
        (*this).bound = false;
        (*this).merge_count = 0;
        (*this).state = CodeAssembler::state(assembler);
        (*this).label = std::ptr::null_mut::<RawMachineLabel>();
        MapNodeCodeAssemblerVariableImpl::construct(&raw mut (*this).variable_phis);
        MapNodeVector::construct(&raw mut (*this).variable_merges);
        (*this).label = Zone::make::<RawMachineLabel>(
            CodeAssembler::zone(assembler),
            RawMachineLabel::new(if matches!(type_, CodeAssemblerLabelType::Deferred) {
                RawMachineLabelType::Deferred
            } else {
                RawMachineLabelType::NonDeferred
            }),
        );
        for i in 0..vars_count {
            *MapNodeCodeAssemblerVariableImpl::index_copy(
                &raw mut (*this).variable_phis,
                &raw const (**vars.add(i)).impl_,
            ) = std::ptr::null_mut::<Node>();
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        RawMachineLabel::destroy((*this).label);
        MapNodeVector::destroy::<__tree_node<ValueTypeNode, PairCodeAssemblerVariableImplConst>, ()>(
            &raw mut (*this).variable_merges,
        );
        MapNodeCodeAssemblerVariableImpl::destroy_2::<allocator<TreeNodeNodeCodeAssemblerVariableImpl>>(
            &raw mut (*this).variable_phis,
        );
    }
}

rt::forward!(CodeAssemblerLabel as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl CodeAssemblerLabel {
    pub unsafe fn merge_variables(this: *mut Self) {
        (*this).merge_count = (*this).merge_count.wrapping_add(1);
        let mut begin = SetCodeAssemblerVariableImpl::begin_mut(&raw mut (*(*this).state).variables.base);
        let end = SetCodeAssemblerVariableImpl::end_mut(&raw mut (*(*this).state).variables.base);
        while ne_tree_const_iterator::<
            *mut CodeAssemblerVariableImpl,
            __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>,
        >(begin, end)
        {
            let var = *__tree_const_iterator::<
                *mut CodeAssemblerVariableImpl,
                *mut __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>,
            >::deref::<*mut CodeAssemblerVariableImpl>(&raw const begin);
            let mut count: usize = 0;
            let node = (*var).value;
            if !node.is_null() {
                let i = MapNodeVector::find_mut_5(&raw mut (*this).variable_merges, &raw const var);
                if ne::<
                    *mut CodeAssemblerVariableImpl,
                    vector<*mut Node, allocator<*mut Node>>,
                    __tree_node<ValueTypeNode, PairCodeAssemblerVariableImplConst>,
                >(i, MapNodeVector::end_mut(&raw mut (*this).variable_merges))
                {
                    vector::<*mut Node, allocator<*mut Node>>::push_back_copy(
                        &raw mut (*MapIteratorNodeVector::arrow(&raw const i)).second,
                        node,
                    );
                    count = vector::<*mut Node, allocator<*mut Node>>::size(
                        &raw const (*MapIteratorNodeVector::arrow(&raw const i)).second,
                    );
                } else {
                    count = 1;
                    {
                        rt::temp!(t, vector<*mut Node, allocator<*mut Node>>);
                        *t.p() = vector::<*mut Node, allocator<*mut Node>>::with_n_and_x(1, &raw const node);
                        let a = t.live();
                        vector::<*mut Node, allocator<*mut Node>>::assign_move(
                            MapNodeVector::index_copy(&raw mut (*this).variable_merges, &raw const var),
                            a,
                        );
                    }
                }
            }
            // If the following asserts, then you've jumped to a label without a bound
            // variable along that path that expects to merge its value into a phi.
            // This can also occur if a label is bound that is never jumped to.
            // If the label is already bound, we already know the set of variables to
            // merge and phi nodes have already been created.
            if (*this).bound {
                let phi = MapNodeCodeAssemblerVariableImpl::find_mut_5(&raw mut (*this).variable_phis, &raw const var);
                if ne::<*mut CodeAssemblerVariableImpl, *mut Node, TreeNodeNodeCodeAssemblerVariableImpl>(
                    phi,
                    MapNodeCodeAssemblerVariableImpl::end_mut(&raw mut (*this).variable_phis),
                ) {
                    RawMachineAssembler::append_phi_input(
                        (*(*this).state).raw_assembler.arrow(),
                        (*MapIteratorNodeCodeAssemblerVariableImpl::arrow(&raw const phi)).second,
                        node,
                    );
                } else {
                    let i = MapNodeVector::find_mut_5(&raw mut (*this).variable_merges, &raw const var);
                    ne::<
                        *mut CodeAssemblerVariableImpl,
                        vector<*mut Node, allocator<*mut Node>>,
                        __tree_node<ValueTypeNode, PairCodeAssemblerVariableImplConst>,
                    >(i, MapNodeVector::end_mut(&raw mut (*this).variable_merges));
                }
            }
            __tree_const_iterator::<
                *mut CodeAssemblerVariableImpl,
                *mut __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>,
            >::inc(&raw mut begin);
        }
    }

    pub unsafe fn bind(this: *mut Self) {
        RawMachineAssembler::bind((*(*this).state).raw_assembler.arrow(), (*this).label);
        Self::update_variables_after_bind(this);
    }

    pub unsafe fn update_variables_after_bind(this: *mut Self) {
        // Make sure that all variables that have changed along any path up to this
        // point are marked as merge variables.
        let mut begin = SetCodeAssemblerVariableImpl::begin_mut(&raw mut (*(*this).state).variables.base);
        let end = SetCodeAssemblerVariableImpl::end_mut(&raw mut (*(*this).state).variables.base);
        while ne_tree_const_iterator::<
            *mut CodeAssemblerVariableImpl,
            __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>,
        >(begin, end)
        {
            let var = *__tree_const_iterator::<
                *mut CodeAssemblerVariableImpl,
                *mut __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>,
            >::deref::<*mut CodeAssemblerVariableImpl>(&raw const begin);
            let mut shared_value: *mut Node = std::ptr::null_mut::<Node>();
            let i = MapNodeVector::find_mut_5(&raw mut (*this).variable_merges, &raw const var);
            if ne::<
                *mut CodeAssemblerVariableImpl,
                vector<*mut Node, allocator<*mut Node>>,
                __tree_node<ValueTypeNode, PairCodeAssemblerVariableImplConst>,
            >(i, MapNodeVector::end_mut(&raw mut (*this).variable_merges))
            {
                let range = &raw mut (*MapIteratorNodeVector::arrow(&raw const i)).second;
                for value in rt::values(
                    vector::<*mut Node, allocator<*mut Node>>::begin_mut(range).__i,
                    vector::<*mut Node, allocator<*mut Node>>::end_mut(range).__i,
                ) {
                    if value != shared_value {
                        if shared_value.is_null() {
                            shared_value = value;
                        } else {
                            *MapNodeCodeAssemblerVariableImpl::index_copy(
                                &raw mut (*this).variable_phis,
                                &raw const var,
                            ) = std::ptr::null_mut::<Node>();
                        }
                    }
                }
            }
            __tree_const_iterator::<
                *mut CodeAssemblerVariableImpl,
                *mut __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>,
            >::inc(&raw mut begin);
        }
        let mut begin_2 = MapNodeCodeAssemblerVariableImpl::begin_mut(&raw mut (*this).variable_phis);
        let end_2 = MapNodeCodeAssemblerVariableImpl::end_mut(&raw mut (*this).variable_phis);
        while ne::<*mut CodeAssemblerVariableImpl, *mut Node, TreeNodeNodeCodeAssemblerVariableImpl>(begin_2, end_2) {
            let var = *MapIteratorNodeCodeAssemblerVariableImpl::deref(&raw const begin_2);
            let var_impl = var.first;
            let i = MapNodeVector::find_mut_5(&raw mut (*this).variable_merges, &raw const var_impl);
            let phi = RawMachineAssembler::phi_i32(
                (*(*this).state).raw_assembler.arrow(),
                (*var.first).rep,
                (*this).merge_count as i32,
                vector::<*mut Node, allocator<*mut Node>>::index_mut(
                    &raw mut (*MapIteratorNodeVector::arrow(&raw const i)).second,
                    0,
                ),
            );
            *MapNodeCodeAssemblerVariableImpl::index_copy(&raw mut (*this).variable_phis, &raw const var_impl) = phi;
            MapIteratorNodeCodeAssemblerVariableImpl::inc(&raw mut begin_2);
        }
        // Bind all variables to a merge phi, the common value along all paths or
        // null.
        let mut begin_3 = SetCodeAssemblerVariableImpl::begin_mut(&raw mut (*(*this).state).variables.base);
        let end_3 = SetCodeAssemblerVariableImpl::end_mut(&raw mut (*(*this).state).variables.base);
        while ne_tree_const_iterator::<
            *mut CodeAssemblerVariableImpl,
            __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>,
        >(begin_3, end_3)
        {
            let var = *__tree_const_iterator::<
                *mut CodeAssemblerVariableImpl,
                *mut __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>,
            >::deref::<*mut CodeAssemblerVariableImpl>(&raw const begin_3);
            let i = MapNodeCodeAssemblerVariableImpl::find_mut_5(&raw mut (*this).variable_phis, &raw const var);
            if ne::<*mut CodeAssemblerVariableImpl, *mut Node, TreeNodeNodeCodeAssemblerVariableImpl>(
                i,
                MapNodeCodeAssemblerVariableImpl::end_mut(&raw mut (*this).variable_phis),
            ) {
                (*var).value = (*MapIteratorNodeCodeAssemblerVariableImpl::arrow(&raw const i)).second;
            } else {
                let j = MapNodeVector::find_mut_5(&raw mut (*this).variable_merges, &raw const var);
                if ne::<
                    *mut CodeAssemblerVariableImpl,
                    vector<*mut Node, allocator<*mut Node>>,
                    __tree_node<ValueTypeNode, PairCodeAssemblerVariableImplConst>,
                >(j, MapNodeVector::end_mut(&raw mut (*this).variable_merges))
                    && vector::<*mut Node, allocator<*mut Node>>::size(
                        &raw const (*MapIteratorNodeVector::arrow(&raw const j)).second,
                    ) == (*this).merge_count
                {
                    (*var).value = *vector::<*mut Node, allocator<*mut Node>>::back_mut(
                        &raw mut (*MapIteratorNodeVector::arrow(&raw const j)).second,
                    );
                } else {
                    (*var).value = std::ptr::null_mut::<Node>();
                }
            }
            __tree_const_iterator::<
                *mut CodeAssemblerVariableImpl,
                *mut __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>,
            >::inc(&raw mut begin_3);
        }
        (*this).bound = true;
    }
}

impl CodeAssemblerParameterizedLabelBase {
    pub unsafe fn add_inputs(this: *mut Self, inputs: *mut vector<*mut Node, allocator<*mut Node>>) {
        if !vector::<*mut Node, allocator<*mut Node>>::empty(&raw const (*this).phi_nodes) {
            let mut i: usize = 0;
            while i < vector::<*mut Node, allocator<*mut Node>>::size(inputs) {
                'next: {
                    // We use {nullptr} as a sentinel for an uninitialized value.
                    if (*vector::<*mut Node, allocator<*mut Node>>::index_mut(&raw mut (*this).phi_nodes, i)).is_null()
                    {
                        break 'next;
                    }
                    RawMachineAssembler::append_phi_input(
                        (*(*this).state).raw_assembler.arrow(),
                        *vector::<*mut Node, allocator<*mut Node>>::index_mut(&raw mut (*this).phi_nodes, i),
                        *vector::<*mut Node, allocator<*mut Node>>::index_mut(inputs, i),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < vector::<*mut Node, allocator<*mut Node>>::size(inputs) {
                vector::<*mut Node, allocator<*mut Node>>::push_back_copy(
                    VectorNodeVector::index_mut(&raw mut (*this).phi_inputs, i),
                    *vector::<*mut Node, allocator<*mut Node>>::index_mut(inputs, i),
                );
                i += 1;
            }
        }
    }

    pub unsafe fn create_phi(
        this: *mut Self,
        rep: MachineRepresentation,
        inputs: *const vector<*mut Node, allocator<*mut Node>>,
    ) -> *mut Node {
        for input in rt::values(
            vector::<*mut Node, allocator<*mut Node>>::begin(inputs).__i,
            vector::<*mut Node, allocator<*mut Node>>::end(inputs).__i,
        ) {
            // We use {nullptr} as a sentinel for an uninitialized value. We must not
            // create phi nodes for these.
            if input.is_null() {
                return std::ptr::null_mut::<Node>();
            }
        }
        RawMachineAssembler::phi_i32(
            (*(*this).state).raw_assembler.arrow(),
            rep,
            vector::<*mut Node, allocator<*mut Node>>::size(inputs) as i32,
            vector::<*mut Node, allocator<*mut Node>>::front(inputs),
        )
    }

    pub unsafe fn create_phis(
        this: *mut Self,
        representations: *mut vector<MachineRepresentation, allocator<MachineRepresentation>>,
    ) -> *const vector<*mut Node, allocator<*mut Node>> {
        vector::<*mut Node, allocator<*mut Node>>::reserve(
            &raw mut (*this).phi_nodes,
            VectorNodeVector::size(&raw const (*this).phi_inputs),
        );
        let mut i: usize = 0;
        while i < VectorNodeVector::size(&raw const (*this).phi_inputs) {
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                &raw mut (*this).phi_nodes,
                Self::create_phi(
                    this,
                    *vector::<MachineRepresentation, allocator<MachineRepresentation>>::index_mut(representations, i),
                    VectorNodeVector::index_mut(&raw mut (*this).phi_inputs, i),
                ),
            );
            i += 1;
        }
        &raw const (*this).phi_nodes
    }
}

impl CodeAssemblerState {
    pub unsafe fn push_exception_handler(this: *mut Self, label: *mut CodeAssemblerExceptionHandlerLabel) {
        vector::<*mut CodeAssemblerExceptionHandlerLabel, allocator<*mut CodeAssemblerExceptionHandlerLabel>>::push_back_copy(&raw mut (*this).exception_handler_labels, label);
    }

    pub unsafe fn pop_exception_handler(this: *mut Self) {
        vector::<*mut CodeAssemblerExceptionHandlerLabel, allocator<*mut CodeAssemblerExceptionHandlerLabel>>::pop_back(
            &raw mut (*this).exception_handler_labels,
        );
    }
}

impl ScopedExceptionHandler {
    pub unsafe fn construct(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        label: *mut CodeAssemblerExceptionHandlerLabel,
    ) {
        (*this).has_handler = !label.is_null();
        (*this).assembler = assembler;
        (*this).compatibility_label = std::ptr::null_mut::<CodeAssemblerLabel>();
        (*this).label =
            unique_ptr::<CodeAssemblerExceptionHandlerLabel, default_delete<CodeAssemblerExceptionHandlerLabel>>::new();
        (*this).exception = std::ptr::null_mut::<TypedCodeAssemblerVariable<Object>>();
        if (*this).has_handler {
            CodeAssemblerState::push_exception_handler(CodeAssembler::state((*this).assembler), label);
        }
    }

    /// Use this constructor for compatability/ports of old CSA code only. New code
    /// should use the CodeAssemblerExceptionHandlerLabel version.
    pub unsafe fn construct_code_assembler_label(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        label: *mut CodeAssemblerLabel,
        exception: *mut TypedCodeAssemblerVariable<Object>,
    ) {
        (*this).has_handler = !label.is_null();
        (*this).assembler = assembler;
        (*this).compatibility_label = label;
        (*this).label =
            unique_ptr::<CodeAssemblerExceptionHandlerLabel, default_delete<CodeAssemblerExceptionHandlerLabel>>::new();
        (*this).exception = exception;
        if (*this).has_handler {
            unique_ptr::<CodeAssemblerExceptionHandlerLabel, default_delete<CodeAssemblerExceptionHandlerLabel>>::assign_move_unique_ptr(&raw mut (*this).label, &mut rt::scoped(make_unique_code_assembler::<CodeAssemblerExceptionHandlerLabel>(assembler, CodeAssemblerLabelType::Deferred)).0);
            CodeAssemblerState::push_exception_handler(CodeAssembler::state((*this).assembler), (*this).label.get());
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        if (*this).has_handler {
            CodeAssemblerState::pop_exception_handler(CodeAssembler::state((*this).assembler));
        }
        if (*this).label.to_bool()
            && CodeAssemblerParameterizedLabelBase::is_used(
                (*this).label.arrow() as *const CodeAssemblerParameterizedLabelBase
            )
        {
            rt::object!(skip = CodeAssemblerLabel::construct((*this).assembler, CodeAssemblerLabelType::NonDeferred));
            let inside_block = CodeAssemblerState::inside_block(CodeAssembler::state((*this).assembler));
            if inside_block {
                CodeAssembler::goto((*this).assembler, skip);
            }
            let mut e = TNode::<JSAny>::new();
            CodeAssembler::bind_code_assembler_exception_handler_label(
                (*this).assembler,
                (*this).label.get(),
                &raw mut e,
            );
            if !(*this).exception.is_null() {
                TypedCodeAssemblerVariable::<Object>::assign((*this).exception, TNode::<Object>::from_t_node_js_any(e));
            }
            CodeAssembler::goto((*this).assembler, (*this).compatibility_label);
            if inside_block {
                CodeAssembler::bind((*this).assembler, skip);
            }
        }
        unique_ptr::<CodeAssemblerExceptionHandlerLabel, default_delete<CodeAssemblerExceptionHandlerLabel>>::destroy_2::<
            (),
        >(&raw mut (*this).label);
    }
}
