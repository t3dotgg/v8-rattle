// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.cc, src/compiler/code-assembler.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::include::v8_internal::{MB, kSmiShiftSize};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_8f9f_18f9f, unique_ptr_RawMachineAssembler, unique_ptr_TurbofanCompilationJob,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__thread::this_thread::yield_;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_Impl_ptr_eb42, __tree_iterator_6f39,
    __tree_iterator_bb2d, __tree_node_3428, __tree_node_bd7b,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_make_pair_T_T_525_9be21, pair, pair_MachineType_0b8e,
};
use crate::lib::__vector::vector::{
    __Cr_vector_Node_ptr_6063a, vector_JsType, vector_a344, vector_pair_const_i8_ptr_i32, vector_vector_Node_ptr,
};
use crate::lib::deque::__Cr_deque_04573;
use crate::lib::initializer_list::{initializer_list, initializer_list_a159, initializer_list_pair_MachineType_Node_ptr};
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_Impl_ptr_Node_ptr_ImplComparator, map_Impl_ptr_e5d5};
use crate::lib::set::set_Impl_ptr_7e4c;
use crate::lib::source_location::{__Cr_source_location___impl_value_00299, source_location};
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::LazyDeoptOnThrowTag;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpEQImpl_i32_usize, V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::macros::{Use, base_bit_cast_T_144_2b5b3, base_bit_cast_T_144_78137};
use crate::src::base::platform::platform::OS;
use crate::src::base::small_vector::{SmallVector_i32_8, base_kInlineSize_ff5f3};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::constants_table_builder::BuiltinsConstantsTableBuilder;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::compiler::{CompilationJob, OptimizedCompilationJob, TurbofanCompilationJob};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CallInterfaceDescriptor, JSTrampolineDescriptor, StaticCallInterfaceDescriptor,
};
use crate::src::codegen::machine_type::{CanBeTaggedPointer, MachineRepresentation, MachineType, machine_representation};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::tnode::{
    BoolT, ExternalPointerHandleT, Float16RawBitsT, Float32T, Float64T, I8x16T, Int32T, Int64T, IntPtrT, IntegralT,
    JSDispatchHandleT, PairT, PhiMachineRepresentationOf_JSAny, PhiMachineRepresentationOf_RawPtrT, RawPtrT, TNode,
    TNode_JSPrototype, TNode_Number, TNode_PairT_Int32T_BoolT, TNode_PairT_Int64T_BoolT, TNode_PairT_IntPtrT_BoolT,
    TNode_PairT_Word32T_Word32T, TNode_Union_FeedbackVector_Undefined, Uint16T, Uint32T, Uint64T, Uint8T, UintPtrT,
    Word32T, Word64T, WordT, internal_MachineTypeOf_f5527,
};
use crate::src::common::globals::{
    AllocationType, BranchHint, GotoHint, JSParameterCount, SaveFPRegsMode, StubCallMode, branch_hint, goto_hint,
    kJSCallClosureParameterIndex, stub_call_mode,
};
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::globals::memory_access_kind;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{
    AtomicLoadParameters, AtomicStoreParameters, MachineOperatorBuilder, truncate_kind,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{HeapObjectMatcher, IntMatcher, ValueMatcher};
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::raw_machine_assembler::{RawMachineAssembler, RawMachineLabel};
use crate::src::compiler::turbofan_graph::{GraphDecorator, TFGraph};
use crate::src::compiler::write_barrier_kind::{
    WriteBarrierKind, kAssertNoWriteBarrier, kEphemeronKeyWriteBarrier, kFullWriteBarrier, kMapWriteBarrier,
    kNoWriteBarrier, kTrustedPointerWriteBarrier,
};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::logging::CmpEQImpl_i32_isize;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_fb45;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::isolate_data_fields::{IsolateFieldId, isolate_field_id};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::counters::Counters;
use crate::src::numbers::conversions::DoubleToSmiInteger;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind};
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
use crate::src::objects::heap_object::{HeapObject, IsInstructionStream};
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
use crate::src::objects::js_regexp::{JSRegExp, RegExpData};
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::microtask::Microtask;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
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
use crate::src::objects::string::{InternalizedString, SeqOneByteString, String_};
use crate::src::objects::struct_::{AccessorPair, ForInEnumeratorHolder};
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{
    JSAny, JSAnyNotSmi, JSAnyOrSharedFunctionInfo, JSCallable, MaybeObject, Numeric,
    Union_HeapObject_Smi_Weak_HeapObject, Union_JSReceiver_Map_Tuple2_TheHole, Union_Smi_HeapNumber_bc61,
    Union_Smi_Object_aab6, internal_Union_e13b5,
};
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
use crate::src::wasm::wasm_objects::{WasmInternalFunction, WasmStruct, WasmTrustedInstanceData};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{ZoneSet_Impl_ptr_ImplComparator, ZoneVector};
#[cfg(feature = "builtins")]
use crate::src::base::macros::implicit_cast;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::codegen::tnode::internal_value_3bd4d;

impl CodeAssemblerState {
    /// Create with CallStub linkage.
    /// |result_size| specifies the number of results returned by the stub.
    /// TODO(rmcilroy): move result_size to the CallInterfaceDescriptor.
    pub unsafe fn ctor_CallInterfaceDescriptor_ref(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        descriptor: *const CallInterfaceDescriptor,
        kind: CodeKind,
        name: *const i8,
        builtin: Builtin,
    ) {
        Self::ctor(
            this,
            isolate,
            zone,
            Linkage::GetStubCallDescriptor(
                zone,
                descriptor,
                (*descriptor).GetStackParameterCount(),
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
                stub_call_mode::kCallCodeObject,
            ),
            kind,
            name,
            builtin,
        );
    }

    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        call_descriptor: *mut CallDescriptor,
        kind: CodeKind,
        name: *const i8,
        builtin: Builtin,
    ) {
        let p_1 = rt::operator_new(size_of::<RawMachineAssembler>()) as *mut RawMachineAssembler;
        RawMachineAssembler::ctor(
            p_1,
            isolate,
            Zone::New_TFGraph(zone, zone),
            call_descriptor,
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).raw_assembler_ = unique_ptr_RawMachineAssembler::new_165(p_1);
        (*this).kind_ = kind;
        (*this).name_ = name;
        (*this).builtin_ = builtin;
        (*this).code_generated_ = false;
        ZoneSet_Impl_ptr_ImplComparator::ctor(&raw mut (*this).variables_, zone);
        (*this).call_prologue_ = __Cr_function_fn_d0930::new();
        (*this).call_epilogue_ = __Cr_function_fn_d0930::new();
        (*this).exception_handler_labels_ = vector_a344::new();
        (*this).next_variable_id_ = 0;
        (*this).jsgraph_ = Zone::New_JSGraph(
            zone,
            isolate,
            RawMachineAssembler::graph((*this).raw_assembler_.op_arrow()),
            RawMachineAssembler::common((*this).raw_assembler_.op_arrow()),
            Zone::New_JSOperatorBuilder(zone, zone),
            RawMachineAssembler::simplified((*this).raw_assembler_.op_arrow()),
            RawMachineAssembler::machine((*this).raw_assembler_.op_arrow()),
        );
        (*this).macro_call_stack_ = vector_pair_const_i8_ptr_i32::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        vector_pair_const_i8_ptr_i32::__Cr_dtor_6810b(&raw mut (*this).macro_call_stack_);
        vector_a344::__Cr_dtor_6810b(&raw mut (*this).exception_handler_labels_);
        __Cr_function_fn_d0930::dtor(&raw mut (*this).call_epilogue_);
        __Cr_function_fn_d0930::dtor(&raw mut (*this).call_prologue_);
        ZoneSet_Impl_ptr_ImplComparator::internal_dtor_bd1c5(&raw mut (*this).variables_);
        unique_ptr_RawMachineAssembler::__Cr_dtor_e449d(&raw mut (*this).raw_assembler_);
    }

    pub unsafe fn parameter_count(this: *const Self) -> i32 {
        RawMachineAssembler::parameter_count((*this).raw_assembler_.op_arrow()) as i32
    }
}

impl CodeAssembler {
    pub unsafe fn dtor(this: *mut Self) {}
}

impl CodeAssemblerState {
    pub unsafe fn InsideBlock(this: *mut Self) -> bool {
        RawMachineAssembler::InsideBlock((*this).raw_assembler_.op_arrow())
    }

    pub unsafe fn SetInitialDebugInformation(this: *mut Self, msg: *const i8, file: *const i8, line: i32) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakOnNodeDecorator {
    pub base: GraphDecorator,
    pub node_id_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakOnNodeDecorator_vtable {
    pub destroy: unsafe fn(*mut BreakOnNodeDecorator),
    pub delete: unsafe fn(*mut BreakOnNodeDecorator),
    pub Decorate: unsafe fn(*mut BreakOnNodeDecorator, *mut Node),
}

pub static BreakOnNodeDecorator_VTABLE: rt::Const<(rt::VTable<BreakOnNodeDecorator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BreakOnNodeDecorator_vtable {
            destroy: BreakOnNodeDecorator::dtor,
            delete: |p0| unsafe {
                BreakOnNodeDecorator::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<BreakOnNodeDecorator>());
            },
            Decorate: BreakOnNodeDecorator::Decorate,
        },
    },));

impl BreakOnNodeDecorator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphDecorator::dtor(this as *mut GraphDecorator); }

    #[inline]
    pub unsafe fn new(node_id: u32) -> Self {
        let mut this = Self { base: GraphDecorator::new(), node_id_: node_id };
        this.base.vptr = &raw const BreakOnNodeDecorator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Decorate(this: *mut Self, node: *mut Node) {
        if Node::id(node) == (*this).node_id_ {
            OS::DebugBreak();
        }
    }
}

impl CodeAssembler {
    pub unsafe fn BreakOnNode(this: *mut Self, node_id: i32) {
        let graph = RawMachineAssembler::graph(Self::raw_assembler(this));
        let zone = TFGraph::zone(graph);
        let decorator =
            Zone::internal_New_T_102_41a51::<BreakOnNodeDecorator>(zone, BreakOnNodeDecorator::new(node_id as u32))
                as *mut GraphDecorator;
        TFGraph::AddDecorator(graph, decorator);
    }

    pub unsafe fn RegisterCallGenerationCallbacks(
        this: *mut Self,
        call_prologue: *const __Cr_function_fn_d0930,
        call_epilogue: *const __Cr_function_fn_d0930,
    ) {
        // The callback can be registered only once.
        __Cr_function_fn_d0930::__Cr_op_assign_function_fn_ref_4f41a(
            &raw mut (*(*this).state_).call_prologue_,
            call_prologue,
        );
        __Cr_function_fn_d0930::__Cr_op_assign_function_fn_ref_4f41a(
            &raw mut (*(*this).state_).call_epilogue_,
            call_epilogue,
        );
    }

    pub unsafe fn UnregisterCallGenerationCallbacks(this: *mut Self) {
        __Cr_function_fn_d0930::op_assign(
            &raw mut (*(*this).state_).call_prologue_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        __Cr_function_fn_d0930::op_assign(
            &raw mut (*(*this).state_).call_epilogue_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    /// Calls respective callback registered in the state.
    pub unsafe fn CallPrologue(this: *mut Self) {
        if __Cr_function_fn_d0930::to_bool(&raw const (*(*this).state_).call_prologue_) {
            __Cr_function_fn_d0930::call(&raw const (*(*this).state_).call_prologue_);
        }
    }

    pub unsafe fn CallEpilogue(this: *mut Self) {
        if __Cr_function_fn_d0930::to_bool(&raw const (*(*this).state_).call_epilogue_) {
            __Cr_function_fn_d0930::call(&raw const (*(*this).state_).call_epilogue_);
        }
    }

    pub unsafe fn Word32ShiftIsSafe(this: *const Self) -> bool {
        MachineOperatorBuilder::Word32ShiftIsSafe(RawMachineAssembler::machine(Self::raw_assembler(this)))
    }
}

impl CodeAssembler_BuiltinCompilationScheduler {
    pub unsafe fn dtor(this: *mut Self) {
        // Did you forget to call AwaitAndFinalizeCurrentBatch()?
        let _cmp = CmpEQImpl_i32_usize(0, (*this).current_batch_zone_size_);
        rt::check!(_cmp, V8_Fatal, c"0 == current_batch_zone_size_");
        rt::check!(
            __Cr_deque_04573::<unique_ptr_TurbofanCompilationJob>::empty(&raw const (*this).main_thread_output_queue_),
            V8_Fatal,
            c"main_thread_output_queue_.empty()"
        );
        __Cr_deque_04573::<unique_ptr_TurbofanCompilationJob>::__Cr_dtor_be762(
            &raw mut (*this).main_thread_output_queue_,
        );
    }

    pub unsafe fn CompileCode(this: *mut Self, isolate: *mut Isolate, mut job: unique_ptr_TurbofanCompilationJob) {
        let _job = rt::guard(&raw mut job);
        let kInputZoneBatchSize: usize = 1536 * MB as usize;
        // This must be called from the main thread.
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            CompilationJob::SUCCEEDED,
            OptimizedCompilationJob::PrepareJob(job.op_arrow() as *mut OptimizedCompilationJob, isolate),
        );
        rt::check!(_cmp, V8_Fatal, c"CompilationJob::SUCCEEDED == job->PrepareJob(isolate)");
        if (*this).current_batch_zone_size_ >= kInputZoneBatchSize {
            Self::AwaitAndFinalizeCurrentBatch(this, isolate);
        }
        Self::QueueJob(this, isolate, unique_ptr_TurbofanCompilationJob::new(&raw mut job));
    }

    pub unsafe fn QueueJob(this: *mut Self, isolate: *mut Isolate, mut job: unique_ptr_TurbofanCompilationJob) {
        let _job = rt::guard(&raw mut job);
        let v_1 = Zone::allocation_size(OptimizedCompilationInfo::zone(TurbofanCompilationJob::compilation_info(
            job.op_arrow(),
        )));
        (*this).current_batch_zone_size_ = (*this).current_batch_zone_size_.wrapping_add(v_1);
        if (*v8_flags.p()).concurrent_builtin_generation.to_bool() {
            let dispatcher = Isolate::optimizing_compile_dispatcher(isolate);
            // Spin until we can queue the job.
            while !OptimizingCompileDispatcher::TryQueueForOptimization(dispatcher, &raw mut job) {
                yield_();
            }
        } else {
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                CompilationJob::SUCCEEDED,
                OptimizedCompilationJob::ExecuteJob(
                    job.op_arrow() as *mut OptimizedCompilationJob,
                    Counters::runtime_call_stats(Isolate::counters(isolate)),
                    Isolate::main_thread_local_isolate(isolate),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"CompilationJob::SUCCEEDED == job->ExecuteJob(isolate->counters()->runtime_call_stats(), isolate->main_thread_local_isolate())");
            if !(*v8_flags.p()).turbo_profiling.to_bool() {
                __Cr_deque_04573::<unique_ptr_TurbofanCompilationJob>::__Cr_push_back_T_92217(
                    &raw mut (*this).main_thread_output_queue_,
                    &raw mut job,
                );
            } else {
                // When profiling builtins for PGO, each builtin must be completely
                // generated one at a time (i.e. PrepareJob, ExecuteJob, and FinalizeJob)
                // instead of batched.
                Self::FinalizeJobOnMainThread(this, isolate, job.get());
            }
        }
    }

    pub unsafe fn FinalizeJobOnMainThread(this: *mut Self, isolate: *mut Isolate, job: *mut TurbofanCompilationJob) {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            CompilationJob::SUCCEEDED,
            OptimizedCompilationJob::FinalizeJob(job as *mut OptimizedCompilationJob, isolate),
        );
        rt::check!(_cmp, V8_Fatal, c"CompilationJob::SUCCEEDED == job->FinalizeJob(isolate)");
        (*this).builtins_installed_count_ = (*this).builtins_installed_count_.wrapping_add(1);
    }

    pub unsafe fn AwaitAndFinalizeCurrentBatch(this: *mut Self, isolate: *mut Isolate) {
        if (*v8_flags.p()).concurrent_builtin_generation.to_bool() {
            let dispatcher = Isolate::optimizing_compile_dispatcher(isolate);
            OptimizingCompileDispatcher::WaitUntilCompilationJobsDone(dispatcher);
            (*this).builtins_installed_count_ =
                OptimizingCompileDispatcher::InstallGeneratedBuiltins(dispatcher, (*this).builtins_installed_count_);
        } else {
            while !__Cr_deque_04573::<unique_ptr_TurbofanCompilationJob>::empty(
                &raw const (*this).main_thread_output_queue_,
            ) {
                Self::FinalizeJobOnMainThread(
                    this,
                    isolate,
                    (*__Cr_deque_04573::<unique_ptr_TurbofanCompilationJob>::front::<64>(
                        &raw mut (*this).main_thread_output_queue_,
                    ))
                    .get(),
                );
                __Cr_deque_04573::<unique_ptr_TurbofanCompilationJob>::__Cr_pop_front_15a49(
                    &raw mut (*this).main_thread_output_queue_,
                );
            }
        }
        (*this).current_batch_zone_size_ = 0;
    }
}

impl CodeAssembler {
    pub unsafe fn Is64(this: *const Self) -> bool {
        MachineOperatorBuilder::Is64(RawMachineAssembler::machine(Self::raw_assembler(this)))
    }

    pub unsafe fn Is32(this: *const Self) -> bool {
        MachineOperatorBuilder::Is32(RawMachineAssembler::machine(Self::raw_assembler(this)))
    }

    pub unsafe fn IsFloat64RoundUpSupported(this: *const Self) -> bool {
        MachineOperatorBuilder::Float64RoundUp(RawMachineAssembler::machine(Self::raw_assembler(this))).IsSupported()
    }

    pub unsafe fn IsFloat64RoundDownSupported(this: *const Self) -> bool {
        MachineOperatorBuilder::Float64RoundDown(RawMachineAssembler::machine(Self::raw_assembler(this))).IsSupported()
    }

    pub unsafe fn IsFloat64RoundTiesEvenSupported(this: *const Self) -> bool {
        MachineOperatorBuilder::Float64RoundTiesEven(RawMachineAssembler::machine(Self::raw_assembler(this)))
            .IsSupported()
    }

    pub unsafe fn IsFloat64RoundTruncateSupported(this: *const Self) -> bool {
        MachineOperatorBuilder::Float64RoundTruncate(RawMachineAssembler::machine(Self::raw_assembler(this)))
            .IsSupported()
    }

    pub unsafe fn IsTruncateFloat64ToFloat16RawBitsSupported(this: *const Self) -> bool {
        MachineOperatorBuilder::TruncateFloat64ToFloat16RawBits(RawMachineAssembler::machine(Self::raw_assembler(this)))
            .IsSupported()
    }

    pub unsafe fn IsChangeFloat16RawBitsToFloat64Supported(this: *const Self) -> bool {
        MachineOperatorBuilder::ChangeFloat16RawBitsToFloat64(RawMachineAssembler::machine(Self::raw_assembler(this)))
            .IsSupported()
    }

    pub unsafe fn IsInt32AbsWithOverflowSupported(this: *const Self) -> bool {
        MachineOperatorBuilder::Int32AbsWithOverflow(RawMachineAssembler::machine(Self::raw_assembler(this)))
            .IsSupported()
    }

    pub unsafe fn IsInt64AbsWithOverflowSupported(this: *const Self) -> bool {
        MachineOperatorBuilder::Int64AbsWithOverflow(RawMachineAssembler::machine(Self::raw_assembler(this)))
            .IsSupported()
    }

    pub unsafe fn IsIntPtrAbsWithOverflowSupported(this: *const Self) -> bool {
        if Self::Is64(this) {
            Self::IsInt64AbsWithOverflowSupported(this)
        } else {
            Self::IsInt32AbsWithOverflowSupported(this)
        }
    }

    pub unsafe fn IsWord32PopcntSupported(this: *const Self) -> bool {
        MachineOperatorBuilder::Word32Popcnt(RawMachineAssembler::machine(Self::raw_assembler(this))).IsSupported()
    }

    pub unsafe fn IsWord64PopcntSupported(this: *const Self) -> bool {
        MachineOperatorBuilder::Word64Popcnt(RawMachineAssembler::machine(Self::raw_assembler(this))).IsSupported()
    }

    pub unsafe fn IsWord32CtzSupported(this: *const Self) -> bool {
        MachineOperatorBuilder::Word32Ctz(RawMachineAssembler::machine(Self::raw_assembler(this))).IsSupported()
    }

    pub unsafe fn IsWord64CtzSupported(this: *const Self) -> bool {
        MachineOperatorBuilder::Word64Ctz(RawMachineAssembler::machine(Self::raw_assembler(this))).IsSupported()
    }

    /// Constants.
    pub unsafe fn UniqueInt32Constant(this: *mut Self, value: i32) -> TNode<Int32T> {
        Self::UncheckedCast_Node_ptr::<Int32T>(
            this,
            MachineGraph::UniqueInt32Constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn Int32Constant(this: *mut Self, value: i32) -> TNode<Int32T> {
        Self::UncheckedCast_Node_ptr::<Int32T>(
            this,
            MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn UniqueInt64Constant(this: *mut Self, value: isize) -> TNode<Int64T> {
        Self::UncheckedCast_Node_ptr::<Int64T>(
            this,
            MachineGraph::UniqueInt64Constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn Int64Constant(this: *mut Self, value: isize) -> TNode<Int64T> {
        Self::UncheckedCast_Node_ptr::<Int64T>(
            this,
            MachineGraph::Int64Constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn UniqueIntPtrConstant(this: *mut Self, value: isize) -> TNode<IntPtrT> {
        Self::UncheckedCast_Node_ptr::<IntPtrT>(
            this,
            MachineGraph::UniqueIntPtrConstant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn IntPtrConstant(this: *mut Self, value: isize) -> TNode<IntPtrT> {
        Self::UncheckedCast_Node_ptr::<IntPtrT>(
            this,
            MachineGraph::IntPtrConstant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn TaggedIndexConstant(this: *mut Self, value: isize) -> TNode<TaggedIndex> {
        Self::UncheckedCast_Node_ptr::<TaggedIndex>(
            this,
            MachineGraph::TaggedIndexConstant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn NumberConstant(this: *mut Self, value: f64) -> TNode_Number {
        let mut smi_value: i32 = 0;
        if DoubleToSmiInteger(value, &raw mut smi_value) {
            Self::UncheckedCast::<Smi, internal_Union_e13b5<Smi, HeapNumber>>(this, Self::SmiConstant(this, smi_value))
        } else {
            // We allocate the heap number constant eagerly at this point instead of
            // deferring allocation to code generation
            // (see AllocateAndInstallRequestedHeapNumbers) since that makes it easier
            // to generate constant lookups for embedded builtins.
            Self::UncheckedCast::<HeapNumber, internal_Union_e13b5<Smi, HeapNumber>>(
                this,
                Self::HeapConstantNoHole::<HeapNumber>(
                    this,
                    Factory::NewHeapNumberForCodeAssembler(Isolate::factory(Self::isolate(this)), value),
                ),
            )
        }
    }

    pub unsafe fn SmiConstant_Tagged_Smi(this: *mut Self, value: Tagged_Smi) -> TNode<Smi> {
        Self::UncheckedCast::<Smi, Smi>(
            this,
            Self::BitcastWordToTaggedSigned(
                this,
                TNode::<WordT>::new_T::<IntPtrT>(Self::IntPtrConstant(this, value.base.ptr() as isize)),
            ),
        )
    }

    pub unsafe fn SmiConstant(this: *mut Self, value: i32) -> TNode<Smi> {
        Self::SmiConstant_Tagged_Smi(this, Smi::FromInt(value))
    }

    pub unsafe fn CanonicalizeEmbeddedBuiltinsConstantIfNeeded(this: *mut Self, object: Handle<HeapObject>) {
        // This must be called on the main thread so that the builtins constant
        // indices are reproducible from run to run of mksnapshot.
        let mut dummy_root: RootIndex = 0;
        let mut dummy_builtin: Builtin = 0;
        if Isolate::IsGeneratingEmbeddedBuiltins(Self::isolate(this))
            && !RootsTable::IsRootHandle_HeapObject(
                Isolate::roots_table(Self::isolate(this)),
                object,
                &raw mut dummy_root,
            )
            && !Builtins::IsBuiltinHandle(Isolate::builtins(Self::isolate(this)), object, &raw mut dummy_builtin)
            && !IsInstructionStream(object.internal_op_deref_const_34859())
        {
            BuiltinsConstantsTableBuilder::AddObject(
                Isolate::builtins_constants_table_builder(Self::isolate(this)),
                Handle::<Object>::new_T_172::<HeapObject>(object),
            );
        }
    }

    /// This emits an untyped heap constant that is never a hole.
    pub unsafe fn UntypedHeapConstantNoHole(this: *mut Self, object: Handle<HeapObject>) -> TNode<HeapObject> {
        // jsgraph()->HeapConstantNoHole does a CHECK that it is in fact a hole
        // value.
        Self::CanonicalizeEmbeddedBuiltinsConstantIfNeeded(this, object);
        Self::UncheckedCast_Node_ptr::<HeapObject>(this, JSGraph::HeapConstantNoHole(Self::jsgraph(this), object))
    }

    /// This is used to emit untyped heap constants that can be a hole value.
    /// Only use this if you really need to and cannot use *NoHole or *Hole.
    pub unsafe fn UntypedHeapConstantMaybeHole(this: *mut Self, object: Handle<HeapObject>) -> TNode<HeapObject> {
        Self::CanonicalizeEmbeddedBuiltinsConstantIfNeeded(this, object);
        Self::UncheckedCast_Node_ptr::<HeapObject>(this, JSGraph::HeapConstantMaybeHole(Self::jsgraph(this), object))
    }

    /// This is used to emit an untyped heap constant that can only be Hole values.
    pub unsafe fn UntypedHeapConstantHole(this: *mut Self, object: Handle<HeapObject>) -> TNode<HeapObject> {
        Self::CanonicalizeEmbeddedBuiltinsConstantIfNeeded(this, object);
        Self::UncheckedCast_Node_ptr::<HeapObject>(this, JSGraph::HeapConstantHole(Self::jsgraph(this), object))
    }

    pub unsafe fn StringConstant(this: *mut Self, str_: *const i8) -> TNode<String_> {
        let internalized_string = Handle::<String_>::new_T_172::<InternalizedString>(
            FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                Self::factory(this) as *mut FactoryBase<Factory>,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(str_),
            ),
        );
        Self::CanonicalizeEmbeddedBuiltinsConstantIfNeeded(
            this,
            Handle::<HeapObject>::new_T_172::<String_>(internalized_string),
        );
        Self::UncheckedCast::<String_, String_>(this, Self::HeapConstantNoHole::<String_>(this, internalized_string))
    }

    pub unsafe fn BooleanConstant(this: *mut Self, value: bool) -> TNode<Boolean> {
        let object = FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            value,
        );
        Self::UncheckedCast_Node_ptr::<Boolean>(
            this,
            JSGraph::HeapConstantNoHole(
                Self::jsgraph(this),
                internal_Cast_T_SourceLocation_520_d4b93::<Boolean, HeapObject>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        )
    }

    pub unsafe fn ExternalConstant(this: *mut Self, address: ExternalReference) -> TNode<ExternalReference> {
        Self::UncheckedCast_Node_ptr::<ExternalReference>(
            this,
            RawMachineAssembler::ExternalConstant(Self::raw_assembler(this), address),
        )
    }

    pub unsafe fn IsolateField(this: *mut Self, id: IsolateFieldId) -> TNode<ExternalReference> {
        Self::ExternalConstant(this, ExternalReference::Create_IsolateFieldId(id))
    }

    pub unsafe fn Float32Constant(this: *mut Self, value: f64) -> TNode<Float32T> {
        Self::UncheckedCast_Node_ptr::<Float32T>(
            this,
            MachineGraph::Float32Constant(Self::jsgraph(this) as *mut MachineGraph, value as f32),
        )
    }

    pub unsafe fn Float64Constant(this: *mut Self, value: f64) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn Float64Constant_Float64(this: *mut Self, value: Float64) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            MachineGraph::Float64Constant_Float64(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn IsMapOffsetConstant(this: *mut Self, node: *mut Node) -> bool {
        RawMachineAssembler::IsMapOffsetConstant(Self::raw_assembler(this), node)
    }

    pub unsafe fn TryToInt32Constant(this: *mut Self, node: TNode<IntegralT>, out_value: *mut i32) -> bool {
        let m = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1(node.to_Node_ptr());
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(&raw const m.base)
            && IntMatcher::<isize, 28>::IsInRange_isize_ref(&raw const m, &(i32::MIN as isize), &(i32::MAX as isize))
        {
            *out_value = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(&raw const m.base) as i32;
            return true;
        }
        let m = IntMatcher::<i32, 27>::compiler_new_Node_ptr_ebc54(node.to_Node_ptr());
        if m.base.compiler_HasResolvedValue_const_a8ed3() {
            *out_value = *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(&raw const m.base);
            return true;
        }
        false
    }

    pub unsafe fn TryToInt64Constant(this: *mut Self, node: TNode<IntegralT>, out_value: *mut isize) -> bool {
        let m = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1(node.to_Node_ptr());
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            *out_value = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(&raw const m.base);
        }
        ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(&raw const m.base)
    }

    pub unsafe fn TryToSmiConstant(this: *mut Self, tnode: TNode<Smi>, out_value: *mut Tagged_Smi) -> bool {
        let mut node = tnode.to_Node_ptr();
        if Node::opcode(node) == IrOpcode::kBitcastWordToTaggedSigned {
            node = Node::InputAt(node, 0);
        }
        Self::TryToSmiConstant_TNode_IntegralT(
            this,
            TNode::<IntegralT>::new_T::<IntPtrT>(Self::ReinterpretCast::<IntPtrT>(this, tnode.to_Node_ptr())),
            out_value,
        )
    }

    pub unsafe fn TryToSmiConstant_TNode_IntegralT(
        this: *mut Self,
        node: TNode<IntegralT>,
        out_value: *mut Tagged_Smi,
    ) -> bool {
        let m = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1(node.to_Node_ptr());
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            let value = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(&raw const m.base);
            // Make sure that the value is actually a smi
            let _cmp = CmpEQImpl_i32_isize(0, value & ((1 << kSmiShiftSize) - 1));
            rt::check!(_cmp, V8_Fatal, c"0 == value & ((static_cast<intptr_t>(1) << kSmiShiftSize) - 1)");
            *out_value = Tagged_Smi::new_usize(value as usize);
            return true;
        }
        false
    }

    pub unsafe fn TryToIntPtrConstant(this: *mut Self, tnode: TNode<Smi>, out_value: *mut isize) -> bool {
        let mut node = tnode.to_Node_ptr();
        if Node::opcode(node) == IrOpcode::kBitcastWordToTaggedSigned
            || Node::opcode(node) == IrOpcode::kBitcastWordToTagged
        {
            node = Node::InputAt(node, 0);
        }
        Self::TryToIntPtrConstant_TNode_IntegralT(
            this,
            TNode::<IntegralT>::new_T::<IntPtrT>(Self::ReinterpretCast::<IntPtrT>(this, tnode.to_Node_ptr())),
            out_value,
        )
    }

    pub unsafe fn TryToIntPtrConstant_TNode_IntegralT(
        this: *mut Self,
        node: TNode<IntegralT>,
        out_value: *mut isize,
    ) -> bool {
        let m = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1(node.to_Node_ptr());
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            *out_value = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(&raw const m.base);
        }
        ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(&raw const m.base)
    }

    pub unsafe fn IsUndefinedConstant(this: *mut Self, node: TNode<Object>) -> bool {
        let m = HeapObjectMatcher::new(node.to_Node_ptr());
        HeapObjectMatcher::Is(
            &raw const m,
            &Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            )),
        )
    }

    pub unsafe fn IsNullConstant(this: *mut Self, node: TNode<Object>) -> bool {
        let m = HeapObjectMatcher::new(node.to_Node_ptr());
        HeapObjectMatcher::Is(
            &raw const m,
            &Handle::<HeapObject>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            )),
        )
    }

    pub unsafe fn UntypedParameter(this: *mut Self, index: i32) -> *mut Node {
        if index == Self::kTargetParameterIndex {
            return RawMachineAssembler::TargetParameter(Self::raw_assembler(this));
        }
        RawMachineAssembler::Parameter(Self::raw_assembler(this), index as usize)
    }

    pub unsafe fn IsJSFunctionCall(this: *const Self) -> bool {
        let call_descriptor = RawMachineAssembler::call_descriptor(Self::raw_assembler(this));
        CallDescriptor::IsJSFunctionCall(call_descriptor)
    }

    pub unsafe fn GetJSContextParameter(this: *mut Self) -> TNode<Context> {
        let call_descriptor = RawMachineAssembler::call_descriptor(Self::raw_assembler(this));
        Self::Parameter_Context(
            this,
            Linkage::GetJSCallContextParamIndex(CallDescriptor::JSParameterCount(call_descriptor) as i32),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_00299.p() }),
        )
    }

    pub unsafe fn GetJSDispatchHandleParameter(this: *mut Self) -> TNode<JSDispatchHandleT> {
        let call_descriptor = RawMachineAssembler::call_descriptor(Self::raw_assembler(this));
        // In JS call descriptors, implicit register parameters (new.target, argc,
        // dispatch_handle, context) are indexed immediately after the formal JS stack
        // parameters (0 .. JSParameterCount() - 1).
        Self::UncheckedParameter::<JSDispatchHandleT>(
            this,
            Linkage::GetJSCallDispatchHandleParamIndex(CallDescriptor::JSParameterCount(call_descriptor) as i32),
        )
    }

    pub unsafe fn IsAtStart(this: *const Self) -> bool { RawMachineAssembler::IsAtStart(Self::raw_assembler(this)) }

    /// Support for code with a "dynamic" parameter count.
    ///
    /// Code assembled by our code assembler always has a "static" parameter count
    /// as defined by the call descriptor for the code. This parameter count is
    /// known at compile time. However, some builtins also have a "dynamic"
    /// parameter count because they can be installed on different function
    /// objects with different parameter counts. In that case, the actual
    /// parameter count is only known at runtime. Examples of such builtins
    /// include the CompileLazy builtin and the InterpreterEntryTrampoline, or the
    /// generic JSToWasm wrappers. These builtins then may have to obtain the
    /// "dynamic" parameter count, for example to correctly remove all function
    /// arguments (including padding arguments) from the stack.
    pub unsafe fn HasDynamicJSParameterCount(this: *mut Self) -> bool {
        !RawMachineAssembler::dynamic_js_parameter_count(Self::raw_assembler(this)).is_null()
    }

    pub unsafe fn DynamicJSParameterCount(this: *mut Self) -> TNode<Uint16T> {
        Self::UncheckedCast_Node_ptr::<Uint16T>(
            this,
            RawMachineAssembler::dynamic_js_parameter_count(Self::raw_assembler(this)),
        )
    }

    pub unsafe fn SetDynamicJSParameterCount(this: *mut Self, parameter_count: TNode<Uint16T>) {
        // For code to support a dynamic parameter count, its static parameter count
        // must currently be zero (kDontAdaptArgumentsSentinel), i.e. varargs.
        // Otherwise we'd also need to ensure that the dynamic parameter count is not
        // smaller than the static one.
        RawMachineAssembler::set_dynamic_js_parameter_count(Self::raw_assembler(this), parameter_count.to_Node_ptr());
    }

    pub unsafe fn Return_TNode_Object(this: *mut Self, value: TNode<Object>) {
        RawMachineAssembler::Return(Self::raw_assembler(this), value.to_Node_ptr());
    }

    pub unsafe fn Return_TNode_Object_TNode_Object(this: *mut Self, value1: TNode<Object>, value2: TNode<Object>) {
        RawMachineAssembler::Return_Node_ptr_Node_ptr(
            Self::raw_assembler(this),
            value1.to_Node_ptr(),
            value2.to_Node_ptr(),
        );
    }

    pub unsafe fn Return_TNode_Object_TNode_Object_TNode_Object(
        this: *mut Self,
        value1: TNode<Object>,
        value2: TNode<Object>,
        value3: TNode<Object>,
    ) {
        RawMachineAssembler::Return_Node_ptr_Node_ptr_Node_ptr(
            Self::raw_assembler(this),
            value1.to_Node_ptr(),
            value2.to_Node_ptr(),
            value3.to_Node_ptr(),
        );
    }

    pub unsafe fn Return_TNode_Int32T(this: *mut Self, value: TNode<Int32T>) {
        RawMachineAssembler::Return(Self::raw_assembler(this), value.to_Node_ptr());
    }

    pub unsafe fn Return_TNode_Uint32T(this: *mut Self, value: TNode<Uint32T>) {
        RawMachineAssembler::Return(Self::raw_assembler(this), value.to_Node_ptr());
    }

    pub unsafe fn Return(this: *mut Self, value: TNode<WordT>) {
        RawMachineAssembler::Return(Self::raw_assembler(this), value.to_Node_ptr());
    }

    pub unsafe fn Return_TNode_Float32T(this: *mut Self, value: TNode<Float32T>) {
        RawMachineAssembler::Return(Self::raw_assembler(this), value.to_Node_ptr());
    }

    pub unsafe fn Return_TNode_Float64T(this: *mut Self, value: TNode<Float64T>) {
        RawMachineAssembler::Return(Self::raw_assembler(this), value.to_Node_ptr());
    }

    pub unsafe fn Return_TNode_WordT(this: *mut Self, value1: TNode<WordT>, value2: TNode<WordT>) {
        RawMachineAssembler::Return_Node_ptr_Node_ptr(
            Self::raw_assembler(this),
            value1.to_Node_ptr(),
            value2.to_Node_ptr(),
        );
    }

    pub unsafe fn Return_TNode_Word32T_TNode_Word32T(this: *mut Self, value1: TNode<Word32T>, value2: TNode<Word32T>) {
        RawMachineAssembler::Return_Node_ptr_Node_ptr(
            Self::raw_assembler(this),
            value1.to_Node_ptr(),
            value2.to_Node_ptr(),
        );
    }

    pub unsafe fn Return_TNode_WordT_TNode_Object(this: *mut Self, value1: TNode<WordT>, value2: TNode<Object>) {
        RawMachineAssembler::Return_Node_ptr_Node_ptr(
            Self::raw_assembler(this),
            value1.to_Node_ptr(),
            value2.to_Node_ptr(),
        );
    }

    pub unsafe fn Return_TNode_Word32T_TNode_Object(this: *mut Self, value1: TNode<Word32T>, value2: TNode<Object>) {
        RawMachineAssembler::Return_Node_ptr_Node_ptr(
            Self::raw_assembler(this),
            value1.to_Node_ptr(),
            value2.to_Node_ptr(),
        );
    }

    pub unsafe fn PopAndReturn(this: *mut Self, pop: *mut Node, value: *mut Node) {
        RawMachineAssembler::PopAndReturn(Self::raw_assembler(this), pop, value);
    }

    pub unsafe fn PopAndReturn_Node_ptr(
        this: *mut Self,
        pop: *mut Node,
        value1: *mut Node,
        value2: *mut Node,
        value3: *mut Node,
        value4: *mut Node,
    ) {
        RawMachineAssembler::PopAndReturn_Node_ptr_Node_ptr_Node_ptr_Node_ptr_Node_ptr(
            Self::raw_assembler(this),
            pop,
            value1,
            value2,
            value3,
            value4,
        );
    }

    pub unsafe fn ReturnIf(this: *mut Self, condition: TNode<BoolT>, value: TNode<Object>) {
        rt::local!(if_return, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_return, this, CodeAssemblerLabel::kNonDeferred);
        let _if_return = rt::guard(if_return);
        rt::local!(if_continue, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_continue, this, CodeAssemblerLabel::kNonDeferred);
        let _if_continue = rt::guard(if_continue);
        Self::Branch_TNode_IntegralT(
            this,
            TNode::<IntegralT>::new_T::<BoolT>(condition),
            if_return,
            if_continue,
            branch_hint::kNone,
        );
        Self::Bind(this, if_return);
        Self::Return_TNode_Object(this, value);
        Self::Bind(this, if_continue);
    }

    pub unsafe fn AbortCSADcheck(this: *mut Self, message: *mut Node) {
        if BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) {
            // We switch to the central stack for AbortCSADcheck because it requires a
            // large amount of stack space to push the stack trace.
            Self::SwitchToTheCentralStackIfNeeded(this);
        }
        RawMachineAssembler::AbortCSADcheck(Self::raw_assembler(this), message);
    }

    pub unsafe fn DebugBreak(this: *mut Self) { RawMachineAssembler::DebugBreak(Self::raw_assembler(this)); }

    pub unsafe fn Unreachable(this: *mut Self) { RawMachineAssembler::Unreachable(Self::raw_assembler(this)); }

    pub unsafe fn EmitComment(this: *mut Self, str_: *mut string) {
        if !FlagValues::code_comments.to_bool() {
            return;
        }
        RawMachineAssembler::Comment(Self::raw_assembler(this), str_);
    }

    pub unsafe fn StaticAssert(this: *mut Self, value: TNode<BoolT>, source: *const i8) {
        RawMachineAssembler::StaticAssert(Self::raw_assembler(this), value.to_Node_ptr(), source);
    }

    /// The following methods refer to source positions in CSA or Torque code
    /// compiled during mksnapshot, not JS compiled at runtime.
    pub unsafe fn SetSourcePosition(this: *mut Self, file: *const i8, line: i32) {
        RawMachineAssembler::SetCurrentExternalSourcePosition(
            Self::raw_assembler(this),
            pair::<*const i8, i32>::__Cr_new_T_T_155_a811d(file, line),
        );
    }

    pub unsafe fn PushSourcePosition(this: *mut Self) {
        let position = RawMachineAssembler::GetCurrentExternalSourcePosition(Self::raw_assembler(this));
        vector_pair_const_i8_ptr_i32::__Cr_push_back_T_7444b(&raw mut (*(*this).state_).macro_call_stack_, position);
    }

    pub unsafe fn PopSourcePosition(this: *mut Self) {
        vector_pair_const_i8_ptr_i32::__Cr_pop_back_a6347(&raw mut (*(*this).state_).macro_call_stack_);
    }

    pub unsafe fn GetMacroSourcePositionStack(this: *const Self) -> *const vector_pair_const_i8_ptr_i32 {
        &raw const (*(*this).state_).macro_call_stack_
    }

    pub unsafe fn Bind(this: *mut Self, label: *mut CodeAssemblerLabel) { CodeAssemblerLabel::Bind(label); }

    /// Access to the frame pointer.
    pub unsafe fn LoadFramePointer(this: *mut Self) -> TNode<RawPtrT> {
        Self::UncheckedCast_Node_ptr::<RawPtrT>(this, RawMachineAssembler::LoadFramePointer(Self::raw_assembler(this)))
    }

    pub unsafe fn LoadParentFramePointer(this: *mut Self) -> TNode<RawPtrT> {
        Self::UncheckedCast_Node_ptr::<RawPtrT>(
            this,
            RawMachineAssembler::LoadParentFramePointer(Self::raw_assembler(this)),
        )
    }

    /// Access to the stack pointer.
    pub unsafe fn LoadStackPointer(this: *mut Self) -> TNode<RawPtrT> {
        Self::UncheckedCast_Node_ptr::<RawPtrT>(this, RawMachineAssembler::LoadStackPointer(Self::raw_assembler(this)))
    }

    pub unsafe fn SetStackPointer(this: *mut Self, ptr: TNode<RawPtrT>) {
        RawMachineAssembler::SetStackPointer(Self::raw_assembler(this), ptr.to_Node_ptr());
    }

    pub unsafe fn LoadTaggedFromRootRegister(this: *mut Self, offset: TNode<IntPtrT>) -> TNode<Object> {
        Self::BitcastWordToTagged(
            this,
            TNode::<WordT>::new_T::<RawPtrT>(Self::LoadPointerFromRootRegister(this, offset)),
        )
    }

    pub unsafe fn LoadPointerFromRootRegister(this: *mut Self, offset: TNode<IntPtrT>) -> TNode<RawPtrT> {
        Self::UncheckedCast_Node_ptr::<RawPtrT>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(
                this,
                MachineType::IntPtr(),
                RawMachineAssembler::LoadRootRegister(Self::raw_assembler(this)),
                offset.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn LoadUint8FromRootRegister(this: *mut Self, offset: TNode<IntPtrT>) -> TNode<Uint8T> {
        Self::UncheckedCast_Node_ptr::<Uint8T>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(
                this,
                MachineType::Uint8(),
                RawMachineAssembler::LoadRootRegister(Self::raw_assembler(this)),
                offset.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn StackSlotPtr(this: *mut Self, size: i32, alignment: i32) -> TNode<RawPtrT> {
        Self::UncheckedCast_Node_ptr::<RawPtrT>(
            this,
            RawMachineAssembler::StackSlot(Self::raw_assembler(this), size, alignment),
        )
    }

    pub unsafe fn Float32Add(this: *mut Self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<Float32T> {
        Self::UncheckedCast_Node_ptr::<Float32T>(
            this,
            RawMachineAssembler::Float32Add(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32Equal(this: *mut Self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Float32Equal(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32GreaterThan(this: *mut Self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Float32GreaterThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32GreaterThanOrEqual(this: *mut Self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Float32GreaterThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32LessThan(this: *mut Self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Float32LessThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32LessThanOrEqual(this: *mut Self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Float32LessThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32Mul(this: *mut Self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<Float32T> {
        Self::UncheckedCast_Node_ptr::<Float32T>(
            this,
            RawMachineAssembler::Float32Mul(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32Sub(this: *mut Self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<Float32T> {
        Self::UncheckedCast_Node_ptr::<Float32T>(
            this,
            RawMachineAssembler::Float32Sub(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Add(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Add(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Atan2(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Atan2(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Div(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Div(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Equal(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Float64Equal(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64GreaterThan(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Float64GreaterThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64GreaterThanOrEqual(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Float64GreaterThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64InsertHighWord32(this: *mut Self, a: TNode<Float64T>, b: TNode<Word32T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64InsertHighWord32(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64InsertLowWord32(this: *mut Self, a: TNode<Float64T>, b: TNode<Word32T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64InsertLowWord32(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64LessThan(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Float64LessThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64LessThanOrEqual(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Float64LessThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Max(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Max(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Min(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Min(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Mod(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Mod(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Mul(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Mul(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64NotEqual(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Float64NotEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Pow(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Pow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Sub(this: *mut Self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Sub(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn I8x16Eq(this: *mut Self, a: TNode<I8x16T>, b: TNode<I8x16T>) -> TNode<I8x16T> {
        Self::UncheckedCast_Node_ptr::<I8x16T>(
            this,
            RawMachineAssembler::I8x16Eq(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32Add_TNode_Word32T(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::Int32Add(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32AddWithOverflow(
        this: *mut Self,
        a: TNode<Int32T>,
        b: TNode<Int32T>,
    ) -> TNode_PairT_Int32T_BoolT {
        Self::UncheckedCast_Node_ptr::<PairT<Int32T, BoolT>>(
            this,
            RawMachineAssembler::Int32AddWithOverflow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32Div(this: *mut Self, a: TNode<Int32T>, b: TNode<Int32T>) -> TNode<Int32T> {
        Self::UncheckedCast_Node_ptr::<Int32T>(
            this,
            RawMachineAssembler::Int32Div(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32GreaterThan(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Int32GreaterThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32GreaterThanOrEqual(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Int32GreaterThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32LessThan(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Int32LessThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32LessThanOrEqual(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Int32LessThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32Mod(this: *mut Self, a: TNode<Int32T>, b: TNode<Int32T>) -> TNode<Int32T> {
        Self::UncheckedCast_Node_ptr::<Int32T>(
            this,
            RawMachineAssembler::Int32Mod(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32Mul_TNode_Word32T(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::Int32Mul(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32MulWithOverflow(
        this: *mut Self,
        a: TNode<Int32T>,
        b: TNode<Int32T>,
    ) -> TNode_PairT_Int32T_BoolT {
        Self::UncheckedCast_Node_ptr::<PairT<Int32T, BoolT>>(
            this,
            RawMachineAssembler::Int32MulWithOverflow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32Sub_TNode_Word32T(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::Int32Sub(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32SubWithOverflow(
        this: *mut Self,
        a: TNode<Int32T>,
        b: TNode<Int32T>,
    ) -> TNode_PairT_Int32T_BoolT {
        Self::UncheckedCast_Node_ptr::<PairT<Int32T, BoolT>>(
            this,
            RawMachineAssembler::Int32SubWithOverflow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64Add(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::UncheckedCast_Node_ptr::<Word64T>(
            this,
            RawMachineAssembler::Int64Add(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64Div(this: *mut Self, a: TNode<Int64T>, b: TNode<Int64T>) -> TNode<Int64T> {
        Self::UncheckedCast_Node_ptr::<Int64T>(
            this,
            RawMachineAssembler::Int64Div(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64Mod(this: *mut Self, a: TNode<Int64T>, b: TNode<Int64T>) -> TNode<Int64T> {
        Self::UncheckedCast_Node_ptr::<Int64T>(
            this,
            RawMachineAssembler::Int64Mod(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64Mul(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::UncheckedCast_Node_ptr::<Word64T>(
            this,
            RawMachineAssembler::Int64Mul(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64MulHigh(this: *mut Self, a: TNode<Int64T>, b: TNode<Int64T>) -> TNode<Int64T> {
        Self::UncheckedCast_Node_ptr::<Int64T>(
            this,
            RawMachineAssembler::Int64MulHigh(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64Sub_TNode_Word64T(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::UncheckedCast_Node_ptr::<Word64T>(
            this,
            RawMachineAssembler::Int64Sub(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64SubWithOverflow(
        this: *mut Self,
        a: TNode<Int64T>,
        b: TNode<Int64T>,
    ) -> TNode_PairT_Int64T_BoolT {
        Self::UncheckedCast_Node_ptr::<PairT<Int64T, BoolT>>(
            this,
            RawMachineAssembler::Int64SubWithOverflow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrAdd(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        Self::UncheckedCast_Node_ptr::<WordT>(
            this,
            RawMachineAssembler::IntPtrAdd(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrAddWithOverflow(
        this: *mut Self,
        a: TNode<IntPtrT>,
        b: TNode<IntPtrT>,
    ) -> TNode_PairT_IntPtrT_BoolT {
        Self::UncheckedCast_Node_ptr::<PairT<IntPtrT, BoolT>>(
            this,
            RawMachineAssembler::IntPtrAddWithOverflow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrDiv(this: *mut Self, a: TNode<IntPtrT>, b: TNode<IntPtrT>) -> TNode<IntPtrT> {
        Self::UncheckedCast_Node_ptr::<IntPtrT>(
            this,
            RawMachineAssembler::IntPtrDiv(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrGreaterThan(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::IntPtrGreaterThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrGreaterThanOrEqual(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::IntPtrGreaterThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrLessThan(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::IntPtrLessThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrLessThanOrEqual(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::IntPtrLessThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrMod(this: *mut Self, a: TNode<IntPtrT>, b: TNode<IntPtrT>) -> TNode<IntPtrT> {
        Self::UncheckedCast_Node_ptr::<IntPtrT>(
            this,
            RawMachineAssembler::IntPtrMod(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrMul(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        Self::UncheckedCast_Node_ptr::<WordT>(
            this,
            RawMachineAssembler::IntPtrMul(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrMulHigh(this: *mut Self, a: TNode<IntPtrT>, b: TNode<IntPtrT>) -> TNode<IntPtrT> {
        Self::UncheckedCast_Node_ptr::<IntPtrT>(
            this,
            RawMachineAssembler::IntPtrMulHigh(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrMulWithOverflow(
        this: *mut Self,
        a: TNode<IntPtrT>,
        b: TNode<IntPtrT>,
    ) -> TNode_PairT_IntPtrT_BoolT {
        Self::UncheckedCast_Node_ptr::<PairT<IntPtrT, BoolT>>(
            this,
            RawMachineAssembler::IntPtrMulWithOverflow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrSub(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        Self::UncheckedCast_Node_ptr::<WordT>(
            this,
            RawMachineAssembler::IntPtrSub(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrSubWithOverflow(
        this: *mut Self,
        a: TNode<IntPtrT>,
        b: TNode<IntPtrT>,
    ) -> TNode_PairT_IntPtrT_BoolT {
        Self::UncheckedCast_Node_ptr::<PairT<IntPtrT, BoolT>>(
            this,
            RawMachineAssembler::IntPtrSubWithOverflow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint32Div(this: *mut Self, a: TNode<Uint32T>, b: TNode<Uint32T>) -> TNode<Uint32T> {
        Self::UncheckedCast_Node_ptr::<Uint32T>(
            this,
            RawMachineAssembler::Uint32Div(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint32GreaterThan(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Uint32GreaterThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint32GreaterThanOrEqual(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Uint32GreaterThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint32LessThan(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Uint32LessThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint32LessThanOrEqual(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Uint32LessThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint32Mod(this: *mut Self, a: TNode<Uint32T>, b: TNode<Uint32T>) -> TNode<Uint32T> {
        Self::UncheckedCast_Node_ptr::<Uint32T>(
            this,
            RawMachineAssembler::Uint32Mod(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint64GreaterThan(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Uint64GreaterThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint64GreaterThanOrEqual(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Uint64GreaterThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint64LessThan(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Uint64LessThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint64LessThanOrEqual(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Uint64LessThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint64MulHigh(this: *mut Self, a: TNode<Uint64T>, b: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::UncheckedCast_Node_ptr::<Uint64T>(
            this,
            RawMachineAssembler::Uint64MulHigh(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn UintPtrGreaterThan(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::UintPtrGreaterThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn UintPtrGreaterThanOrEqual(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::UintPtrGreaterThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn UintPtrLessThan(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::UintPtrLessThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn UintPtrLessThanOrEqual(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::UintPtrLessThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn UintPtrMulHigh(this: *mut Self, a: TNode<UintPtrT>, b: TNode<UintPtrT>) -> TNode<UintPtrT> {
        Self::UncheckedCast_Node_ptr::<UintPtrT>(
            this,
            RawMachineAssembler::UintPtrMulHigh(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32And_TNode_Word32T(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::Word32And(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Or_TNode_Word32T(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::Word32Or(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Ror(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::Word32Ror(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Sar_TNode_Word32T(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::Word32Sar(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32SarShiftOutZeros(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::Word32SarShiftOutZeros(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Shl_TNode_Word32T(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::Word32Shl(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Shr_TNode_Word32T(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::Word32Shr(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Xor(this: *mut Self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::Word32Xor(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64And_TNode_Word64T(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::UncheckedCast_Node_ptr::<Word64T>(
            this,
            RawMachineAssembler::Word64And(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Or(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::UncheckedCast_Node_ptr::<Word64T>(
            this,
            RawMachineAssembler::Word64Or(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Sar_TNode_Word64T(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::UncheckedCast_Node_ptr::<Word64T>(
            this,
            RawMachineAssembler::Word64Sar(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Shl_TNode_Word64T(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::UncheckedCast_Node_ptr::<Word64T>(
            this,
            RawMachineAssembler::Word64Shl(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Shr_TNode_Word64T(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::UncheckedCast_Node_ptr::<Word64T>(
            this,
            RawMachineAssembler::Word64Shr(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Xor_TNode_Word64T(this: *mut Self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        Self::UncheckedCast_Node_ptr::<Word64T>(
            this,
            RawMachineAssembler::Word64Xor(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordAnd(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        Self::UncheckedCast_Node_ptr::<WordT>(
            this,
            RawMachineAssembler::WordAnd(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordOr(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        Self::UncheckedCast_Node_ptr::<WordT>(
            this,
            RawMachineAssembler::WordOr(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordRor(this: *mut Self, a: TNode<WordT>, b: TNode<IntegralT>) -> TNode<WordT> {
        Self::UncheckedCast_Node_ptr::<WordT>(
            this,
            RawMachineAssembler::WordRor(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordSar_TNode_IntegralT(this: *mut Self, a: TNode<WordT>, b: TNode<IntegralT>) -> TNode<WordT> {
        Self::UncheckedCast_Node_ptr::<WordT>(
            this,
            RawMachineAssembler::WordSar(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordSarShiftOutZeros(this: *mut Self, a: TNode<WordT>, b: TNode<IntegralT>) -> TNode<WordT> {
        Self::UncheckedCast_Node_ptr::<WordT>(
            this,
            RawMachineAssembler::WordSarShiftOutZeros(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordShl_TNode_IntegralT(this: *mut Self, a: TNode<WordT>, b: TNode<IntegralT>) -> TNode<WordT> {
        Self::UncheckedCast_Node_ptr::<WordT>(
            this,
            RawMachineAssembler::WordShl(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordShr_TNode_IntegralT(this: *mut Self, a: TNode<WordT>, b: TNode<IntegralT>) -> TNode<WordT> {
        Self::UncheckedCast_Node_ptr::<WordT>(
            this,
            RawMachineAssembler::WordShr(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordXor(this: *mut Self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        Self::UncheckedCast_Node_ptr::<WordT>(
            this,
            RawMachineAssembler::WordXor(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    /// Pairwise operations for 32bit.
    pub unsafe fn Int32PairAdd(
        this: *mut Self,
        lhs_lo_word: TNode<Word32T>,
        lhs_hi_word: TNode<Word32T>,
        rhs_lo_word: TNode<Word32T>,
        rhs_hi_word: TNode<Word32T>,
    ) -> TNode_PairT_Word32T_Word32T {
        Self::UncheckedCast_Node_ptr::<PairT<Word32T, Word32T>>(
            this,
            RawMachineAssembler::Int32PairAdd(
                Self::raw_assembler(this),
                lhs_lo_word.to_Node_ptr(),
                lhs_hi_word.to_Node_ptr(),
                rhs_lo_word.to_Node_ptr(),
                rhs_hi_word.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn Int32PairSub(
        this: *mut Self,
        lhs_lo_word: TNode<Word32T>,
        lhs_hi_word: TNode<Word32T>,
        rhs_lo_word: TNode<Word32T>,
        rhs_hi_word: TNode<Word32T>,
    ) -> TNode_PairT_Word32T_Word32T {
        Self::UncheckedCast_Node_ptr::<PairT<Word32T, Word32T>>(
            this,
            RawMachineAssembler::Int32PairSub(
                Self::raw_assembler(this),
                lhs_lo_word.to_Node_ptr(),
                lhs_hi_word.to_Node_ptr(),
                rhs_lo_word.to_Node_ptr(),
                rhs_hi_word.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn WordShl(this: *mut Self, value: TNode<WordT>, shift: i32) -> TNode<WordT> {
        if shift != 0 {
            Self::WordShl_TNode_IntegralT(
                this,
                value,
                TNode::<IntegralT>::new_T::<IntPtrT>(Self::IntPtrConstant(this, shift as isize)),
            )
        } else {
            value
        }
    }

    pub unsafe fn WordShr(this: *mut Self, value: TNode<WordT>, shift: i32) -> TNode<WordT> {
        if shift != 0 {
            Self::WordShr_TNode_IntegralT(
                this,
                value,
                TNode::<IntegralT>::new_T::<IntPtrT>(Self::IntPtrConstant(this, shift as isize)),
            )
        } else {
            value
        }
    }

    pub unsafe fn WordSar(this: *mut Self, value: TNode<WordT>, shift: i32) -> TNode<WordT> {
        if shift != 0 {
            Self::WordSar_TNode_IntegralT(
                this,
                value,
                TNode::<IntegralT>::new_T::<IntPtrT>(Self::IntPtrConstant(this, shift as isize)),
            )
        } else {
            value
        }
    }

    pub unsafe fn Word32Shr(this: *mut Self, value: TNode<Word32T>, shift: i32) -> TNode<Word32T> {
        if shift != 0 {
            Self::Word32Shr_TNode_Word32T(
                this,
                value,
                TNode::<Word32T>::new_T::<Int32T>(Self::Int32Constant(this, shift)),
            )
        } else {
            value
        }
    }

    pub unsafe fn Word32Sar(this: *mut Self, value: TNode<Word32T>, shift: i32) -> TNode<Word32T> {
        if shift != 0 {
            Self::Word32Sar_TNode_Word32T(
                this,
                value,
                TNode::<Word32T>::new_T::<Int32T>(Self::Int32Constant(this, shift)),
            )
        } else {
            value
        }
    }

    pub unsafe fn IntPtrEqual(this: *mut Self, left: TNode<WordT>, right: TNode<WordT>) -> TNode<BoolT> {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if Self::TryToIntPtrConstant_TNode_IntegralT(this, TNode::<IntegralT>::new_T::<WordT>(left), &raw mut lhs)
            && Self::TryToIntPtrConstant_TNode_IntegralT(this, TNode::<IntegralT>::new_T::<WordT>(right), &raw mut rhs)
        {
            return Self::BoolConstant(this, lhs == rhs);
        }
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::IntPtrEqual(Self::raw_assembler(this), left.to_Node_ptr(), right.to_Node_ptr()),
        )
    }

    pub unsafe fn WordEqual(this: *mut Self, left: TNode<WordT>, right: TNode<WordT>) -> TNode<BoolT> {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if Self::TryToIntPtrConstant_TNode_IntegralT(this, TNode::<IntegralT>::new_T::<WordT>(left), &raw mut lhs)
            && Self::TryToIntPtrConstant_TNode_IntegralT(this, TNode::<IntegralT>::new_T::<WordT>(right), &raw mut rhs)
        {
            return Self::BoolConstant(this, lhs == rhs);
        }
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::WordEqual(Self::raw_assembler(this), left.to_Node_ptr(), right.to_Node_ptr()),
        )
    }

    pub unsafe fn WordNotEqual(this: *mut Self, left: TNode<WordT>, right: TNode<WordT>) -> TNode<BoolT> {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if Self::TryToIntPtrConstant_TNode_IntegralT(this, TNode::<IntegralT>::new_T::<WordT>(left), &raw mut lhs)
            && Self::TryToIntPtrConstant_TNode_IntegralT(this, TNode::<IntegralT>::new_T::<WordT>(right), &raw mut rhs)
        {
            return Self::BoolConstant(this, lhs != rhs);
        }
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::WordNotEqual(Self::raw_assembler(this), left.to_Node_ptr(), right.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Equal_TNode_Word32T(
        this: *mut Self,
        left: TNode<Word32T>,
        right: TNode<Word32T>,
    ) -> TNode<BoolT> {
        let mut lhs: i32 = 0;
        let mut rhs: i32 = 0;
        if Self::TryToInt32Constant(this, TNode::<IntegralT>::new_T::<Word32T>(left), &raw mut lhs)
            && Self::TryToInt32Constant(this, TNode::<IntegralT>::new_T::<Word32T>(right), &raw mut rhs)
        {
            return Self::BoolConstant(this, lhs == rhs);
        }
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Word32Equal(Self::raw_assembler(this), left.to_Node_ptr(), right.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32NotEqual(this: *mut Self, left: TNode<Word32T>, right: TNode<Word32T>) -> TNode<BoolT> {
        let mut lhs: i32 = 0;
        let mut rhs: i32 = 0;
        if Self::TryToInt32Constant(this, TNode::<IntegralT>::new_T::<Word32T>(left), &raw mut lhs)
            && Self::TryToInt32Constant(this, TNode::<IntegralT>::new_T::<Word32T>(right), &raw mut rhs)
        {
            return Self::BoolConstant(this, lhs != rhs);
        }
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Word32NotEqual(Self::raw_assembler(this), left.to_Node_ptr(), right.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Equal(this: *mut Self, left: TNode<Word64T>, right: TNode<Word64T>) -> TNode<BoolT> {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if Self::TryToInt64Constant(this, TNode::<IntegralT>::new_T::<Word64T>(left), &raw mut lhs)
            && Self::TryToInt64Constant(this, TNode::<IntegralT>::new_T::<Word64T>(right), &raw mut rhs)
        {
            return Self::BoolConstant(this, lhs == rhs);
        }
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Word64Equal(Self::raw_assembler(this), left.to_Node_ptr(), right.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64NotEqual(this: *mut Self, left: TNode<Word64T>, right: TNode<Word64T>) -> TNode<BoolT> {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if Self::TryToInt64Constant(this, TNode::<IntegralT>::new_T::<Word64T>(left), &raw mut lhs)
            && Self::TryToInt64Constant(this, TNode::<IntegralT>::new_T::<Word64T>(right), &raw mut rhs)
        {
            return Self::BoolConstant(this, lhs != rhs);
        }
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Word64NotEqual(Self::raw_assembler(this), left.to_Node_ptr(), right.to_Node_ptr()),
        )
    }

    /// No-op on 32-bit, otherwise zero extend.
    pub unsafe fn ChangeUint32ToWord(this: *mut Self, value: TNode<Word32T>) -> TNode<UintPtrT> {
        if MachineOperatorBuilder::Is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::UncheckedCast_Node_ptr::<UintPtrT>(
                this,
                RawMachineAssembler::ChangeUint32ToUint64(Self::raw_assembler(this), value.to_Node_ptr()),
            );
        }
        Self::ReinterpretCast::<UintPtrT>(this, value.to_Node_ptr())
    }

    /// No-op on 32-bit, otherwise sign extend.
    pub unsafe fn ChangeInt32ToIntPtr(this: *mut Self, value: TNode<Word32T>) -> TNode<IntPtrT> {
        if MachineOperatorBuilder::Is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::UncheckedCast_Node_ptr::<IntPtrT>(
                this,
                RawMachineAssembler::ChangeInt32ToInt64(Self::raw_assembler(this), value.to_Node_ptr()),
            );
        }
        Self::ReinterpretCast::<IntPtrT>(this, value.to_Node_ptr())
    }

    /// Changes a double to an inptr_t for pointer arithmetic outside of Smi range.
    /// Assumes that the double can be exactly represented as an int.
    pub unsafe fn ChangeFloat64ToIntPtr(this: *mut Self, value: TNode<Float64T>) -> TNode<IntPtrT> {
        if MachineOperatorBuilder::Is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::UncheckedCast_Node_ptr::<IntPtrT>(
                this,
                RawMachineAssembler::ChangeFloat64ToInt64(Self::raw_assembler(this), value.to_Node_ptr()),
            );
        }
        Self::UncheckedCast_Node_ptr::<IntPtrT>(
            this,
            RawMachineAssembler::ChangeFloat64ToInt32(Self::raw_assembler(this), value.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeFloat64ToUintPtr(this: *mut Self, value: TNode<Float64T>) -> TNode<UintPtrT> {
        if MachineOperatorBuilder::Is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::UncheckedCast_Node_ptr::<UintPtrT>(
                this,
                RawMachineAssembler::ChangeFloat64ToUint64(Self::raw_assembler(this), value.to_Node_ptr()),
            );
        }
        Self::UncheckedCast_Node_ptr::<UintPtrT>(
            this,
            RawMachineAssembler::ChangeFloat64ToUint32(Self::raw_assembler(this), value.to_Node_ptr()),
        )
    }

    /// Same in the opposite direction.
    pub unsafe fn ChangeUintPtrToFloat64(this: *mut Self, value: TNode<UintPtrT>) -> TNode<Float64T> {
        if MachineOperatorBuilder::Is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::ChangeUint64ToFloat64(this, Self::ReinterpretCast::<Uint64T>(this, value.to_Node_ptr()));
        }
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::ChangeUint32ToFloat64(Self::raw_assembler(this), value.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeUint64ToFloat64(this: *mut Self, value: TNode<Uint64T>) -> TNode<Float64T> {
        // TODO(turbofan): Maybe we should introduce a ChangeUint64ToFloat64
        // machine operator to TurboFan here?
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::RoundUint64ToFloat64(Self::raw_assembler(this), value.to_Node_ptr()),
        )
    }

    /// Changes an intptr_t to a double, e.g. for storing an element index
    /// outside Smi range in a HeapNumber. Lossless on 32-bit,
    /// rounds on 64-bit (which doesn't affect valid element indices).
    pub unsafe fn RoundIntPtrToFloat64(this: *mut Self, value: *mut Node) -> TNode<Float64T> {
        if MachineOperatorBuilder::Is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::UncheckedCast_Node_ptr::<Float64T>(
                this,
                RawMachineAssembler::RoundInt64ToFloat64(Self::raw_assembler(this), value),
            );
        }
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::ChangeInt32ToFloat64(Self::raw_assembler(this), value),
        )
    }

    /// Truncates a float to a 32-bit integer. If the float is outside of 32-bit
    /// range, make sure that overflow detection is easy. In particular, return
    /// int_min instead of int_max on arm platforms by using parameter
    /// kSetOverflowToMin.
    pub unsafe fn TruncateFloat32ToInt32(this: *mut Self, value: TNode<Float32T>) -> TNode<Int32T> {
        Self::UncheckedCast_Node_ptr::<Int32T>(
            this,
            RawMachineAssembler::TruncateFloat32ToInt32(
                Self::raw_assembler(this),
                value.to_Node_ptr(),
                truncate_kind::kSetOverflowToMin,
            ),
        )
    }

    pub unsafe fn TruncateFloat64ToInt64(this: *mut Self, value: TNode<Float64T>) -> TNode<Int64T> {
        Self::UncheckedCast_Node_ptr::<Int64T>(
            this,
            RawMachineAssembler::TruncateFloat64ToInt64(
                Self::raw_assembler(this),
                value.to_Node_ptr(),
                truncate_kind::kSetOverflowToMin,
            ),
        )
    }

    pub unsafe fn BitcastFloat32ToInt32(this: *mut Self, a: TNode<Float32T>) -> TNode<Uint32T> {
        Self::UncheckedCast_Node_ptr::<Uint32T>(
            this,
            RawMachineAssembler::BitcastFloat32ToInt32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastFloat64ToInt64(this: *mut Self, a: TNode<Float64T>) -> TNode<Int64T> {
        Self::UncheckedCast_Node_ptr::<Int64T>(
            this,
            RawMachineAssembler::BitcastFloat64ToInt64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastInt32ToFloat32(this: *mut Self, a: TNode<Word32T>) -> TNode<Float32T> {
        Self::UncheckedCast_Node_ptr::<Float32T>(
            this,
            RawMachineAssembler::BitcastInt32ToFloat32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastInt64ToFloat64(this: *mut Self, a: TNode<Int64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::BitcastInt64ToFloat64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastMaybeObjectToWord(this: *mut Self, a: TNode<MaybeObject>) -> TNode<IntPtrT> {
        Self::UncheckedCast_Node_ptr::<IntPtrT>(
            this,
            RawMachineAssembler::BitcastMaybeObjectToWord(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastTaggedToWord(this: *mut Self, a: TNode<Object>) -> TNode<IntPtrT> {
        Self::UncheckedCast_Node_ptr::<IntPtrT>(
            this,
            RawMachineAssembler::BitcastTaggedToWord(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastTaggedToWordForTagAndSmiBits(
        this: *mut Self,
        a: TNode<Union_Smi_Object_aab6>,
    ) -> TNode<IntPtrT> {
        Self::UncheckedCast_Node_ptr::<IntPtrT>(
            this,
            RawMachineAssembler::BitcastTaggedToWordForTagAndSmiBits(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastWordToTagged(this: *mut Self, a: TNode<WordT>) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            RawMachineAssembler::BitcastWordToTagged(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastWordToTaggedSigned(this: *mut Self, a: TNode<WordT>) -> TNode<Smi> {
        Self::UncheckedCast_Node_ptr::<Smi>(
            this,
            RawMachineAssembler::BitcastWordToTaggedSigned(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeFloat16RawBitsToFloat64(this: *mut Self, a: TNode<Float16RawBitsT>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::ChangeFloat16RawBitsToFloat64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeFloat32ToFloat64(this: *mut Self, a: TNode<Float32T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::ChangeFloat32ToFloat64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeFloat64ToInt64(this: *mut Self, a: TNode<Float64T>) -> TNode<Int64T> {
        Self::UncheckedCast_Node_ptr::<Int64T>(
            this,
            RawMachineAssembler::ChangeFloat64ToInt64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeFloat64ToUint32(this: *mut Self, a: TNode<Float64T>) -> TNode<Uint32T> {
        Self::UncheckedCast_Node_ptr::<Uint32T>(
            this,
            RawMachineAssembler::ChangeFloat64ToUint32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeFloat64ToUint64(this: *mut Self, a: TNode<Float64T>) -> TNode<Uint64T> {
        Self::UncheckedCast_Node_ptr::<Uint64T>(
            this,
            RawMachineAssembler::ChangeFloat64ToUint64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeInt32ToFloat64(this: *mut Self, a: TNode<Int32T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::ChangeInt32ToFloat64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeInt32ToInt64(this: *mut Self, a: TNode<Int32T>) -> TNode<Int64T> {
        Self::UncheckedCast_Node_ptr::<Int64T>(
            this,
            RawMachineAssembler::ChangeInt32ToInt64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeInt64ToFloat64(this: *mut Self, a: TNode<Int64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::ChangeInt64ToFloat64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeUint32ToFloat64(this: *mut Self, a: TNode<Word32T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::ChangeUint32ToFloat64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeUint32ToUint64(this: *mut Self, a: TNode<Word32T>) -> TNode<Uint64T> {
        Self::UncheckedCast_Node_ptr::<Uint64T>(
            this,
            RawMachineAssembler::ChangeUint32ToUint64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32Abs(this: *mut Self, a: TNode<Float32T>) -> TNode<Float32T> {
        Self::UncheckedCast_Node_ptr::<Float32T>(
            this,
            RawMachineAssembler::Float32Abs(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Abs(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Abs(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Acos(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Acos(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Acosh(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Acosh(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Asin(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Asin(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Asinh(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Asinh(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Atan(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Atan(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Atanh(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Atanh(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Cbrt(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Cbrt(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Cos(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Cos(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Cosh(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Cosh(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Exp(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Exp(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Expm1(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Expm1(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64ExtractHighWord32(this: *mut Self, a: TNode<Float64T>) -> TNode<Uint32T> {
        Self::UncheckedCast_Node_ptr::<Uint32T>(
            this,
            RawMachineAssembler::Float64ExtractHighWord32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64ExtractLowWord32(this: *mut Self, a: TNode<Float64T>) -> TNode<Uint32T> {
        Self::UncheckedCast_Node_ptr::<Uint32T>(
            this,
            RawMachineAssembler::Float64ExtractLowWord32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Log(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Log(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Log10(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Log10(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Log1p(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Log1p(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Log2(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Log2(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Neg(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Neg(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64RoundDown(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64RoundDown(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64RoundTiesEven(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64RoundTiesEven(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64RoundTruncate(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64RoundTruncate(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64RoundUp(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64RoundUp(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64SilenceNaN(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64SilenceNaN(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Sin(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Sin(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Sinh(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Sinh(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Sqrt(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Sqrt(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Tan(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Tan(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Tanh(this: *mut Self, a: TNode<Float64T>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            RawMachineAssembler::Float64Tanh(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn I8x16BitMask(this: *mut Self, a: TNode<I8x16T>) -> TNode<Int32T> {
        Self::UncheckedCast_Node_ptr::<Int32T>(
            this,
            RawMachineAssembler::I8x16BitMask(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn I8x16Splat(this: *mut Self, a: TNode<Int32T>) -> TNode<I8x16T> {
        Self::UncheckedCast_Node_ptr::<I8x16T>(
            this,
            RawMachineAssembler::I8x16Splat(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32AbsWithOverflow(this: *mut Self, a: TNode<Int32T>) -> TNode_PairT_Int32T_BoolT {
        Self::UncheckedCast_Node_ptr::<PairT<Int32T, BoolT>>(
            this,
            RawMachineAssembler::Int32AbsWithOverflow(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64AbsWithOverflow(this: *mut Self, a: TNode<Int64T>) -> TNode_PairT_Int64T_BoolT {
        Self::UncheckedCast_Node_ptr::<PairT<Int64T, BoolT>>(
            this,
            RawMachineAssembler::Int64AbsWithOverflow(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrAbsWithOverflow(this: *mut Self, a: TNode<IntPtrT>) -> TNode_PairT_IntPtrT_BoolT {
        Self::UncheckedCast_Node_ptr::<PairT<IntPtrT, BoolT>>(
            this,
            RawMachineAssembler::IntPtrAbsWithOverflow(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn RoundFloat64ToInt32(this: *mut Self, a: TNode<Float64T>) -> TNode<Int32T> {
        Self::UncheckedCast_Node_ptr::<Int32T>(
            this,
            RawMachineAssembler::RoundFloat64ToInt32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn RoundInt32ToFloat32(this: *mut Self, a: TNode<Int32T>) -> TNode<Float32T> {
        Self::UncheckedCast_Node_ptr::<Float32T>(
            this,
            RawMachineAssembler::RoundInt32ToFloat32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn StackPointerGreaterThan(this: *mut Self, a: TNode<WordT>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::StackPointerGreaterThan(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn TruncateFloat64ToFloat16RawBits(this: *mut Self, a: TNode<Float64T>) -> TNode<Float16RawBitsT> {
        Self::UncheckedCast_Node_ptr::<Float16RawBitsT>(
            this,
            RawMachineAssembler::TruncateFloat64ToFloat16RawBits(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn TruncateFloat64ToFloat32(this: *mut Self, a: TNode<Float64T>) -> TNode<Float32T> {
        Self::UncheckedCast_Node_ptr::<Float32T>(
            this,
            RawMachineAssembler::TruncateFloat64ToFloat32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn TruncateFloat64ToWord32(this: *mut Self, a: TNode<Float64T>) -> TNode<Uint32T> {
        Self::UncheckedCast_Node_ptr::<Uint32T>(
            this,
            RawMachineAssembler::TruncateFloat64ToWord32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn TruncateInt64ToInt32(this: *mut Self, a: TNode<Int64T>) -> TNode<Int32T> {
        Self::UncheckedCast_Node_ptr::<Int32T>(
            this,
            RawMachineAssembler::TruncateInt64ToInt32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32BinaryNot(this: *mut Self, a: TNode<Word32T>) -> TNode<BoolT> {
        Self::UncheckedCast_Node_ptr::<BoolT>(
            this,
            RawMachineAssembler::Word32BinaryNot(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32BitwiseNot_TNode_Word32T(this: *mut Self, a: TNode<Word32T>) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::Word32BitwiseNot(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Clz(this: *mut Self, a: TNode<Word32T>) -> TNode<Int32T> {
        Self::UncheckedCast_Node_ptr::<Int32T>(
            this,
            RawMachineAssembler::Word32Clz(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Ctz(this: *mut Self, a: TNode<Word32T>) -> TNode<Int32T> {
        Self::UncheckedCast_Node_ptr::<Int32T>(
            this,
            RawMachineAssembler::Word32Ctz(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Popcnt(this: *mut Self, a: TNode<Word32T>) -> TNode<Int32T> {
        Self::UncheckedCast_Node_ptr::<Int32T>(
            this,
            RawMachineAssembler::Word32Popcnt(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Clz(this: *mut Self, a: TNode<Word64T>) -> TNode<Int64T> {
        Self::UncheckedCast_Node_ptr::<Int64T>(
            this,
            RawMachineAssembler::Word64Clz(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Ctz(this: *mut Self, a: TNode<Word64T>) -> TNode<Int64T> {
        Self::UncheckedCast_Node_ptr::<Int64T>(
            this,
            RawMachineAssembler::Word64Ctz(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Not_TNode_Word64T(this: *mut Self, a: TNode<Word64T>) -> TNode<Word64T> {
        Self::UncheckedCast_Node_ptr::<Word64T>(
            this,
            RawMachineAssembler::Word64Not(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Popcnt(this: *mut Self, a: TNode<Word64T>) -> TNode<Int64T> {
        Self::UncheckedCast_Node_ptr::<Int64T>(
            this,
            RawMachineAssembler::Word64Popcnt(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn WordNot(this: *mut Self, a: TNode<WordT>) -> TNode<WordT> {
        Self::UncheckedCast_Node_ptr::<WordT>(
            this,
            RawMachineAssembler::WordNot(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    /// Load raw memory location.
    pub unsafe fn Load(this: *mut Self, type_: MachineType, base: *mut Node) -> *mut Node {
        RawMachineAssembler::Load(Self::raw_assembler(this), type_, base)
    }

    pub unsafe fn Load_MachineType_Node_ptr_Node_ptr(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        RawMachineAssembler::Load_Node_ptr(Self::raw_assembler(this), type_, base, offset)
    }

    pub unsafe fn LoadImmutable(this: *mut Self, type_: MachineType, base: *mut Node) -> *mut Node {
        RawMachineAssembler::LoadImmutable(Self::raw_assembler(this), type_, base)
    }

    pub unsafe fn LoadImmutable_Node_ptr(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        RawMachineAssembler::LoadImmutable_Node_ptr(Self::raw_assembler(this), type_, base, offset)
    }

    /// Load uncompressed tagged value from (most likely off JS heap) memory
    /// location.
    pub unsafe fn LoadFullTagged(this: *mut Self, base: *mut Node) -> TNode<Object> {
        Self::BitcastWordToTagged(this, TNode::<WordT>::new_T::<RawPtrT>(Self::Load_RawPtrT(this, base)))
    }

    pub unsafe fn LoadFullTagged_TNode_IntPtrT(
        this: *mut Self,
        base: *mut Node,
        offset: TNode<IntPtrT>,
    ) -> TNode<Object> {
        // Please use LoadFromObject(MachineType::MapInHeader(), object,
        // IntPtrConstant(-kHeapObjectTag)) instead.
        Self::BitcastWordToTagged(
            this,
            TNode::<WordT>::new_T::<RawPtrT>(Self::Load_RawPtrT_TNode_WordT(
                this,
                base,
                TNode::<WordT>::new_T::<IntPtrT>(offset),
            )),
        )
    }

    pub unsafe fn AtomicLoad(
        this: *mut Self,
        type_: MachineType,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> *mut Node {
        RawMachineAssembler::AtomicLoad(
            Self::raw_assembler(this),
            AtomicLoadParameters::new(type_, order, memory_access_kind::kNormal),
            base.to_Node_ptr(),
            offset.to_Node_ptr(),
        )
    }

    pub unsafe fn AtomicLoad64<Type: Copy>(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Type> {
        Self::UncheckedCast_Node_ptr::<Type>(
            this,
            RawMachineAssembler::AtomicLoad64(
                Self::raw_assembler(this),
                AtomicLoadParameters::new(MachineType::Uint64(), order, memory_access_kind::kNormal),
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn AtomicAdd64<Type: Copy>(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        Self::UncheckedCast_Node_ptr::<Type>(
            this,
            RawMachineAssembler::AtomicAdd64(
                Self::raw_assembler(this),
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
                value_high.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn AtomicSub64<Type: Copy>(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        Self::UncheckedCast_Node_ptr::<Type>(
            this,
            RawMachineAssembler::AtomicSub64(
                Self::raw_assembler(this),
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
                value_high.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn AtomicAnd64<Type: Copy>(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        Self::UncheckedCast_Node_ptr::<Type>(
            this,
            RawMachineAssembler::AtomicAnd64(
                Self::raw_assembler(this),
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
                value_high.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn AtomicOr64<Type: Copy>(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        Self::UncheckedCast_Node_ptr::<Type>(
            this,
            RawMachineAssembler::AtomicOr64(
                Self::raw_assembler(this),
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
                value_high.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn AtomicXor64<Type: Copy>(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        Self::UncheckedCast_Node_ptr::<Type>(
            this,
            RawMachineAssembler::AtomicXor64(
                Self::raw_assembler(this),
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
                value_high.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn AtomicExchange64<Type: Copy>(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        Self::UncheckedCast_Node_ptr::<Type>(
            this,
            RawMachineAssembler::AtomicExchange64(
                Self::raw_assembler(this),
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
                value_high.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn AtomicCompareExchange64<Type: Copy>(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
        old_value: TNode<UintPtrT>,
        new_value: TNode<UintPtrT>,
        old_value_high: TNode<UintPtrT>,
        new_value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        // This uses Uint64() intentionally: AtomicCompareExchange is not implemented
        // for Int64(), which is fine because the machine instruction only cares
        // about words.
        Self::UncheckedCast_Node_ptr::<Type>(
            this,
            RawMachineAssembler::AtomicCompareExchange64(
                Self::raw_assembler(this),
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
                old_value.to_Node_ptr(),
                old_value_high.to_Node_ptr(),
                new_value.to_Node_ptr(),
                new_value_high.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn TrustedCastImpl_T<T: Copy>(
        this: *mut Self,
        value: TNode<T>,
        location: *const i8,
    ) -> CodeAssembler_CheckedNode<T, true, true> {
        CodeAssembler_CheckedNode::<T, true, true>::new(value.to_Node_ptr(), this, location)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Node_ptr<T: Copy>(this: *mut Self, value: *mut Node) -> TNode<T> {
        TNode::<T>::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast<U: Copy, T: Copy>(this: *mut Self, value: TNode<U>) -> TNode<T> {
        TNode::<T>::UncheckedCast(value.to_Node_ptr())
    }

    /// ReinterpretCast<T>(v) has the power to cast even when the type of v is
    /// unrelated to T. Use with care.
    #[inline]
    pub unsafe fn ReinterpretCast<T: Copy>(this: *mut Self, value: *mut Node) -> TNode<T> {
        TNode::<T>::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn Cast_T<T: Copy>(
        this: *mut Self,
        value: TNode<T>,
        location: *const i8,
    ) -> CodeAssembler_CheckedNode<T, true, false> {
        CodeAssembler_CheckedNode::<T, true, false>::new(value.to_Node_ptr(), this, location)
    }

    /// Since TrustedCasts are inherently unsafe the "legitimation" shall document
    /// the reasoning behind its safe use.
    #[inline]
    pub unsafe fn compiler_TrustedCast_T_i8_ptr_i8_ptr_600_d39c9<U: Copy>(
        this: *mut Self,
        value: TNode<U>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<Code> {
        CodeAssembler_CheckedNode::<U, true, true>::to_TNode_Code(&mut Self::TrustedCastImpl_T::<U>(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn compiler_TrustedCast_T_i8_ptr_i8_ptr_600_49e61<U: Copy>(
        this: *mut Self,
        value: TNode<U>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<InterpreterData> {
        CodeAssembler_CheckedNode::<U, true, true>::to_TNode_InterpreterData(&mut Self::TrustedCastImpl_T::<U>(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn compiler_TrustedCast_T_i8_ptr_i8_ptr_600_51e69<U: Copy>(
        this: *mut Self,
        value: TNode<U>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<WasmTrustedInstanceData> {
        CodeAssembler_CheckedNode::<U, true, true>::to_TNode_WasmTrustedInstanceData(&mut Self::TrustedCastImpl_T::<U>(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn compiler_SmiConstant_T_668_e27d9(this: *mut Self, value: u8) -> TNode<Smi> {
        Self::SmiConstant(this, value as i32)
    }

    #[inline]
    pub unsafe fn compiler_SmiConstant_T_668_08d8b(this: *mut Self, value: u32) -> TNode<Smi> {
        Self::SmiConstant(this, value as i32)
    }

    #[inline]
    pub unsafe fn compiler_SmiConstant_T_668_8c835(this: *mut Self, value: i32) -> TNode<Smi> {
        Self::SmiConstant(this, value)
    }

    #[inline]
    pub unsafe fn HeapConstantNoHole<Type: Copy>(this: *mut Self, object: Handle<Type>) -> TNode<Type> {
        Self::UncheckedCast::<HeapObject, Type>(
            this,
            Self::UntypedHeapConstantNoHole(this, Handle::<HeapObject>::new_T_172::<Type>(object)),
        )
    }

    #[inline]
    pub unsafe fn UncheckedParameter<T: Copy>(this: *mut Self, value: i32) -> TNode<T> {
        Self::UncheckedCast_Node_ptr::<T>(this, Self::UntypedParameter(this, value))
    }

    #[inline]
    pub unsafe fn Comment_i8_ptr_ref(
        this: *mut Self,
        message: CodeAssembler_MessageWithSourceLocation,
        args: *mut *const i8,
    ) {
        if !FlagValues::code_comments.to_bool() {
            return;
        }
        rt::local!(s, ostringstream);
        ostringstream::ctor(s);
        let _s = rt::guard(s);
        {
            let unused_tmp_array_for_use_macro: [Use; 2] = [
                Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(s as *mut ostream, message.message)),
                Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(s as *mut ostream, *args)),
            ];
        }
        if message.loc.to_bool() {
            {
                rt::temp!(t_1, string);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(s as *mut ostream, c" - ".as_ptr()),
                    {
                        SourceLocation::ToString(t_1.p(), &raw const message.loc);
                        t_1.live()
                    },
                );
            }
        }
        {
            rt::temp!(t_2, string);
            ostringstream::str_(t_2.p(), s);
            Self::EmitComment(this, t_2.live());
        }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Load_Node_ptr_TNode_WordT_946<Type: Copy>(
        this: *mut Self,
        base: *mut Node,
        offset: TNode<WordT>,
    ) -> TNode<Type> {
        Self::UncheckedCast_Node_ptr::<Type>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(this, internal_value_3bd4d, base, offset.to_Node_ptr()),
        )
    }

    /// Projections
    #[inline]
    pub unsafe fn Projection<T1: Copy, T2: Copy, T: Copy, const INDEX: i32>(
        this: *mut Self,
        value: TNode<PairT<T1, T2>>,
    ) -> TNode<T> {
        Self::UncheckedCast_Node_ptr::<T>(this, Self::Projection_i32(this, INDEX, value.to_Node_ptr()))
    }

    /// Calls
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CallRuntime_FunctionId_TNode_Object_T_T_1410<T: Copy, U: Copy, T_2: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
    ) -> TNode<T_2> {
        Self::UncheckedCast_Node_ptr::<T_2>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<U>(args_4)),
                    ] as *const [TNode<Object>; 2] as *const TNode<Object>,
                    __size_: 2,
                },
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CallRuntime_FunctionId_TNode_Object_T_TNode_Object_1410<T: Copy, T_2: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<Object>,
    ) -> TNode<T_2> {
        Self::UncheckedCast_Node_ptr::<T_2>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args)),
                        implicit_cast::<Object>(args_4),
                    ] as *const [TNode<Object>; 2] as *const TNode<Object>,
                    __size_: 2,
                },
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CallRuntime_FunctionId_TNode_Object_T_T_TNode_Object_1410<T: Copy, U: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<Object>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<U>(args_4)),
                        implicit_cast::<Object>(args_5),
                    ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                    __size_: 3,
                },
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CallRuntime_FunctionId_TNode_Object_T_T_T_T_1410<T: Copy, U: Copy, V: Copy, W: Copy, T_2: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
    ) -> TNode<T_2> {
        Self::UncheckedCast_Node_ptr::<T_2>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<U>(args_4)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<V>(args_5)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<W>(args_6)),
                    ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                    __size_: 4,
                },
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CallRuntime_FunctionId_TNode_Object_T_T_TNode_Object_T_1410<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<Object>,
        args_6: TNode<V>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<U>(args_4)),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<V>(args_6)),
                    ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                    __size_: 4,
                },
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CallRuntime_FunctionId_TNode_Object_T_1410<T: Copy, T_2: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
    ) -> TNode<T_2> {
        Self::UncheckedCast_Node_ptr::<T_2>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args))] as *const [TNode<Object>; 1]
                        as *const TNode<Object>,
                    __size_: 1,
                },
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CallRuntime_FunctionId_TNode_Object_T_TNode_Object_TNode_Ob<T: Copy, T_2: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> TNode<T_2> {
        Self::UncheckedCast_Node_ptr::<T_2>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args)),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                    ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                    __size_: 3,
                },
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CallRuntime_FunctionId_TNode_Object_T_TNode_Object_T_1410<T: Copy, U: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<Object>,
        args_5: TNode<U>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args)),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<U>(args_5)),
                    ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                    __size_: 3,
                },
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CallRuntime_FunctionId_TNode_Object_TNode_Object_T_1410<T: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<T>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args_4)),
                    ] as *const [TNode<Object>; 2] as *const TNode<Object>,
                    __size_: 2,
                },
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn compiler_CallRuntime_FunctionId_TNode_Object_TNode_Object_TNode_Obje_caecb<T: Copy, U: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<T>,
        args_6: TNode<U>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args_5)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<U>(args_6)),
                    ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                    __size_: 4,
                },
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn compiler_CallRuntime_FunctionId_TNode_Object_TNode_Object_TNode_Obje_f2713<T: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
    ) -> TNode<T> {
        Self::UncheckedCast_Node_ptr::<T>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[implicit_cast::<Object>(args), implicit_cast::<Object>(args_4)]
                        as *const [TNode<Object>; 2] as *const TNode<Object>,
                    __size_: 2,
                },
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CallRuntime_FunctionId_TNode_Object_TNode_Object_1410<T: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
    ) -> TNode<T> {
        Self::UncheckedCast_Node_ptr::<T>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[implicit_cast::<Object>(args)] as *const [TNode<Object>; 1] as *const TNode<Object>,
                    __size_: 1,
                },
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CallRuntime_FunctionId_TNode_Object_T_T_T_1410<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<U>(args_4)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<V>(args_5)),
                    ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                    __size_: 3,
                },
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CallRuntime_TNode_JSAny<T: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_4: TNode<Object>,
        args_5: TNode<TaggedIndex>,
        args_6: TNode<T>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args)),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<TaggedIndex>(args_5)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args_6)),
                    ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                    __size_: 4,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime<T: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
    ) -> TNode<T> {
        Self::UncheckedCast_Node_ptr::<T>(
            this,
            Self::CallRuntimeImpl(this, function, context, initializer_list::<TNode<Object>>::new()),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn TailCallRuntime_FunctionId_TNode_Object_T_T_1417<T: Copy, U: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
    ) {
        let argc: i32 = 2;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<U>(args_4)),
                ] as *const [TNode<Object>; 2] as *const TNode<Object>,
                __size_: 2,
            },
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn TailCallRuntime_FunctionId_TNode_Object_T_T_T_T_1417<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
    ) {
        let argc: i32 = 4;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<U>(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<V>(args_5)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<W>(args_6)),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size_: 4,
            },
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn compiler_TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_TNode_Ob_fa25f<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
    >(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<U>,
        args_7: TNode<V>,
        args_8: TNode<W>,
    ) {
        let argc: i32 = 6;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args)),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<U>(args_6)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<V>(args_7)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<W>(args_8)),
                ] as *const [TNode<Object>; 6] as *const TNode<Object>,
                __size_: 6,
            },
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_T_T_1417<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<Object>,
        args_5: TNode<U>,
        args_6: TNode<V>,
    ) {
        let argc: i32 = 4;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args)),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<U>(args_5)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<V>(args_6)),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size_: 4,
            },
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_1417<T: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<Object>,
    ) {
        let argc: i32 = 2;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args)), implicit_cast::<Object>(args_4)]
                    as *const [TNode<Object>; 2] as *const TNode<Object>,
                __size_: 2,
            },
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn TailCallRuntime_FunctionId_TNode_Object_T_1417<T: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
    ) {
        let argc: i32 = 1;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args))] as *const [TNode<Object>; 1]
                    as *const TNode<Object>,
                __size_: 1,
            },
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn TailCallRuntime_FunctionId_TNode_Object_TNode_Object_T_T_T_TNod<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<T>,
        args_5: TNode<U>,
        args_6: TNode<V>,
        args_7: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<U>(args_5)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<V>(args_6)),
                    implicit_cast::<Object>(args_7),
                ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                __size_: 5,
            },
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn TailCallRuntime_FunctionId_TNode_Object_TNode_Object_T_T_1417<T: Copy, U: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<T>,
        args_5: TNode<U>,
    ) {
        let argc: i32 = 3;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<U>(args_5)),
                ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                __size_: 3,
            },
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn TailCallRuntime_FunctionId_TNode_Object_T_T_T_1417<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
    ) {
        let argc: i32 = 3;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<U>(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<V>(args_5)),
                ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                __size_: 3,
            },
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn compiler_TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_TNode_Ob_6980f<T: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 3;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args)),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                __size_: 3,
            },
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn TailCallRuntime_FunctionId_TNode_Object_TNode_JSAny_T_TNode_Obj<T: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_4: TNode<T>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 3;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args_4)),
                    implicit_cast::<Object>(args_5),
                ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                __size_: 3,
            },
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn TailCallRuntime_FunctionId_TNode_Object_TNode_JSAny_TNode_Objec<T: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_4: TNode<Object>,
        args_5: TNode<T>,
    ) {
        let argc: i32 = 3;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args)),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<T>(args_5)),
                ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                __size_: 3,
            },
        );
    }

    ///
    /// If context passed to CallBuiltin is nullptr, it won't be passed to the
    /// builtin.
    ///
    #[inline]
    pub unsafe fn CallBuiltin_Builtin_TNode_Object_T_T_1449<T: Copy, U: Copy, T_2: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
    ) -> TNode<T_2> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        let call = Self::compiler_CallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_b16c1::<T, U, T_2>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
        );
        if maybe_needs_switch {
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltin<T: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
    ) -> TNode<Object> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        let call = Self::CallStub::<T>(this, &callable.descriptor(), target, context, args);
        if maybe_needs_switch {
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltin_Builtin_TNode_Object_T_T_T_1449<T: Copy, U: Copy, V: Copy, T_2: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
    ) -> TNode<T_2> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        let call = Self::compiler_CallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_05b37::<T, U, V, T_2>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
        );
        if maybe_needs_switch {
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449<T: Copy, U: Copy, V: Copy, W: Copy, T_2: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
    ) -> TNode<T_2> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        let call = Self::compiler_CallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_9cf87::<T, U, V, W, T_2>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
            args_6,
        );
        if maybe_needs_switch {
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1449<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        T_2: Copy,
    >(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
        args_7: TNode<X>,
    ) -> TNode<T_2> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        let call = Self::compiler_CallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_fe639::<T, U, V, W, X, T_2>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        if maybe_needs_switch {
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltin_TNode_Object<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<T>,
        args_6: TNode<U>,
        args_7: TNode<V>,
        args_8: TNode<W>,
    ) -> TNode<Object> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        let call = Self::CallStub_TNode_Object::<T, U, V, W>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        if maybe_needs_switch {
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn TailCallBuiltin_Builtin_TNode_Object_T_T_T_1481<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_d6357::<T, U, V>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
        args_7: TNode<X>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_4754f::<T, U, V, W, X>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    #[inline]
    pub unsafe fn TailCallBuiltin_Builtin_TNode_Object_T_T_1481<T: Copy, U: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_a76bb::<T, U>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn TailCallBuiltin_Builtin_TNode_Object_T_1481<T: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_088b5::<T>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
        );
    }

    #[inline]
    pub unsafe fn TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_5b46d::<T, U, V, W>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
            args_6,
        );
    }

    #[inline]
    pub unsafe fn TailCallBuiltin_Builtin_TNode_Object_T_TNode_Object_T_T_T_T_148<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
    >(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_4: TNode<Object>,
        args_5: TNode<U>,
        args_6: TNode<V>,
        args_7: TNode<W>,
        args_8: TNode<X>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_aa325::<T, U, V, W, X>(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
    }

    //
    // If context passed to CallStub is nullptr, it won't be passed to the stub.
    //

    #[inline]
    pub unsafe fn compiler_CallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_b16c1<
        T: Copy,
        U: Copy,
        T_2: Copy,
    >(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_5: TNode<U>,
    ) -> TNode<T_2> {
        Self::UncheckedCast_Node_ptr::<T_2>(
            this,
            Self::compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__75fbf::<T, U>(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode::<Object>::new_T::<Code>(target),
                context,
                args,
                args_5,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallStub<T: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__f329f::<T>(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode::<Object>::new_T::<Code>(target),
                context,
                args,
            ),
        )
    }

    #[inline]
    pub unsafe fn compiler_CallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_05b37<
        T: Copy,
        U: Copy,
        V: Copy,
        T_2: Copy,
    >(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_5: TNode<U>,
        args_6: TNode<V>,
    ) -> TNode<T_2> {
        Self::UncheckedCast_Node_ptr::<T_2>(
            this,
            Self::compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__a8c6b::<T, U, V>(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode::<Object>::new_T::<Code>(target),
                context,
                args,
                args_5,
                args_6,
            ),
        )
    }

    #[inline]
    pub unsafe fn compiler_CallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_9cf87<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        T_2: Copy,
    >(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_5: TNode<U>,
        args_6: TNode<V>,
        args_7: TNode<W>,
    ) -> TNode<T_2> {
        Self::UncheckedCast_Node_ptr::<T_2>(
            this,
            Self::compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__44cdd::<T, U, V, W>(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode::<Object>::new_T::<Code>(target),
                context,
                args,
                args_5,
                args_6,
                args_7,
            ),
        )
    }

    #[inline]
    pub unsafe fn compiler_CallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_fe639<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        T_2: Copy,
    >(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_5: TNode<U>,
        args_6: TNode<V>,
        args_7: TNode<W>,
        args_8: TNode<X>,
    ) -> TNode<T_2> {
        Self::UncheckedCast_Node_ptr::<T_2>(
            this,
            Self::compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__f50dd::<T, U, V, W, X>(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode::<Object>::new_T::<Code>(target),
                context,
                args,
                args_5,
                args_6,
                args_7,
                args_8,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallStub_TNode_Object<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<T>,
        args_7: TNode<U>,
        args_8: TNode<V>,
        args_9: TNode<W>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallStubR_TNode_Object::<T, U, V, W>(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode::<Object>::new_T::<Code>(target),
                context,
                args,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
            ),
        )
    }

    #[inline]
    pub unsafe fn compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_d6357<
        T: Copy,
        U: Copy,
        V: Copy,
    >(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_5: TNode<U>,
        args_6: TNode<V>,
    ) {
        Self::TailCallStubImpl(
            this,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[args.to_Node_ptr(), args_5.to_Node_ptr(), args_6.to_Node_ptr()] as *const [*mut Node; 3]
                    as *const *mut Node,
                __size_: 3,
            },
        );
    }

    #[inline]
    pub unsafe fn compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_4754f<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
    >(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_5: TNode<U>,
        args_6: TNode<V>,
        args_7: TNode<W>,
        args_8: TNode<X>,
    ) {
        Self::TailCallStubImpl(
            this,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[
                    args.to_Node_ptr(),
                    args_5.to_Node_ptr(),
                    args_6.to_Node_ptr(),
                    args_7.to_Node_ptr(),
                    args_8.to_Node_ptr(),
                ] as *const [*mut Node; 5] as *const *mut Node,
                __size_: 5,
            },
        );
    }

    #[inline]
    pub unsafe fn compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_a76bb<T: Copy, U: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_5: TNode<U>,
    ) {
        Self::TailCallStubImpl(
            this,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[args.to_Node_ptr(), args_5.to_Node_ptr()] as *const [*mut Node; 2] as *const *mut Node,
                __size_: 2,
            },
        );
    }

    #[inline]
    pub unsafe fn compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_088b5<T: Copy>(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
    ) {
        Self::TailCallStubImpl(
            this,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[args.to_Node_ptr()] as *const [*mut Node; 1] as *const *mut Node,
                __size_: 1,
            },
        );
    }

    #[inline]
    pub unsafe fn compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_5b46d<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
    >(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_5: TNode<U>,
        args_6: TNode<V>,
        args_7: TNode<W>,
    ) {
        Self::TailCallStubImpl(
            this,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[args.to_Node_ptr(), args_5.to_Node_ptr(), args_6.to_Node_ptr(), args_7.to_Node_ptr()]
                    as *const [*mut Node; 4] as *const *mut Node,
                __size_: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_aa325<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
    >(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_5: TNode<Object>,
        args_6: TNode<U>,
        args_7: TNode<V>,
        args_8: TNode<W>,
        args_9: TNode<X>,
    ) {
        Self::TailCallStubImpl(
            this,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[
                    args.to_Node_ptr(),
                    args_5.to_Node_ptr(),
                    args_6.to_Node_ptr(),
                    args_7.to_Node_ptr(),
                    args_8.to_Node_ptr(),
                    args_9.to_Node_ptr(),
                ] as *const [*mut Node; 6] as *const *mut Node,
                __size_: 6,
            },
        );
    }

    #[inline]
    pub unsafe fn compiler_TailCallBuiltinThenBytecodeDispatch_Builtin_Node_ptr_TNode_JSAny_TNode_Word32T_T_TN_24455<
        T: Copy,
    >(
        this: *mut Self,
        builtin: Builtin,
        context: *mut Node,
        args: TNode<JSAny>,
        args_4: TNode<Word32T>,
        args_5: TNode<T>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::TailCallStubThenBytecodeDispatchImpl(
            this,
            &callable.descriptor(),
            target.to_Node_ptr(),
            context,
            initializer_list::<*mut Node> {
                __begin_: &[
                    args.to_Node_ptr(),
                    args_4.to_Node_ptr(),
                    args_5.to_Node_ptr(),
                    args_6.to_Node_ptr(),
                    args_7.to_Node_ptr(),
                ] as *const [*mut Node; 5] as *const *mut Node,
                __size_: 5,
            },
        );
    }

    #[inline]
    pub unsafe fn compiler_TailCallBuiltinThenBytecodeDispatch_Builtin_Node_ptr_TNode_JSAny_TNode_Word32T_T_TN_8e2d9<
        T: Copy,
    >(
        this: *mut Self,
        builtin: Builtin,
        context: *mut Node,
        args: TNode<JSAny>,
        args_4: TNode<Word32T>,
        args_5: TNode<T>,
        args_6: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::TailCallStubThenBytecodeDispatchImpl(
            this,
            &callable.descriptor(),
            target.to_Node_ptr(),
            context,
            initializer_list::<*mut Node> {
                __begin_: &[args.to_Node_ptr(), args_4.to_Node_ptr(), args_5.to_Node_ptr(), args_6.to_Node_ptr()]
                    as *const [*mut Node; 4] as *const *mut Node,
                __size_: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallBuiltinThenBytecodeDispatch<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: *mut Node,
        args: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::TailCallStubThenBytecodeDispatchImpl(
            this,
            &callable.descriptor(),
            target.to_Node_ptr(),
            context,
            initializer_list::<*mut Node> {
                __begin_: &[args.to_Node_ptr(), args_4.to_Node_ptr(), args_5.to_Node_ptr()] as *const [*mut Node; 3]
                    as *const *mut Node,
                __size_: 3,
            },
        );
    }

    /// LINT.IfChange
    /// Call the given JavaScript callable through one of the JS Call builtins.
    #[inline]
    pub unsafe fn compiler_CallJS_Builtin_TNode_Context_TNode_Object_TNode_JSAny__23e93<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<JSAny>,
        args: TNode<T>,
        args_6: TNode<U>,
        args_7: TNode<V>,
    ) -> TNode<JSAny> {
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {CallBuiltin} for example.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = JSParameterCount(3);
        let arity = Self::Int32Constant(this, argc);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        CodeAssembler_CheckedNode_Object_0::to_TNode_JSAny(&mut Self::Cast(
            this,
            Self::CallJSStubImpl(
                this,
                &callable.descriptor(),
                TNode::<Object>::new_T::<Code>(target),
                TNode::<Object>::new_T::<Context>(context),
                function,
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                arity,
                __Cr_optional_15d95::<TNode<JSDispatchHandleT>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                initializer_list::<*mut Node> {
                    __begin_: &[receiver.to_Node_ptr(), args.to_Node_ptr(), args_6.to_Node_ptr(), args_7.to_Node_ptr()]
                        as *const [*mut Node; 4] as *const *mut Node,
                    __size_: 4,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn compiler_CallJS_Builtin_TNode_Context_TNode_Object_TNode_JSAny__a948f<T: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<JSAny>,
        args: TNode<T>,
        args_6: TNode<T>,
    ) -> TNode<JSAny> {
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {CallBuiltin} for example.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = JSParameterCount(2);
        let arity = Self::Int32Constant(this, argc);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        CodeAssembler_CheckedNode_Object_0::to_TNode_JSAny(&mut Self::Cast(
            this,
            Self::CallJSStubImpl(
                this,
                &callable.descriptor(),
                TNode::<Object>::new_T::<Code>(target),
                TNode::<Object>::new_T::<Context>(context),
                function,
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                arity,
                __Cr_optional_15d95::<TNode<JSDispatchHandleT>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                initializer_list::<*mut Node> {
                    __begin_: &[receiver.to_Node_ptr(), args.to_Node_ptr(), args_6.to_Node_ptr()]
                        as *const [*mut Node; 3] as *const *mut Node,
                    __size_: 3,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn compiler_CallJS_Builtin_TNode_Context_TNode_Object_TNode_JSAny__cf195<T: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<JSAny>,
        args: TNode<T>,
    ) -> TNode<JSAny> {
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {CallBuiltin} for example.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = JSParameterCount(1);
        let arity = Self::Int32Constant(this, argc);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        CodeAssembler_CheckedNode_Object_0::to_TNode_JSAny(&mut Self::Cast(
            this,
            Self::CallJSStubImpl(
                this,
                &callable.descriptor(),
                TNode::<Object>::new_T::<Code>(target),
                TNode::<Object>::new_T::<Context>(context),
                function,
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                arity,
                __Cr_optional_15d95::<TNode<JSDispatchHandleT>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                initializer_list::<*mut Node> {
                    __begin_: &[receiver.to_Node_ptr(), args.to_Node_ptr()] as *const [*mut Node; 2]
                        as *const *mut Node,
                    __size_: 2,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn compiler_CallJS_Builtin_TNode_Context_TNode_Object_TNode_JSAny__a9bbd<T: Copy>(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<JSAny>,
        args: TNode<T>,
        args_6: TNode<T>,
        args_7: TNode<T>,
        args_8: TNode<T>,
    ) -> TNode<JSAny> {
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {CallBuiltin} for example.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = JSParameterCount(4);
        let arity = Self::Int32Constant(this, argc);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        CodeAssembler_CheckedNode_Object_0::to_TNode_JSAny(&mut Self::Cast(
            this,
            Self::CallJSStubImpl(
                this,
                &callable.descriptor(),
                TNode::<Object>::new_T::<Code>(target),
                TNode::<Object>::new_T::<Context>(context),
                function,
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                arity,
                __Cr_optional_15d95::<TNode<JSDispatchHandleT>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                initializer_list::<*mut Node> {
                    __begin_: &[
                        receiver.to_Node_ptr(),
                        args.to_Node_ptr(),
                        args_6.to_Node_ptr(),
                        args_7.to_Node_ptr(),
                        args_8.to_Node_ptr(),
                    ] as *const [*mut Node; 5] as *const *mut Node,
                    __size_: 5,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Call to a C function.
    #[inline]
    pub unsafe fn CallCFunction_Node_ptr_optional_MachineType_T_T_T_T_1647<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        cargs: pair<MachineType, TNode<T>>,
        cargs_4: pair<MachineType, TNode<U>>,
        cargs_5: pair<MachineType, TNode<V>>,
        cargs_6: pair<MachineType, TNode<W>>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<T>(cargs),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<U>(cargs_4),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<V>(cargs_5),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<W>(cargs_6),
                ] as *const [pair<MachineType, *mut Node>; 4]
                    as *const pair<MachineType, *mut Node>,
                __size_: 4,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        cargs: pair<MachineType, TNode<T>>,
        cargs_4: pair<MachineType, TNode<U>>,
        cargs_5: pair<MachineType, TNode<V>>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<T>(cargs),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<U>(cargs_4),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<V>(cargs_5),
                ] as *const [pair<MachineType, *mut Node>; 3]
                    as *const pair<MachineType, *mut Node>,
                __size_: 3,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_Node_ptr_optional_MachineType_T_T_T_T_T_1647<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
    >(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        cargs: pair<MachineType, TNode<T>>,
        cargs_4: pair<MachineType, TNode<U>>,
        cargs_5: pair<MachineType, TNode<V>>,
        cargs_6: pair<MachineType, TNode<W>>,
        cargs_7: pair<MachineType, TNode<X>>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<T>(cargs),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<U>(cargs_4),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<V>(cargs_5),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<W>(cargs_6),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<X>(cargs_7),
                ] as *const [pair<MachineType, *mut Node>; 5]
                    as *const pair<MachineType, *mut Node>,
                __size_: 5,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_Node_ptr_optional_MachineType_T_1647<T: Copy>(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        cargs: pair<MachineType, TNode<T>>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<T>(cargs)]
                    as *const [pair<MachineType, *mut Node>; 1]
                    as *const pair<MachineType, *mut Node>,
                __size_: 1,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_pair_MachineType_0b8e<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        cargs: pair_MachineType_0b8e,
        cargs_4: pair<MachineType, TNode<T>>,
        cargs_5: pair<MachineType, TNode<U>>,
        cargs_6: pair<MachineType, TNode<V>>,
        cargs_7: pair<MachineType, TNode<W>>,
        cargs_8: pair<MachineType, TNode<X>>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<ExternalReference>(cargs),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<T>(cargs_4),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<U>(cargs_5),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<V>(cargs_6),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<W>(cargs_7),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<X>(cargs_8),
                ] as *const [pair<MachineType, *mut Node>; 6]
                    as *const pair<MachineType, *mut Node>,
                __size_: 6,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_Node_ptr_optional_MachineType_T_T_1647<T: Copy, U: Copy>(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        cargs: pair<MachineType, TNode<T>>,
        cargs_4: pair<MachineType, TNode<U>>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<T>(cargs),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<U>(cargs_4),
                ] as *const [pair<MachineType, *mut Node>; 2]
                    as *const pair<MachineType, *mut Node>,
                __size_: 2,
            },
        )
    }

    /// Call to a C function, while saving/restoring caller registers.
    #[inline]
    pub unsafe fn CallCFunctionWithCallerSavedRegisters_T<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        mode: SaveFPRegsMode,
        cargs: pair<MachineType, TNode<T>>,
        cargs_5: pair<MachineType, TNode<U>>,
        cargs_6: pair<MachineType, TNode<V>>,
    ) -> *mut Node {
        Self::CallCFunctionWithCallerSavedRegisters(
            this,
            function,
            return_type,
            mode,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<T>(cargs),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<U>(cargs_5),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<V>(cargs_6),
                ] as *const [pair<MachineType, *mut Node>; 3]
                    as *const pair<MachineType, *mut Node>,
                __size_: 3,
            },
        )
    }

    #[inline]
    pub unsafe fn compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__75fbf<T: Copy, U: Copy>(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<T>,
        args_6: TNode<U>,
    ) -> *mut Node {
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[args.to_Node_ptr(), args_6.to_Node_ptr()] as *const [*mut Node; 2] as *const *mut Node,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__f329f<T: Copy>(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<T>,
    ) -> *mut Node {
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[args.to_Node_ptr()] as *const [*mut Node; 1] as *const *mut Node,
                __size_: 1,
            },
        )
    }

    #[inline]
    pub unsafe fn compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__a8c6b<
        T: Copy,
        U: Copy,
        V: Copy,
    >(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<T>,
        args_6: TNode<U>,
        args_7: TNode<V>,
    ) -> *mut Node {
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[args.to_Node_ptr(), args_6.to_Node_ptr(), args_7.to_Node_ptr()] as *const [*mut Node; 3]
                    as *const *mut Node,
                __size_: 3,
            },
        )
    }

    #[inline]
    pub unsafe fn compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__44cdd<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
    >(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<T>,
        args_6: TNode<U>,
        args_7: TNode<V>,
        args_8: TNode<W>,
    ) -> *mut Node {
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[args.to_Node_ptr(), args_6.to_Node_ptr(), args_7.to_Node_ptr(), args_8.to_Node_ptr()]
                    as *const [*mut Node; 4] as *const *mut Node,
                __size_: 4,
            },
        )
    }

    #[inline]
    pub unsafe fn compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__f50dd<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
    >(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<T>,
        args_6: TNode<U>,
        args_7: TNode<V>,
        args_8: TNode<W>,
        args_9: TNode<X>,
    ) -> *mut Node {
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[
                    args.to_Node_ptr(),
                    args_6.to_Node_ptr(),
                    args_7.to_Node_ptr(),
                    args_8.to_Node_ptr(),
                    args_9.to_Node_ptr(),
                ] as *const [*mut Node; 5] as *const *mut Node,
                __size_: 5,
            },
        )
    }

    #[inline]
    pub unsafe fn CallStubR_TNode_Object<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<T>,
        args_8: TNode<U>,
        args_9: TNode<V>,
        args_10: TNode<W>,
    ) -> *mut Node {
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[
                    args.to_Node_ptr(),
                    args_6.to_Node_ptr(),
                    args_7.to_Node_ptr(),
                    args_8.to_Node_ptr(),
                    args_9.to_Node_ptr(),
                    args_10.to_Node_ptr(),
                ] as *const [*mut Node; 6] as *const *mut Node,
                __size_: 6,
            },
        )
    }

    pub unsafe fn LoadFromObject(
        this: *mut Self,
        type_: MachineType,
        object: TNode<Object>,
        offset: TNode<IntPtrT>,
    ) -> *mut Node {
        RawMachineAssembler::LoadFromObject(
            Self::raw_assembler(this),
            type_,
            object.to_Node_ptr(),
            offset.to_Node_ptr(),
        )
    }

    pub unsafe fn LoadProtectedPointerFromObject(
        this: *mut Self,
        object: TNode<Object>,
        offset: TNode<IntPtrT>,
    ) -> *mut Node {
        RawMachineAssembler::LoadProtectedPointerFromObject(
            Self::raw_assembler(this),
            object.to_Node_ptr(),
            offset.to_Node_ptr(),
        )
    }

    pub unsafe fn LoadRootMapWord(this: *mut Self, root_index: RootIndex) -> TNode<Union_Smi_Object_aab6> {
        TNode::<Union_Smi_Object_aab6>::new_T::<Object>(Self::LoadRoot(this, root_index))
    }

    /// Load a value from the root array.
    /// If map packing is enabled, LoadRoot for a root map returns the unpacked map
    /// word (i.e., the map). Use LoadRootMapWord to obtain the packed map word
    /// instead.
    pub unsafe fn LoadRoot(this: *mut Self, root_index: RootIndex) -> TNode<Object> {
        if RootsTable::IsImmortalImmovable(root_index) {
            let root = Isolate::root_handle(Self::isolate(this), root_index);
            if IsSmi_Tagged_Object(root.internal_op_deref_const_2e33d()) {
                return TNode::<Object>::new_T::<Smi>(Self::SmiConstant_Tagged_Smi(
                    this,
                    Cast_Smi_Object_Tagged(root.internal_op_deref_const_2e33d(), SourceLocation::CurrentIfDebug()),
                ));
            } else {
                return TNode::<Object>::new_T::<HeapObject>(Self::HeapConstantMaybeHole_HeapObject(
                    this,
                    internal_Cast_T_SourceLocation_520_d4b93::<Object, HeapObject>(
                        root,
                        SourceLocation::CurrentIfDebug(),
                    ),
                ));
            }
        }
        let roots_table = Self::IsolateField(this, isolate_field_id::kRootsTable);
        let offset = RootsTable::offset_of(root_index);
        Self::UncheckedCast::<Object, Object>(
            this,
            Self::LoadFullTagged_TNode_IntPtrT(
                this,
                roots_table.to_Node_ptr(),
                Self::IntPtrConstant(this, offset as isize),
            ),
        )
    }

    pub unsafe fn UnalignedLoad(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> *mut Node {
        RawMachineAssembler::UnalignedLoad(Self::raw_assembler(this), type_, base.to_Node_ptr(), offset.to_Node_ptr())
    }

    /// Store value to raw memory location.
    pub unsafe fn Store(this: *mut Self, base: *mut Node, value: *mut Node) {
        RawMachineAssembler::Store(
            Self::raw_assembler(this),
            machine_representation::kTagged,
            base,
            value,
            kFullWriteBarrier,
        );
    }

    pub unsafe fn StoreToObject(
        this: *mut Self,
        rep: MachineRepresentation,
        object: TNode<Object>,
        offset: TNode<IntPtrT>,
        value: *mut Node,
        write_barrier: StoreToObjectWriteBarrier,
    ) {
        let mut write_barrier_kind: WriteBarrierKind = 0;
        match write_barrier {
            store_to_object_write_barrier::kFull => {
                write_barrier_kind = kFullWriteBarrier;
            }
            store_to_object_write_barrier::kMap => {
                write_barrier_kind = kMapWriteBarrier;
            }
            store_to_object_write_barrier::kNone => {
                if CanBeTaggedPointer(rep) {
                    write_barrier_kind = kAssertNoWriteBarrier;
                } else {
                    write_barrier_kind = kNoWriteBarrier;
                }
            }
            _ => {}
        }
        RawMachineAssembler::StoreToObject(
            Self::raw_assembler(this),
            rep,
            object.to_Node_ptr(),
            offset.to_Node_ptr(),
            value,
            write_barrier_kind,
        );
    }

    pub unsafe fn OptimizedStoreField(
        this: *mut Self,
        rep: MachineRepresentation,
        object: TNode<HeapObject>,
        offset: i32,
        value: *mut Node,
    ) {
        RawMachineAssembler::OptimizedStoreField(
            Self::raw_assembler(this),
            rep,
            object.to_Node_ptr(),
            offset,
            value,
            kFullWriteBarrier,
        );
    }

    pub unsafe fn OptimizedStoreTrustedPointerField(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
        tag: TrustedPointerTag,
        value: *mut Node,
    ) {
        RawMachineAssembler::OptimizedStoreTrustedPointerField(
            Self::raw_assembler(this),
            object.to_Node_ptr(),
            offset,
            tag,
            value,
            kTrustedPointerWriteBarrier,
        );
    }

    pub unsafe fn OptimizedStoreTrustedPointerFieldNoWriteBarrier(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
        tag: TrustedPointerTag,
        value: *mut Node,
    ) {
        RawMachineAssembler::OptimizedStoreTrustedPointerField(
            Self::raw_assembler(this),
            object.to_Node_ptr(),
            offset,
            tag,
            value,
            kNoWriteBarrier,
        );
    }

    pub unsafe fn OptimizedStoreFieldAssertNoWriteBarrier(
        this: *mut Self,
        rep: MachineRepresentation,
        object: TNode<HeapObject>,
        offset: i32,
        value: *mut Node,
    ) {
        RawMachineAssembler::OptimizedStoreField(
            Self::raw_assembler(this),
            rep,
            object.to_Node_ptr(),
            offset,
            value,
            kAssertNoWriteBarrier,
        );
    }

    pub unsafe fn OptimizedStoreFieldUnsafeNoWriteBarrier(
        this: *mut Self,
        rep: MachineRepresentation,
        object: TNode<HeapObject>,
        offset: i32,
        value: *mut Node,
    ) {
        RawMachineAssembler::OptimizedStoreField(
            Self::raw_assembler(this),
            rep,
            object.to_Node_ptr(),
            offset,
            value,
            kNoWriteBarrier,
        );
    }

    pub unsafe fn OptimizedStoreMap(this: *mut Self, object: TNode<HeapObject>, map: TNode<Map>) {
        RawMachineAssembler::OptimizedStoreMap(
            Self::raw_assembler(this),
            object.to_Node_ptr(),
            map.to_Node_ptr(),
            kMapWriteBarrier,
        );
    }

    pub unsafe fn Store_Node_ptr(this: *mut Self, base: *mut Node, offset: *mut Node, value: *mut Node) {
        // Please use OptimizedStoreMap(base, value) instead.
        RawMachineAssembler::Store_Node_ptr(
            Self::raw_assembler(this),
            machine_representation::kTagged,
            base,
            offset,
            value,
            kFullWriteBarrier,
        );
    }

    pub unsafe fn StoreEphemeronKey(this: *mut Self, base: *mut Node, offset: *mut Node, value: *mut Node) {
        RawMachineAssembler::Store_Node_ptr(
            Self::raw_assembler(this),
            machine_representation::kTagged,
            base,
            offset,
            value,
            kEphemeronKeyWriteBarrier,
        );
    }

    pub unsafe fn StoreNoWriteBarrier(this: *mut Self, rep: MachineRepresentation, base: *mut Node, value: *mut Node) {
        RawMachineAssembler::Store(
            Self::raw_assembler(this),
            rep,
            base,
            value,
            if CanBeTaggedPointer(rep) { kAssertNoWriteBarrier } else { kNoWriteBarrier },
        );
    }

    pub unsafe fn StoreNoWriteBarrier_Node_ptr(
        this: *mut Self,
        rep: MachineRepresentation,
        base: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) {
        // Please use OptimizedStoreMap(base, value) instead.
        RawMachineAssembler::Store_Node_ptr(
            Self::raw_assembler(this),
            rep,
            base,
            offset,
            value,
            if CanBeTaggedPointer(rep) { kAssertNoWriteBarrier } else { kNoWriteBarrier },
        );
    }

    pub unsafe fn UnalignedStoreNoWriteBarrier(
        this: *mut Self,
        rep: MachineRepresentation,
        base: TNode<BytecodeArray>,
        offset: TNode<IntPtrT>,
        value: *mut Node,
    ) {
        if Self::UnalignedStoreSupported(this, rep) {
            RawMachineAssembler::Store_Node_ptr(
                Self::raw_assembler(this),
                rep,
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
                value,
                if CanBeTaggedPointer(rep) { kAssertNoWriteBarrier } else { kNoWriteBarrier },
            );
        } else {
            let base_raw = Self::BitcastTaggedToWord(this, TNode::<Object>::new_T::<BytecodeArray>(base)).to_Node_ptr();
            RawMachineAssembler::UnalignedStore_Node_ptr(
                Self::raw_assembler(this),
                rep,
                base_raw,
                offset.to_Node_ptr(),
                value,
            );
        }
    }

    pub unsafe fn UnsafeStoreNoWriteBarrier(
        this: *mut Self,
        rep: MachineRepresentation,
        base: *mut Node,
        value: *mut Node,
    ) {
        RawMachineAssembler::Store(Self::raw_assembler(this), rep, base, value, kNoWriteBarrier);
    }

    pub unsafe fn UnsafeStoreNoWriteBarrier_Node_ptr(
        this: *mut Self,
        rep: MachineRepresentation,
        base: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) {
        // Please use OptimizedStoreMap(base, value) instead.
        RawMachineAssembler::Store_Node_ptr(Self::raw_assembler(this), rep, base, offset, value, kNoWriteBarrier);
    }

    /// Stores uncompressed tagged value to (most likely off JS heap) memory
    /// location without write barrier.
    pub unsafe fn StoreFullTaggedNoWriteBarrier(this: *mut Self, base: TNode<RawPtrT>, tagged_value: TNode<Object>) {
        Self::StoreNoWriteBarrier(
            this,
            MachineType::PointerRepresentation(),
            base.to_Node_ptr(),
            Self::BitcastTaggedToWord(this, tagged_value).to_Node_ptr(),
        );
    }

    pub unsafe fn StoreFullTaggedNoWriteBarrier_TNode_IntPtrT(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<IntPtrT>,
        tagged_value: TNode<Object>,
    ) {
        // Please use OptimizedStoreMap(base, tagged_value) instead.
        Self::StoreNoWriteBarrier_Node_ptr(
            this,
            MachineType::PointerRepresentation(),
            base.to_Node_ptr(),
            offset.to_Node_ptr(),
            Self::BitcastTaggedToWord(this, tagged_value).to_Node_ptr(),
        );
    }

    pub unsafe fn AtomicStore(
        this: *mut Self,
        rep: MachineRepresentation,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
        value: TNode<Word32T>,
    ) {
        RawMachineAssembler::AtomicStore(
            Self::raw_assembler(this),
            AtomicStoreParameters::new(rep, kNoWriteBarrier, order, memory_access_kind::kNormal),
            base.to_Node_ptr(),
            offset.to_Node_ptr(),
            value.to_Node_ptr(),
        );
    }

    /// {value_high} is used for 64-bit stores on 32-bit platforms, must be
    /// nullptr in other cases.
    pub unsafe fn AtomicStore64(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) {
        RawMachineAssembler::AtomicStore64(
            Self::raw_assembler(this),
            AtomicStoreParameters::new(
                machine_representation::kWord64,
                kNoWriteBarrier,
                order,
                memory_access_kind::kNormal,
            ),
            base.to_Node_ptr(),
            offset.to_Node_ptr(),
            value.to_Node_ptr(),
            value_high.to_Node_ptr(),
        );
    }

    pub unsafe fn AtomicAdd(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::AtomicAdd(
                Self::raw_assembler(this),
                type_,
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn AtomicSub(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::AtomicSub(
                Self::raw_assembler(this),
                type_,
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn AtomicAnd(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::AtomicAnd(
                Self::raw_assembler(this),
                type_,
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn AtomicOr(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::AtomicOr(
                Self::raw_assembler(this),
                type_,
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn AtomicXor(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::AtomicXor(
                Self::raw_assembler(this),
                type_,
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
            ),
        )
    }

    /// Exchange value at raw memory location
    pub unsafe fn AtomicExchange(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::AtomicExchange(
                Self::raw_assembler(this),
                type_,
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
            ),
        )
    }

    /// Compare and Exchange value at raw memory location
    pub unsafe fn AtomicCompareExchange(
        this: *mut Self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
        old_value: TNode<Word32T>,
        new_value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::UncheckedCast_Node_ptr::<Word32T>(
            this,
            RawMachineAssembler::AtomicCompareExchange(
                Self::raw_assembler(this),
                type_,
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
                old_value.to_Node_ptr(),
                new_value.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn MemoryBarrier(this: *mut Self, order: AtomicMemoryOrder) {
        RawMachineAssembler::MemoryBarrier(Self::raw_assembler(this), order);
    }

    /// Store a value to the root array.
    pub unsafe fn StoreRoot(this: *mut Self, root_index: RootIndex, value: TNode<Object>) {
        let roots_table = Self::IsolateField(this, isolate_field_id::kRootsTable);
        let offset = RootsTable::offset_of(root_index);
        Self::StoreFullTaggedNoWriteBarrier_TNode_IntPtrT(
            this,
            TNode::<RawPtrT>::new_T::<ExternalReference>(roots_table),
            Self::IntPtrConstant(this, offset as isize),
            value,
        );
    }

    /// No-op that guarantees that the value is kept alive till this point even
    /// if GC happens.
    pub unsafe fn Retain(this: *mut Self, value: TNode<Object>) {
        RawMachineAssembler::Retain(Self::raw_assembler(this), value.to_Node_ptr());
    }

    pub unsafe fn Projection_i32(this: *mut Self, index: i32, value: *mut Node) -> *mut Node {
        RawMachineAssembler::Projection(Self::raw_assembler(this), index, value)
    }

    /// Optimized memory operations that map to Turbofan simplified nodes.
    pub unsafe fn OptimizedAllocate(
        this: *mut Self,
        size: TNode<IntPtrT>,
        allocation: AllocationType,
    ) -> TNode<HeapObject> {
        Self::UncheckedCast_Node_ptr::<HeapObject>(
            this,
            RawMachineAssembler::OptimizedAllocate(Self::raw_assembler(this), size.to_Node_ptr(), allocation),
        )
    }

    pub unsafe fn HandleException(this: *mut Self, node: *mut Node) {
        if vector_a344::empty(&raw const (*(*this).state_).exception_handler_labels_) {
            return;
        }
        let label = *vector_a344::back(&raw mut (*(*this).state_).exception_handler_labels_);
        if Operator::HasProperty(Node::op(node), Operator::kNoThrow) {
            return;
        }
        rt::local!(success, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(success, this, CodeAssemblerLabel::kNonDeferred);
        let _success = rt::guard(success);
        rt::local!(exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(exception, this, CodeAssemblerLabel::kDeferred);
        let _exception = rt::guard(exception);
        CodeAssemblerLabel::MergeVariables(success);
        CodeAssemblerLabel::MergeVariables(exception);
        RawMachineAssembler::Continuations(Self::raw_assembler(this), node, (*success).label_, (*exception).label_);
        Self::Bind(this, exception);
        let op = CommonOperatorBuilder::IfException(RawMachineAssembler::common(Self::raw_assembler(this)));
        let exception_value = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            Self::raw_assembler(this),
            op,
            node,
            node,
        );
        CodeAssemblerExceptionHandlerLabel::AddInputs(
            label,
            CodeAssembler_CheckedNode_Object_0::to_TNode_JSAny(&mut Self::Cast(
                this,
                exception_value,
                rt::EMPTY.as_ptr(),
            )),
        );
        Self::Goto(
            this,
            CodeAssemblerParameterizedLabelBase::plain_label(label as *mut CodeAssemblerParameterizedLabelBase),
        );
        Self::Bind(this, success);
        RawMachineAssembler::AddNode_Operator_ptr_Node_ptr_1166(
            Self::raw_assembler(this),
            CommonOperatorBuilder::IfSuccess(RawMachineAssembler::common(Self::raw_assembler(this))),
            node,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeArray<const kMaxSize: usize> {
    pub arr_: [*mut Node; kMaxSize],
    pub ptr_: *mut *mut Node,
}

impl<const kMaxSize: usize> NodeArray<kMaxSize> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).ptr_ = &raw mut (*this).arr_ as *mut *mut Node; }

    #[inline]
    pub unsafe fn Add(this: *mut Self, node: *mut Node) {
        let v_1 = (*this).ptr_;
        (*this).ptr_ = v_1.add(1);
        *v_1 = node;
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const *mut Node { &raw const (*this).arr_ as *const *mut Node }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        rt::ptr_diff((*this).ptr_, &raw const (*this).arr_ as *const *mut Node) as i32
    }
}

impl CodeAssembler {
    pub unsafe fn CallRuntimeImpl(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: initializer_list<TNode<Object>>,
    ) -> *mut Node {
        let result_size = (*Runtime::FunctionForId(function)).result_size as i32;
        let switch_to_the_central_stack = (*(*this).state_).kind_ == code_kind::WASM_FUNCTION
            || (*(*this).state_).kind_ == code_kind::WASM_TO_JS_FUNCTION
            || (*(*this).state_).kind_ == code_kind::JS_TO_WASM_FUNCTION
            || (*(*this).state_).builtin_ == builtin::JSToWasmWrapper
            || (*(*this).state_).builtin_ == builtin::JSToWasmHandleReturns
            || (*(*this).state_).builtin_ == builtin::WasmToJsWrapperCSA
            || BuiltinLookup::IsWasmBuiltinId((*(*this).state_).builtin_);
        let centry = Builtins::RuntimeCEntry(result_size, switch_to_the_central_stack);
        let centry_code = Self::HeapConstantNoHole::<Code>(
            this,
            Builtins::code_handle(Isolate::builtins(Self::isolate(this)), centry),
        );
        let argc = args.size() as i32;
        let call_descriptor = Linkage::GetRuntimeCallDescriptor(
            Self::zone(this),
            function,
            argc,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            Flags::<u32, u32>::base_new_T_a7beb(if Runtime::MayAllocate(function) {
                CallDescriptor::kNoFlags
            } else {
                CallDescriptor::kNoAllocate
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let ref_ = Self::ExternalConstant(this, ExternalReference::Create(function));
        let arity = Self::Int32Constant(this, argc);
        rt::local!(inputs, NodeArray<11>);
        NodeArray::<11>::ctor(inputs);
        NodeArray::<11>::Add(inputs, centry_code.to_Node_ptr());
        for arg in rt::each(args.begin(), args.end()) {
            NodeArray::<11>::Add(inputs, (*arg).to_Node_ptr());
        }
        NodeArray::<11>::Add(inputs, ref_.to_Node_ptr());
        NodeArray::<11>::Add(inputs, arity.to_Node_ptr());
        NodeArray::<11>::Add(inputs, context.to_Node_ptr());
        Self::CallPrologue(this);
        let return_value = RawMachineAssembler::CallN(
            Self::raw_assembler(this),
            call_descriptor,
            NodeArray::<11>::size(inputs),
            NodeArray::<11>::data(inputs),
        );
        Self::HandleException(this, return_value);
        Self::CallEpilogue(this);
        return_value
    }

    pub unsafe fn builtin(this: *mut Self) -> Builtin { (*Self::state(this)).builtin_ }

    pub unsafe fn SwitchToTheCentralStack(this: *mut Self) -> TNode<RawPtrT> {
        let do_switch = Self::ExternalConstant(this, ExternalReference::wasm_switch_to_the_central_stack_for_js());
        let central_stack_sp =
            TNode::<RawPtrT>::UncheckedCast(Self::CallCFunction_Node_ptr_optional_MachineType_T_T_1647::<
                ExternalReference,
                RawPtrT,
            >(
                this,
                do_switch.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Pointer()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(
                    MachineType::Pointer(),
                    Self::ExternalConstant(this, ExternalReference::isolate_address()),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(
                    MachineType::Pointer(),
                    Self::LoadFramePointer(this),
                ),
            ));
        let old_sp = Self::LoadStackPointer(this);
        Self::SetStackPointer(this, central_stack_sp);
        old_sp
    }

    /// Switch the SP back to the secondary stack after switching to the central
    /// stack.
    pub unsafe fn SwitchFromTheCentralStack(this: *mut Self, old_sp: TNode<RawPtrT>) {
        let do_switch = Self::ExternalConstant(this, ExternalReference::wasm_switch_from_the_central_stack_for_js());
        rt::local!(skip, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(skip, this, CodeAssemblerLabel::kNonDeferred);
        let _skip = rt::guard(skip);
        Self::GotoIf(
            this,
            TNode::<IntegralT>::new_T::<BoolT>(Self::IntPtrEqual(
                this,
                TNode::<WordT>::new_T::<RawPtrT>(old_sp),
                TNode::<WordT>::new_T::<UintPtrT>(Self::UintPtrConstant(this, 0)),
            )),
            skip,
            goto_hint::kNone,
        );
        Self::CallCFunction_Node_ptr_optional_MachineType_T_1647::<ExternalReference>(
            this,
            do_switch.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Pointer()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(
                MachineType::Pointer(),
                Self::ExternalConstant(this, ExternalReference::isolate_address()),
            ),
        );
        Self::SetStackPointer(this, old_sp);
        Self::Goto(this, skip);
        Self::Bind(this, skip);
    }

    /// If the current code is running on a secondary stack, move the stack pointer
    /// to the central stack (but not the frame pointer) and adjust the stack
    /// limit. Returns the old stack pointer, or nullptr if no switch was
    /// performed.
    pub unsafe fn SwitchToTheCentralStackIfNeeded(this: *mut Self) -> TNode<RawPtrT> {
        rt::local!(old_sp, TypedCodeAssemblerVariable<RawPtrT>);
        TypedCodeAssemblerVariable::<RawPtrT>::ctor_T::<{ PhiMachineRepresentationOf_RawPtrT }>(
            old_sp,
            Self::PointerConstant(this, std::ptr::null_mut::<rt::c_void>()),
            this,
        );
        let _old_sp = rt::guard(old_sp);
        rt::local!(no_switch, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(no_switch, this, CodeAssemblerLabel::kNonDeferred);
        let _no_switch = rt::guard(no_switch);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, this, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end); // -> return value of the call (kTaggedPointer)
        let is_on_central_stack_flag = Self::LoadUint8FromRootRegister(
            this,
            Self::IntPtrConstant(this, IsolateData::is_on_central_stack_flag_offset() as isize),
        );
        Self::GotoIf(this, TNode::<IntegralT>::new_T::<Uint8T>(is_on_central_stack_flag), no_switch, goto_hint::kNone);
        TypedCodeAssemblerVariable::<RawPtrT>::op_assign(old_sp, Self::SwitchToTheCentralStack(this));
        Self::Goto(this, no_switch);
        Self::Bind(this, no_switch);
        TypedCodeAssemblerVariable::<RawPtrT>::value(old_sp)
    }

    pub unsafe fn TailCallRuntimeImpl(
        this: *mut Self,
        function: Runtime_FunctionId,
        arity: TNode<Int32T>,
        context: TNode<Object>,
        args: initializer_list<TNode<Object>>,
    ) {
        let result_size = (*Runtime::FunctionForId(function)).result_size as i32;
        let switch_to_the_central_stack = (*(*this).state_).kind_ == code_kind::WASM_FUNCTION
            || (*(*this).state_).kind_ == code_kind::WASM_TO_JS_FUNCTION
            || (*(*this).state_).kind_ == code_kind::JS_TO_WASM_FUNCTION
            || (*(*this).state_).builtin_ == builtin::JSToWasmWrapper
            || (*(*this).state_).builtin_ == builtin::JSToWasmHandleReturns
            || (*(*this).state_).builtin_ == builtin::WasmToJsWrapperCSA
            || BuiltinLookup::IsWasmBuiltinId((*(*this).state_).builtin_);
        let centry = Builtins::RuntimeCEntry(result_size, switch_to_the_central_stack);
        let centry_code = Self::HeapConstantNoHole::<Code>(
            this,
            Builtins::code_handle(Isolate::builtins(Self::isolate(this)), centry),
        );
        let argc = args.size() as i32;
        let call_descriptor = Linkage::GetRuntimeCallDescriptor(
            Self::zone(this),
            function,
            argc,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let ref_ = Self::ExternalConstant(this, ExternalReference::Create(function));
        rt::local!(inputs, NodeArray<10>);
        NodeArray::<10>::ctor(inputs);
        NodeArray::<10>::Add(inputs, centry_code.to_Node_ptr());
        for arg in rt::each(args.begin(), args.end()) {
            NodeArray::<10>::Add(inputs, (*arg).to_Node_ptr());
        }
        NodeArray::<10>::Add(inputs, ref_.to_Node_ptr());
        NodeArray::<10>::Add(inputs, arity.to_Node_ptr());
        NodeArray::<10>::Add(inputs, context.to_Node_ptr());
        RawMachineAssembler::TailCallN(
            Self::raw_assembler(this),
            call_descriptor,
            NodeArray::<10>::size(inputs),
            NodeArray::<10>::data(inputs),
        );
    }

    /// LINT.IfChange
    pub unsafe fn CallStubN(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        // implicit nodes are target and optionally context.
        let implicit_nodes: i32 = if (*descriptor).HasContextParameter() { 2 } else { 1 };
        let argc = input_count.wrapping_sub(implicit_nodes);
        // Extra arguments not mentioned in the descriptor are passed on the stack.
        let stack_parameter_count = argc.wrapping_sub((*descriptor).GetRegisterParameterCount());
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            descriptor,
            stack_parameter_count,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            call_mode,
        );
        Self::CallPrologue(this);
        let return_value = RawMachineAssembler::CallN(Self::raw_assembler(this), call_descriptor, input_count, inputs);
        Self::HandleException(this, return_value);
        Self::CallEpilogue(this);
        return_value
    }

    // LINT.ThenChange(/src/codegen/turboshaft-builtins-assembler-inl.h)

    pub unsafe fn TailCallStubImpl(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: initializer_list<*mut Node>,
    ) {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            descriptor,
            (*descriptor).GetStackParameterCount(),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        rt::local!(inputs, NodeArray<13>);
        NodeArray::<13>::ctor(inputs);
        NodeArray::<13>::Add(inputs, target.to_Node_ptr());
        for arg in rt::values(args.begin(), args.end()) {
            NodeArray::<13>::Add(inputs, arg);
        }
        if (*descriptor).HasContextParameter() {
            NodeArray::<13>::Add(inputs, context.to_Node_ptr());
        }
        RawMachineAssembler::TailCallN(
            Self::raw_assembler(this),
            call_descriptor,
            NodeArray::<13>::size(inputs),
            NodeArray::<13>::data(inputs),
        );
    }

    pub unsafe fn CallStubRImpl(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: initializer_list<*mut Node>,
    ) -> *mut Node {
        rt::local!(inputs, NodeArray<12>);
        NodeArray::<12>::ctor(inputs);
        NodeArray::<12>::Add(inputs, target.to_Node_ptr());
        for arg in rt::values(args.begin(), args.end()) {
            NodeArray::<12>::Add(inputs, arg);
        }
        if (*descriptor).HasContextParameter() {
            NodeArray::<12>::Add(inputs, context.to_Node_ptr());
        }
        Self::CallStubN(this, call_mode, descriptor, NodeArray::<12>::size(inputs), NodeArray::<12>::data(inputs))
    }

    /// LINT.IfChange
    pub unsafe fn CallJSStubImpl(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        function: TNode<Object>,
        mut new_target: __Cr_optional_15d95<TNode<Object>>,
        arity: TNode<Int32T>,
        mut dispatch_handle: __Cr_optional_15d95<TNode<JSDispatchHandleT>>,
        args: initializer_list<*mut Node>,
    ) -> *mut Node {
        rt::local!(inputs, NodeArray<16>);
        NodeArray::<16>::ctor(inputs);
        NodeArray::<16>::Add(inputs, target.to_Node_ptr());
        NodeArray::<16>::Add(inputs, function.to_Node_ptr());
        if new_target.__Cr_to_bool_const_b2e93() {
            NodeArray::<16>::Add(
                inputs,
                (*__Cr_optional_15d95::<TNode<Object>>::__Cr_op_deref_67575(&raw mut new_target)).to_Node_ptr(),
            );
        }
        NodeArray::<16>::Add(inputs, arity.to_Node_ptr());
        if dispatch_handle.__Cr_to_bool_const_b2e93() {
            NodeArray::<16>::Add(
                inputs,
                (*__Cr_optional_15d95::<TNode<JSDispatchHandleT>>::__Cr_op_deref_67575(&raw mut dispatch_handle))
                    .to_Node_ptr(),
            );
        }
        for arg in rt::values(args.begin(), args.end()) {
            NodeArray::<16>::Add(inputs, arg);
        }
        // Context argument is implicit so isn't counted.
        if (*descriptor).HasContextParameter() {
            NodeArray::<16>::Add(inputs, context.to_Node_ptr());
        }
        Self::CallStubN(
            this,
            stub_call_mode::kCallCodeObject,
            descriptor,
            NodeArray::<16>::size(inputs),
            NodeArray::<16>::data(inputs),
        )
    }

    // LINT.ThenChange(/src/codegen/turboshaft-builtins-assembler-inl.h)

    pub unsafe fn TailCallStubThenBytecodeDispatchImpl(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: *mut Node,
        context: *mut Node,
        args: initializer_list<*mut Node>,
    ) {
        let argc = args.size() as i32;
        // Extra arguments not mentioned in the descriptor are passed on the stack.
        let stack_parameter_count = argc.wrapping_sub((*descriptor).GetRegisterParameterCount());
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            descriptor,
            stack_parameter_count,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        rt::local!(inputs, NodeArray<8>);
        NodeArray::<8>::ctor(inputs);
        NodeArray::<8>::Add(inputs, target);
        for arg in rt::values(args.begin(), args.end()) {
            NodeArray::<8>::Add(inputs, arg);
        }
        NodeArray::<8>::Add(inputs, context);
        RawMachineAssembler::TailCallN(
            Self::raw_assembler(this),
            call_descriptor,
            NodeArray::<8>::size(inputs),
            NodeArray::<8>::data(inputs),
        );
    }

    pub unsafe fn TailCallBytecodeDispatch_TNode_Object_bab4(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<RawPtrT>,
        args: TNode<Object>,
        args_4: TNode<IntPtrT>,
        args_5: TNode<BytecodeArray>,
        args_6: TNode<ExternalReference>,
    ) {
        let call_descriptor = Linkage::GetBytecodeDispatchCallDescriptor(
            Self::zone(this),
            descriptor,
            (*descriptor).GetStackParameterCount(),
        );
        let mut nodes: [*mut Node; 5] = [
            target.to_Node_ptr(),
            args.to_Node_ptr(),
            args_4.to_Node_ptr(),
            args_5.to_Node_ptr(),
            args_6.to_Node_ptr(),
        ];
        let _cmp = CmpEQImpl_i32_usize((*descriptor).GetParameterCount().wrapping_add(1), rt::len(&raw const nodes));
        rt::check!(_cmp, V8_Fatal, c"descriptor.GetParameterCount() + 1 == (sizeof(ArraySizeHelper(nodes)))");
        RawMachineAssembler::TailCallN(
            Self::raw_assembler(this),
            call_descriptor,
            rt::len(&raw const nodes) as i32,
            &raw mut nodes as *const *mut Node,
        );
    }

    /// Tailcalls to the given code object with JSCall linkage. The JS arguments
    /// (including receiver) are supposed to be already on the stack.
    /// This is a building block for implementing trampoline stubs that are
    /// installed instead of code objects with JSCall linkage.
    /// Note that no arguments adaption is going on here - all the JavaScript
    /// arguments are left on the stack unmodified. Therefore, this tail call can
    /// only be used after arguments adaptation has been performed already.
    pub unsafe fn TailCallJSCode(
        this: *mut Self,
        code: TNode<Code>,
        context: TNode<Context>,
        function: TNode<JSFunction>,
        new_target: TNode<Object>,
        arg_count: TNode<Int32T>,
        dispatch_handle: TNode<JSDispatchHandleT>,
    ) {
        let descriptor = JSTrampolineDescriptor::new();
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            &raw const descriptor.base.base.base,
            StaticCallInterfaceDescriptor::<JSTrampolineDescriptor>::internal_GetStackParameterCount_81971(),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kFixedTargetRegister),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        let mut nodes: [*mut Node; 6] = [
            code.to_Node_ptr(),
            function.to_Node_ptr(),
            new_target.to_Node_ptr(),
            arg_count.to_Node_ptr(),
            dispatch_handle.to_Node_ptr(),
            context.to_Node_ptr(),
        ];
        // + 2 for code and context.
        let _cmp = CmpEQImpl_i32_usize(
            StaticCallInterfaceDescriptor::<JSTrampolineDescriptor>::internal_GetParameterCount_fff8b::<
                { JSTrampolineDescriptor::kParameterCount },
            >()
            .wrapping_add(2),
            rt::len(&raw const nodes),
        );
        rt::check!(_cmp, V8_Fatal, c"descriptor.GetParameterCount() + 2 == (sizeof(ArraySizeHelper(nodes)))");
        RawMachineAssembler::TailCallN(
            Self::raw_assembler(this),
            call_descriptor,
            rt::len(&raw const nodes) as i32,
            &raw mut nodes as *const *mut Node,
        );
    }

    pub unsafe fn CallCFunctionN(
        this: *mut Self,
        signature: *mut Signature<MachineType>,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        let call_descriptor = Linkage::GetSimplifiedCDescriptor(
            Self::zone(this),
            signature,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
        );
        RawMachineAssembler::CallN(Self::raw_assembler(this), call_descriptor, input_count, inputs)
    }

    pub unsafe fn CallCFunction_initializer_list_pair_MachineType_Node_ptr(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        args: initializer_list_pair_MachineType_Node_ptr,
    ) -> *mut Node {
        RawMachineAssembler::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            Self::raw_assembler(this),
            function,
            return_type,
            args,
        )
    }

    pub unsafe fn CallCFunctionWithoutFunctionDescriptor(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        args: initializer_list_pair_MachineType_Node_ptr,
    ) -> *mut Node {
        RawMachineAssembler::CallCFunctionWithoutFunctionDescriptor(
            Self::raw_assembler(this),
            function,
            return_type,
            args,
        )
    }

    pub unsafe fn CallCFunctionWithCallerSavedRegisters(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        mode: SaveFPRegsMode,
        args: initializer_list_pair_MachineType_Node_ptr,
    ) -> *mut Node {
        RawMachineAssembler::CallCFunctionWithCallerSavedRegisters(
            Self::raw_assembler(this),
            function,
            return_type,
            mode,
            args,
        )
    }

    pub unsafe fn Goto(this: *mut Self, label: *mut CodeAssemblerLabel) {
        CodeAssemblerLabel::MergeVariables(label);
        RawMachineAssembler::Goto(Self::raw_assembler(this), (*label).label_);
    }

    pub unsafe fn GotoIf(
        this: *mut Self,
        condition: TNode<IntegralT>,
        true_label: *mut CodeAssemblerLabel,
        goto_hint: GotoHint,
    ) {
        rt::local!(false_label, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(false_label, this, CodeAssemblerLabel::kNonDeferred);
        let _false_label = rt::guard(false_label);
        let mut branch_hint = branch_hint::kNone;
        if goto_hint == goto_hint::kLabel {
            branch_hint = branch_hint::kTrue;
        } else if goto_hint == goto_hint::kFallthrough {
            branch_hint = branch_hint::kFalse;
        }
        Self::Branch_TNode_IntegralT(this, condition, true_label, false_label, branch_hint);
        Self::Bind(this, false_label);
    }

    pub unsafe fn GotoIfNot(
        this: *mut Self,
        condition: TNode<IntegralT>,
        false_label: *mut CodeAssemblerLabel,
        goto_hint: GotoHint,
    ) {
        rt::local!(true_label, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(true_label, this, CodeAssemblerLabel::kNonDeferred);
        let _true_label = rt::guard(true_label);
        let mut branch_hint = branch_hint::kNone;
        if goto_hint == goto_hint::kLabel {
            branch_hint = branch_hint::kFalse;
        } else if goto_hint == goto_hint::kFallthrough {
            branch_hint = branch_hint::kTrue;
        }
        Self::Branch_TNode_IntegralT(this, condition, true_label, false_label, branch_hint);
        Self::Bind(this, true_label);
    }

    pub unsafe fn Branch_TNode_IntegralT(
        this: *mut Self,
        condition: TNode<IntegralT>,
        true_label: *mut CodeAssemblerLabel,
        false_label: *mut CodeAssemblerLabel,
        branch_hint: BranchHint,
    ) {
        let mut constant: i32 = 0;
        if Self::TryToInt32Constant(this, condition, &raw mut constant) {
            if (CodeAssemblerLabel::is_used(true_label) || CodeAssemblerLabel::is_bound(true_label))
                && (CodeAssemblerLabel::is_used(false_label) || CodeAssemblerLabel::is_bound(false_label))
            {
                Self::Goto(this, if constant != 0 { true_label } else { false_label });
                return;
            }
        }
        CodeAssemblerLabel::MergeVariables(true_label);
        CodeAssemblerLabel::MergeVariables(false_label);
        RawMachineAssembler::Branch(
            Self::raw_assembler(this),
            condition.to_Node_ptr(),
            (*true_label).label_,
            (*false_label).label_,
            branch_hint,
        );
    }

    pub unsafe fn Branch(
        this: *mut Self,
        condition: TNode<BoolT>,
        true_body: *const __Cr_function_fn_d0930,
        false_body: *const __Cr_function_fn_d0930,
    ) {
        let mut constant: i32 = 0;
        if Self::TryToInt32Constant(this, TNode::<IntegralT>::new_T::<BoolT>(condition), &raw mut constant) {
            if constant != 0 {
                __Cr_function_fn_d0930::call(true_body);
            } else {
                __Cr_function_fn_d0930::call(false_body);
            }
            return;
        }
        rt::local!(vtrue, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(vtrue, this, CodeAssemblerLabel::kNonDeferred);
        let _vtrue = rt::guard(vtrue);
        rt::local!(vfalse, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(vfalse, this, CodeAssemblerLabel::kNonDeferred);
        let _vfalse = rt::guard(vfalse);
        Self::Branch_TNode_IntegralT(
            this,
            TNode::<IntegralT>::new_T::<BoolT>(condition),
            vtrue,
            vfalse,
            branch_hint::kNone,
        );
        Self::Bind(this, vtrue);
        __Cr_function_fn_d0930::call(true_body);
        Self::Bind(this, vfalse);
        __Cr_function_fn_d0930::call(false_body);
    }

    pub unsafe fn Branch_TNode_BoolT_CodeAssemblerLabel_ptr_function_fn_(
        this: *mut Self,
        condition: TNode<BoolT>,
        true_label: *mut CodeAssemblerLabel,
        false_body: *const __Cr_function_fn_d0930,
    ) {
        let mut constant: i32 = 0;
        if Self::TryToInt32Constant(this, TNode::<IntegralT>::new_T::<BoolT>(condition), &raw mut constant) {
            if constant != 0 {
                Self::Goto(this, true_label);
            } else {
                __Cr_function_fn_d0930::call(false_body);
            }
            return;
        }
        rt::local!(vfalse, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(vfalse, this, CodeAssemblerLabel::kNonDeferred);
        let _vfalse = rt::guard(vfalse);
        Self::Branch_TNode_IntegralT(
            this,
            TNode::<IntegralT>::new_T::<BoolT>(condition),
            true_label,
            vfalse,
            branch_hint::kNone,
        );
        Self::Bind(this, vfalse);
        __Cr_function_fn_d0930::call(false_body);
    }

    pub unsafe fn Branch_TNode_BoolT_function_fn_ref_CodeAssemblerLabel_(
        this: *mut Self,
        condition: TNode<BoolT>,
        true_body: *const __Cr_function_fn_d0930,
        false_label: *mut CodeAssemblerLabel,
    ) {
        let mut constant: i32 = 0;
        if Self::TryToInt32Constant(this, TNode::<IntegralT>::new_T::<BoolT>(condition), &raw mut constant) {
            if constant != 0 {
                __Cr_function_fn_d0930::call(true_body);
            } else {
                Self::Goto(this, false_label);
            }
            return;
        }
        rt::local!(vtrue, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(vtrue, this, CodeAssemblerLabel::kNonDeferred);
        let _vtrue = rt::guard(vtrue);
        Self::Branch_TNode_IntegralT(
            this,
            TNode::<IntegralT>::new_T::<BoolT>(condition),
            vtrue,
            false_label,
            branch_hint::kNone,
        );
        Self::Bind(this, vtrue);
        __Cr_function_fn_d0930::call(true_body);
    }

    pub unsafe fn Switch(
        this: *mut Self,
        index: *mut Node,
        default_label: *mut CodeAssemblerLabel,
        case_values: *const i32,
        case_labels: *mut *mut CodeAssemblerLabel,
        case_count: usize,
    ) {
        let labels = Zone::AllocateArray::<*mut RawMachineLabel>(Self::zone(this), case_count);
        for i in 0..case_count {
            *labels.add(i) = (**case_labels.add(i)).label_;
            CodeAssemblerLabel::MergeVariables(*case_labels.add(i));
        }
        CodeAssemblerLabel::MergeVariables(default_label);
        RawMachineAssembler::Switch(
            Self::raw_assembler(this),
            index,
            (*default_label).label_,
            case_values,
            labels,
            case_count,
        );
    }

    pub unsafe fn Switch_InstanceType(
        this: *mut Self,
        index: *mut Node,
        default_label: *mut CodeAssemblerLabel,
        cases: *const initializer_list_a159,
    ) {
        let case_count = (*cases).size();
        let labels = Zone::AllocateArray::<*mut RawMachineLabel>(Self::zone(this), case_count);
        let mut i: usize = 0;
        rt::local!(case_values, SmallVector_i32_8);
        SmallVector_i32_8::ctor_usize_T::<{ base_kInlineSize_ff5f3 }>(
            case_values,
            case_count,
            rt::zeroed!(allocator<i32>),
        );
        let _case_values = rt::guard(case_values);
        for at_1 in rt::each((*cases).begin(), (*cases).end()) {
            let mut parts = *at_1;
            let value = __Cr_get_T_610_8d36b::<InstanceType, *mut CodeAssemblerLabel>(&raw mut parts);
            let label = __Cr_get_T_610_04e97::<InstanceType, *mut CodeAssemblerLabel>(&raw mut parts);
            *labels.add(i) = (**label).label_;
            CodeAssemblerLabel::MergeVariables(*label);
            *SmallVector_i32_8::op_index(case_values, i) = *value as i32;
            i = i.wrapping_add(1);
        }
        CodeAssemblerLabel::MergeVariables(default_label);
        RawMachineAssembler::Switch(
            Self::raw_assembler(this),
            index,
            (*default_label).label_,
            SmallVector_i32_8::data(case_values),
            labels,
            case_count,
        );
    }

    pub unsafe fn UnalignedLoadSupported(this: *const Self, rep: MachineRepresentation) -> bool {
        MachineOperatorBuilder::UnalignedLoadSupported(RawMachineAssembler::machine(Self::raw_assembler(this)), rep)
    }

    pub unsafe fn UnalignedStoreSupported(this: *const Self, rep: MachineRepresentation) -> bool {
        MachineOperatorBuilder::UnalignedStoreSupported(RawMachineAssembler::machine(Self::raw_assembler(this)), rep)
    }

    /// RawMachineAssembler delegate helpers:
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { RawMachineAssembler::isolate(Self::raw_assembler(this)) }

    /// Helpers which delegate to RawMachineAssembler.
    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory(Self::isolate(this)) }

    pub unsafe fn zone(this: *const Self) -> *mut Zone { RawMachineAssembler::zone(Self::raw_assembler(this)) }

    pub unsafe fn IsExceptionHandlerActive(this: *const Self) -> bool {
        !vector_a344::empty(&raw const (*(*this).state_).exception_handler_labels_)
    }

    pub unsafe fn raw_assembler(this: *const Self) -> *mut RawMachineAssembler {
        (*(*this).state_).raw_assembler_.get()
    }

    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*(*this).state_).jsgraph_ }
}

/// The core implementation of Variable is stored through an indirection so
/// that it can outlive the often block-scoped Variable declarations. This is
/// needed to ensure that variable binding and merging through phis can
/// properly be verified.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerVariable_Impl {
    pub value_: *mut Node,
    pub rep_: MachineRepresentation,
    pub var_id_: u32,
}

impl CodeAssemblerVariable_Impl {
    #[inline]
    pub unsafe fn new(rep: MachineRepresentation, id: u32) -> Self {
        Self { value_: std::ptr::null_mut::<Node>(), rep_: rep, var_id_: id }
    }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.var_id_ < other.var_id_ }
}

impl CodeAssemblerVariable_ImplComparator {
    pub unsafe fn call(
        this: *const Self,
        a: *const CodeAssemblerVariable_Impl,
        b: *const CodeAssemblerVariable_Impl,
    ) -> bool {
        (*a).op_lt(*b)
    }
}

impl CodeAssemblerVariable {
    pub unsafe fn ctor(this: *mut Self, assembler: *mut CodeAssembler, rep: MachineRepresentation) {
        (*this).impl_ = Zone::internal_New_T_102_41a51::<CodeAssemblerVariable_Impl>(
            CodeAssembler::zone(assembler),
            CodeAssemblerVariable_Impl::new(rep, CodeAssemblerState::NextVariableId(CodeAssembler::state(assembler))),
        );
        (*this).state_ = CodeAssembler::state(assembler);
        set_Impl_ptr_7e4c::insert_Impl_ptr_ref(&raw mut (*(*this).state_).variables_.base, &raw const (*this).impl_);
    }

    pub unsafe fn ctor_Node_ptr(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        rep: MachineRepresentation,
        initial_value: *mut Node,
    ) {
        Self::ctor(this, assembler, rep);
        Self::Bind(this, initial_value);
    }

    pub unsafe fn dtor(this: *mut Self) {
        set_Impl_ptr_7e4c::erase_Impl_ptr_ref(&raw mut (*(*this).state_).variables_.base, &raw const (*this).impl_);
    }

    pub unsafe fn Bind(this: *mut Self, value: *mut Node) { (*(*this).impl_).value_ = value; }

    pub unsafe fn value(this: *const Self) -> *mut Node { (*(*this).impl_).value_ }

    pub unsafe fn rep(this: *const Self) -> MachineRepresentation { (*(*this).impl_).rep_ }

    pub unsafe fn IsBound(this: *const Self) -> bool { !(*(*this).impl_).value_.is_null() }
}

pub unsafe fn op_shl(os: *mut ostream, impl_: *const CodeAssemblerVariable_Impl) -> *mut ostream { os }

pub unsafe fn op_shl_CodeAssemblerVariable_ref(
    os: *mut ostream,
    variable: *const CodeAssemblerVariable,
) -> *mut ostream {
    os
}

impl CodeAssemblerLabel {
    pub unsafe fn ctor_usize(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        vars_count: usize,
        vars: *const *mut CodeAssemblerVariable,
        type_: CodeAssemblerLabel_Type,
    ) {
        (*this).bound_ = false;
        (*this).merge_count_ = 0;
        (*this).state_ = CodeAssembler::state(assembler);
        (*this).label_ = std::ptr::null_mut::<RawMachineLabel>();
        map_Impl_ptr_Node_ptr_ImplComparator::ctor(&raw mut (*this).variable_phis_);
        map_Impl_ptr_e5d5::ctor(&raw mut (*this).variable_merges_);
        (*this).label_ = Zone::internal_New_T_102_41a51::<RawMachineLabel>(
            CodeAssembler::zone(assembler),
            RawMachineLabel::new(if type_ == Self::kDeferred {
                RawMachineLabel::kDeferred
            } else {
                RawMachineLabel::kNonDeferred
            }),
        );
        for i in 0..vars_count {
            *map_Impl_ptr_Node_ptr_ImplComparator::__Cr_op_index_Impl_ptr_ref_31749(
                &raw mut (*this).variable_phis_,
                &raw const (**vars.add(i)).impl_,
            ) = std::ptr::null_mut::<Node>();
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        RawMachineLabel::dtor((*this).label_);
        map_Impl_ptr_e5d5::__Cr_dtor_9490b(&raw mut (*this).variable_merges_);
        map_Impl_ptr_Node_ptr_ImplComparator::__Cr_dtor_d75ed(&raw mut (*this).variable_phis_);
    }

    pub unsafe fn MergeVariables(this: *mut Self) {
        (*this).merge_count_ = (*this).merge_count_.wrapping_add(1);
        let mut begin_1 = set_Impl_ptr_7e4c::__Cr_begin_7a6e7::<
            __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>,
        >(&raw mut (*(*this).state_).variables_.base);
        let end_1 = set_Impl_ptr_7e4c::__Cr_end_fab3b::<
            __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>,
        >(&raw mut (*(*this).state_).variables_.base);
        while __Cr_op_ne_T_T_76893::<
            *mut CodeAssemblerVariable_Impl,
            __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>,
        >(begin_1, end_1)
        {
            let var = *__tree_const_iterator_Impl_ptr_eb42::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            let mut count: usize = 0;
            let node = (*var).value_;
            if !node.is_null() {
                let i = map_Impl_ptr_e5d5::find_Impl_ptr_ref(&raw mut (*this).variable_merges_, &raw const var);
                if __Cr_op_ne_T_T_c0603::<*mut CodeAssemblerVariable_Impl, __Cr_vector_Node_ptr_6063a, __tree_node_3428>(
                    i,
                    map_Impl_ptr_e5d5::end::<__tree_node_3428>(&raw mut (*this).variable_merges_),
                ) {
                    __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(
                        &raw mut (*__map_iterator::<__tree_iterator_6f39>::__Cr_op_arrow_const_f7497(&raw const i))
                            .second,
                        node,
                    );
                    count = __Cr_vector_Node_ptr_6063a::size(
                        &raw const (*__map_iterator::<__tree_iterator_6f39>::__Cr_op_arrow_const_f7497(&raw const i))
                            .second,
                    );
                } else {
                    count = 1;
                    {
                        rt::temp!(t_1, __Cr_vector_Node_ptr_6063a);
                        __Cr_vector_Node_ptr_6063a::__Cr_ctor_usize_T_653eb(t_1.p(), 1, &raw const node);
                        let a_2 = t_1.live();
                        __Cr_vector_Node_ptr_6063a::__Cr_op_assign_T_3184f(
                            map_Impl_ptr_e5d5::__Cr_op_index_Impl_ptr_ref_2b4f0(
                                &raw mut (*this).variable_merges_,
                                &raw const var,
                            ),
                            a_2,
                        );
                    }
                }
            }
            // If the following asserts, then you've jumped to a label without a bound
            // variable along that path that expects to merge its value into a phi.
            // This can also occur if a label is bound that is never jumped to.
            // If the label is already bound, we already know the set of variables to
            // merge and phi nodes have already been created.
            if (*this).bound_ {
                let phi = map_Impl_ptr_Node_ptr_ImplComparator::find_Impl_ptr_ref(
                    &raw mut (*this).variable_phis_,
                    &raw const var,
                );
                if __Cr_op_ne_T_T_c0603::<*mut CodeAssemblerVariable_Impl, *mut Node, __tree_node_bd7b>(
                    phi,
                    map_Impl_ptr_Node_ptr_ImplComparator::end::<__tree_node_bd7b>(&raw mut (*this).variable_phis_),
                ) {
                    RawMachineAssembler::AppendPhiInput(
                        (*(*this).state_).raw_assembler_.op_arrow(),
                        (*__map_iterator::<__tree_iterator_bb2d>::__Cr_op_arrow_const_f7497(&raw const phi)).second,
                        node,
                    );
                } else {
                    let i = map_Impl_ptr_e5d5::find_Impl_ptr_ref(&raw mut (*this).variable_merges_, &raw const var);
                    __Cr_op_ne_T_T_c0603::<*mut CodeAssemblerVariable_Impl, __Cr_vector_Node_ptr_6063a, __tree_node_3428>(
                        i,
                        map_Impl_ptr_e5d5::end::<__tree_node_3428>(&raw mut (*this).variable_merges_),
                    );
                }
            }
            __tree_const_iterator_Impl_ptr_eb42::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn Bind(this: *mut Self) {
        RawMachineAssembler::Bind((*(*this).state_).raw_assembler_.op_arrow(), (*this).label_);
        Self::UpdateVariablesAfterBind(this);
    }

    pub unsafe fn UpdateVariablesAfterBind(this: *mut Self) {
        // Make sure that all variables that have changed along any path up to this
        // point are marked as merge variables.
        let mut begin_1 = set_Impl_ptr_7e4c::__Cr_begin_7a6e7::<
            __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>,
        >(&raw mut (*(*this).state_).variables_.base);
        let end_1 = set_Impl_ptr_7e4c::__Cr_end_fab3b::<
            __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>,
        >(&raw mut (*(*this).state_).variables_.base);
        while __Cr_op_ne_T_T_76893::<
            *mut CodeAssemblerVariable_Impl,
            __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>,
        >(begin_1, end_1)
        {
            let var = *__tree_const_iterator_Impl_ptr_eb42::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            let mut shared_value: *mut Node = std::ptr::null_mut::<Node>();
            let i = map_Impl_ptr_e5d5::find_Impl_ptr_ref(&raw mut (*this).variable_merges_, &raw const var);
            if __Cr_op_ne_T_T_c0603::<*mut CodeAssemblerVariable_Impl, __Cr_vector_Node_ptr_6063a, __tree_node_3428>(
                i,
                map_Impl_ptr_e5d5::end::<__tree_node_3428>(&raw mut (*this).variable_merges_),
            ) {
                let range_2 =
                    &raw mut (*__map_iterator::<__tree_iterator_6f39>::__Cr_op_arrow_const_f7497(&raw const i)).second;
                for value in rt::values(
                    __Cr_vector_Node_ptr_6063a::begin(range_2).__i_,
                    __Cr_vector_Node_ptr_6063a::end(range_2).__i_,
                ) {
                    if value != shared_value {
                        if shared_value.is_null() {
                            shared_value = value;
                        } else {
                            *map_Impl_ptr_Node_ptr_ImplComparator::__Cr_op_index_Impl_ptr_ref_31749(
                                &raw mut (*this).variable_phis_,
                                &raw const var,
                            ) = std::ptr::null_mut::<Node>();
                        }
                    }
                }
            }
            __tree_const_iterator_Impl_ptr_eb42::op_inc(&raw mut begin_1);
        }
        let mut begin_3 =
            map_Impl_ptr_Node_ptr_ImplComparator::begin::<__tree_node_bd7b>(&raw mut (*this).variable_phis_);
        let end_3 = map_Impl_ptr_Node_ptr_ImplComparator::end::<__tree_node_bd7b>(&raw mut (*this).variable_phis_);
        while __Cr_op_ne_T_T_c0603::<*mut CodeAssemblerVariable_Impl, *mut Node, __tree_node_bd7b>(begin_3, end_3) {
            let var = *__map_iterator::<__tree_iterator_bb2d>::__Cr_op_deref_const_c8ca7(&raw const begin_3);
            let var_impl = var.first;
            let i = map_Impl_ptr_e5d5::find_Impl_ptr_ref(&raw mut (*this).variable_merges_, &raw const var_impl);
            let phi = RawMachineAssembler::Phi(
                (*(*this).state_).raw_assembler_.op_arrow(),
                (*var.first).rep_,
                (*this).merge_count_ as i32,
                __Cr_vector_Node_ptr_6063a::op_index(
                    &raw mut (*__map_iterator::<__tree_iterator_6f39>::__Cr_op_arrow_const_f7497(&raw const i)).second,
                    0,
                ),
            );
            *map_Impl_ptr_Node_ptr_ImplComparator::__Cr_op_index_Impl_ptr_ref_31749(
                &raw mut (*this).variable_phis_,
                &raw const var_impl,
            ) = phi;
            __map_iterator::<__tree_iterator_bb2d>::op_inc(&raw mut begin_3);
        }
        // Bind all variables to a merge phi, the common value along all paths or
        // null.
        let mut begin_4 = set_Impl_ptr_7e4c::__Cr_begin_7a6e7::<
            __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>,
        >(&raw mut (*(*this).state_).variables_.base);
        let end_4 = set_Impl_ptr_7e4c::__Cr_end_fab3b::<
            __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>,
        >(&raw mut (*(*this).state_).variables_.base);
        while __Cr_op_ne_T_T_76893::<
            *mut CodeAssemblerVariable_Impl,
            __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>,
        >(begin_4, end_4)
        {
            let var = *__tree_const_iterator_Impl_ptr_eb42::__Cr_op_deref_const_5e1ef(&raw const begin_4);
            let i = map_Impl_ptr_Node_ptr_ImplComparator::find_Impl_ptr_ref(
                &raw mut (*this).variable_phis_,
                &raw const var,
            );
            if __Cr_op_ne_T_T_c0603::<*mut CodeAssemblerVariable_Impl, *mut Node, __tree_node_bd7b>(
                i,
                map_Impl_ptr_Node_ptr_ImplComparator::end::<__tree_node_bd7b>(&raw mut (*this).variable_phis_),
            ) {
                (*var).value_ =
                    (*__map_iterator::<__tree_iterator_bb2d>::__Cr_op_arrow_const_f7497(&raw const i)).second;
            } else {
                let j = map_Impl_ptr_e5d5::find_Impl_ptr_ref(&raw mut (*this).variable_merges_, &raw const var);
                if __Cr_op_ne_T_T_c0603::<*mut CodeAssemblerVariable_Impl, __Cr_vector_Node_ptr_6063a, __tree_node_3428>(
                    j,
                    map_Impl_ptr_e5d5::end::<__tree_node_3428>(&raw mut (*this).variable_merges_),
                ) && __Cr_vector_Node_ptr_6063a::size(
                    &raw const (*__map_iterator::<__tree_iterator_6f39>::__Cr_op_arrow_const_f7497(&raw const j))
                        .second,
                ) == (*this).merge_count_
                {
                    (*var).value_ = *__Cr_vector_Node_ptr_6063a::back(
                        &raw mut (*__map_iterator::<__tree_iterator_6f39>::__Cr_op_arrow_const_f7497(&raw const j))
                            .second,
                    );
                } else {
                    (*var).value_ = std::ptr::null_mut::<Node>();
                }
            }
            __tree_const_iterator_Impl_ptr_eb42::op_inc(&raw mut begin_4);
        }
        (*this).bound_ = true;
    }
}

impl CodeAssemblerParameterizedLabelBase {
    pub unsafe fn AddInputs(this: *mut Self, inputs: *mut __Cr_vector_Node_ptr_6063a) {
        if !__Cr_vector_Node_ptr_6063a::empty(&raw const (*this).phi_nodes_) {
            let mut i: usize = 0;
            while i < __Cr_vector_Node_ptr_6063a::size(inputs) {
                'next: {
                    // We use {nullptr} as a sentinel for an uninitialized value.
                    if (*__Cr_vector_Node_ptr_6063a::op_index(&raw mut (*this).phi_nodes_, i)).is_null() {
                        break 'next;
                    }
                    RawMachineAssembler::AppendPhiInput(
                        (*(*this).state_).raw_assembler_.op_arrow(),
                        *__Cr_vector_Node_ptr_6063a::op_index(&raw mut (*this).phi_nodes_, i),
                        *__Cr_vector_Node_ptr_6063a::op_index(inputs, i),
                    );
                }
                i = i.wrapping_add(1);
            }
        } else {
            let mut i: usize = 0;
            while i < __Cr_vector_Node_ptr_6063a::size(inputs) {
                __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(
                    vector_vector_Node_ptr::op_index(&raw mut (*this).phi_inputs_, i),
                    *__Cr_vector_Node_ptr_6063a::op_index(inputs, i),
                );
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn CreatePhi(
        this: *mut Self,
        rep: MachineRepresentation,
        inputs: *const __Cr_vector_Node_ptr_6063a,
    ) -> *mut Node {
        for input in rt::values(
            __Cr_vector_Node_ptr_6063a::begin_const(inputs).__i_,
            __Cr_vector_Node_ptr_6063a::end_const(inputs).__i_,
        ) {
            // We use {nullptr} as a sentinel for an uninitialized value. We must not
            // create phi nodes for these.
            if input.is_null() {
                return std::ptr::null_mut::<Node>();
            }
        }
        RawMachineAssembler::Phi(
            (*(*this).state_).raw_assembler_.op_arrow(),
            rep,
            __Cr_vector_Node_ptr_6063a::size(inputs) as i32,
            __Cr_vector_Node_ptr_6063a::front_const(inputs),
        )
    }

    pub unsafe fn CreatePhis(
        this: *mut Self,
        representations: *mut vector_JsType,
    ) -> *const __Cr_vector_Node_ptr_6063a {
        __Cr_vector_Node_ptr_6063a::__Cr_reserve_usize_4df19(
            &raw mut (*this).phi_nodes_,
            vector_vector_Node_ptr::size(&raw const (*this).phi_inputs_),
        );
        let mut i: usize = 0;
        while i < vector_vector_Node_ptr::size(&raw const (*this).phi_inputs_) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
                &raw mut (*this).phi_nodes_,
                Self::CreatePhi(
                    this,
                    *vector_JsType::op_index(representations, i),
                    vector_vector_Node_ptr::op_index(&raw mut (*this).phi_inputs_, i),
                ),
            );
            i = i.wrapping_add(1);
        }
        &raw const (*this).phi_nodes_
    }
}

impl CodeAssemblerState {
    pub unsafe fn PushExceptionHandler(this: *mut Self, label: *mut CodeAssemblerExceptionHandlerLabel) {
        vector_a344::__Cr_push_back_T_7444b(&raw mut (*this).exception_handler_labels_, label);
    }

    pub unsafe fn PopExceptionHandler(this: *mut Self) {
        vector_a344::__Cr_pop_back_a6347(&raw mut (*this).exception_handler_labels_);
    }
}

impl ScopedExceptionHandler {
    pub unsafe fn ctor(this: *mut Self, assembler: *mut CodeAssembler, label: *mut CodeAssemblerExceptionHandlerLabel) {
        (*this).has_handler_ = !label.is_null();
        (*this).assembler_ = assembler;
        (*this).compatibility_label_ = std::ptr::null_mut::<CodeAssemblerLabel>();
        (*this).label_ = __Cr_unique_ptr_8f9f_18f9f::new_157();
        (*this).exception_ = std::ptr::null_mut::<TypedCodeAssemblerVariable<Object>>();
        if (*this).has_handler_ {
            CodeAssemblerState::PushExceptionHandler(CodeAssembler::state((*this).assembler_), label);
        }
    }

    /// Use this constructor for compatability/ports of old CSA code only. New code
    /// should use the CodeAssemblerExceptionHandlerLabel version.
    pub unsafe fn ctor_CodeAssemblerLabel_ptr(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        label: *mut CodeAssemblerLabel,
        exception: *mut TypedCodeAssemblerVariable<Object>,
    ) {
        (*this).has_handler_ = !label.is_null();
        (*this).assembler_ = assembler;
        (*this).compatibility_label_ = label;
        (*this).label_ = __Cr_unique_ptr_8f9f_18f9f::new_157();
        (*this).exception_ = exception;
        if (*this).has_handler_ {
            __Cr_unique_ptr_8f9f_18f9f::op_assign_unique_ptr_8f9f_ref(
                &raw mut (*this).label_,
                &mut rt::scoped(make_unique_fb45(assembler, CodeAssemblerLabel::kDeferred)).0,
            );
            CodeAssemblerState::PushExceptionHandler(CodeAssembler::state((*this).assembler_), (*this).label_.get());
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        if (*this).has_handler_ {
            CodeAssemblerState::PopExceptionHandler(CodeAssembler::state((*this).assembler_));
        }
        if (*this).label_.to_bool()
            && CodeAssemblerParameterizedLabelBase::is_used(
                (*this).label_.op_arrow() as *const CodeAssemblerParameterizedLabelBase
            )
        {
            rt::local!(skip, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(skip, (*this).assembler_, CodeAssemblerLabel::kNonDeferred);
            let _skip = rt::guard(skip);
            let inside_block = CodeAssemblerState::InsideBlock(CodeAssembler::state((*this).assembler_));
            if inside_block {
                CodeAssembler::Goto((*this).assembler_, skip);
            }
            let mut e = TNode::<JSAny>::new();
            CodeAssembler::Bind_JSAny((*this).assembler_, (*this).label_.get(), &raw mut e);
            if !(*this).exception_.is_null() {
                TypedCodeAssemblerVariable::<Object>::op_assign((*this).exception_, TNode::<Object>::new_T::<JSAny>(e));
            }
            CodeAssembler::Goto((*this).assembler_, (*this).compatibility_label_);
            if inside_block {
                CodeAssembler::Bind((*this).assembler_, skip);
            }
        }
        __Cr_unique_ptr_8f9f_18f9f::__Cr_dtor_7616d(&raw mut (*this).label_);
    }
}

pub type CheckBounds = i32;
pub mod check_bounds {
    pub const kAlways: i32 = 0;
    pub const kDebugOnly: i32 = 1;
}

#[inline]
pub unsafe fn NeedsBoundsCheck(check_bounds: CheckBounds) -> bool {
    match check_bounds {
        check_bounds::kAlways => return true,
        check_bounds::kDebugOnly => return false,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub type StoreToObjectWriteBarrier = i32;
pub mod store_to_object_write_barrier {
    pub const kNone: i32 = 0;
    pub const kMap: i32 = 1;
    pub const kFull: i32 = 2;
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
    pub state_: *mut CodeAssemblerState,
}

impl rt::Destroy for CodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeAssembler) { CodeAssembler::dtor(this) }
}

impl CodeAssembler {
    #[inline]
    pub unsafe fn new(state: *mut CodeAssemblerState) -> Self { Self { state_: state } }
}

/// A scheduler to ensure deterministic builtin compilation regardless of
/// v8_flags.concurrent_builtin_generation.
///
/// Builtin jobs are compiled in three (3) stages: PrepareJob, ExecuteJob, and
/// FinalizeJob.
///
/// PrepareJob and FinalizeJob may allocate on the heap and must run on the
/// main thread. ExecuteJob only allocates in the job's Zone and may run on a
/// helper thread. To ensure deterministic builds, there must be a total order
/// of all heap allocations across all spaces. In other words, there must be a
/// single total order of PrepareJob and FinalizeJob calls.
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
/// scheduler.CompileCode(job1);
/// scheduler.CompileCode(job2);
/// scheduler.AwaitAndFinalizeCurrentBatch();
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssembler_BuiltinCompilationScheduler {
    pub builtins_installed_count_: i32,
    /// The sum of the size of Zones of all queued jobs.
    pub current_batch_zone_size_: usize,
    /// Only used when !v8_flags.concurrent_builtin_generation. Used to keep the
    /// allocation order identical between generating builtins concurrently and
    /// non-concurrently for reproducible builds.
    pub main_thread_output_queue_: __Cr_deque_04573<unique_ptr_TurbofanCompilationJob>,
}

impl rt::Destroy for CodeAssembler_BuiltinCompilationScheduler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeAssembler_BuiltinCompilationScheduler) {
        CodeAssembler_BuiltinCompilationScheduler::dtor(this)
    }
}

impl CodeAssembler_BuiltinCompilationScheduler {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            builtins_installed_count_: 0,
            current_batch_zone_size_: 0,
            main_thread_output_queue_: __Cr_deque_04573::<unique_ptr_TurbofanCompilationJob>::new(),
        }
    }

    #[inline]
    pub unsafe fn builtins_installed_count(this: *const Self) -> i32 { (*this).builtins_installed_count_ }
}

// ===========================================================================
// Base Assembler
// ===========================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssembler_CheckedNode<PreviousType, const FromTyped: bool, const AllowDowncastToTrusted: bool> {
    pub node_: *mut Node,
    pub _of: std::marker::PhantomData<PreviousType>,
}

pub type CodeAssembler_CheckedNode_Context_1 = CodeAssembler_CheckedNode<Context, true, false>;

pub type CodeAssembler_CheckedNode_FixedArrayBase_1 = CodeAssembler_CheckedNode<FixedArrayBase, true, false>;

pub type CodeAssembler_CheckedNode_HeapObject_1 = CodeAssembler_CheckedNode<HeapObject, true, false>;

pub type CodeAssembler_CheckedNode_HeapObject_1_1 = CodeAssembler_CheckedNode<HeapObject, true, true>;

pub type CodeAssembler_CheckedNode_JSObject_1 = CodeAssembler_CheckedNode<JSObject, true, false>;

pub type CodeAssembler_CheckedNode_JSReceiver_1 = CodeAssembler_CheckedNode<JSReceiver, true, false>;

pub type CodeAssembler_CheckedNode_Name_1 = CodeAssembler_CheckedNode<Name, true, false>;

pub type CodeAssembler_CheckedNode_Object_0 = CodeAssembler_CheckedNode<Object, false, false>;

pub type CodeAssembler_CheckedNode_Object_0_1 = CodeAssembler_CheckedNode<Object, false, true>;

pub type CodeAssembler_CheckedNode_Object_1 = CodeAssembler_CheckedNode<Object, true, false>;

pub type CodeAssembler_CheckedNode_Object_1_1 = CodeAssembler_CheckedNode<Object, true, true>;

pub type CodeAssembler_CheckedNode_RegExpData_1_1 = CodeAssembler_CheckedNode<RegExpData, true, true>;

pub type CodeAssembler_CheckedNode_String__1 = CodeAssembler_CheckedNode<String_, true, false>;

pub type CodeAssembler_CheckedNode_TrustedObject_1_1 = CodeAssembler_CheckedNode<TrustedObject, true, true>;

pub type CodeAssembler_CheckedNode_b693 =
    CodeAssembler_CheckedNode<internal_Union_e13b5<DescriptorArray, WasmStruct>, true, false>;

pub type CodeAssembler_CheckedNode_Union_FeedbackVector_Undefined_1 =
    CodeAssembler_CheckedNode<internal_Union_e13b5<FeedbackVector, Undefined>, true, false>;

pub type CodeAssembler_CheckedNode_JSAnyNotSmi_1 = CodeAssembler_CheckedNode<JSAnyNotSmi, true, false>;

pub type CodeAssembler_CheckedNode_e9e8 = CodeAssembler_CheckedNode<Union_HeapObject_Smi_Weak_HeapObject, true, false>;

pub type CodeAssembler_CheckedNode_34a6 = CodeAssembler_CheckedNode<Union_JSReceiver_Map_Tuple2_TheHole, true, false>;

pub type CodeAssembler_CheckedNode_JSPrototype_1 =
    CodeAssembler_CheckedNode<internal_Union_e13b5<JSReceiver, Null>, true, false>;

pub type CodeAssembler_CheckedNode_Union_SeqOneByteString_String__1 =
    CodeAssembler_CheckedNode<internal_Union_e13b5<SeqOneByteString, String_>, true, false>;

pub type CodeAssembler_CheckedNode_c566 = CodeAssembler_CheckedNode<Union_Smi_HeapNumber_bc61, true, false>;

pub type CodeAssembler_CheckedNode_JSAnyOrSharedFunctionInfo_1 =
    CodeAssembler_CheckedNode<JSAnyOrSharedFunctionInfo, true, false>;

pub type CodeAssembler_CheckedNode_JSAny_1 = CodeAssembler_CheckedNode<JSAny, true, false>;

pub type CodeAssembler_CheckedNode_Numeric_1 = CodeAssembler_CheckedNode<Numeric, true, false>;

pub type CodeAssembler_CheckedNode_Number_1 =
    CodeAssembler_CheckedNode<internal_Union_e13b5<Smi, HeapNumber>, true, false>;

pub type CodeAssembler_CheckedNode_MaybeObject_1 = CodeAssembler_CheckedNode<MaybeObject, true, false>;

pub type CodeAssembler_CheckedNode_MaybeObject_1_1 = CodeAssembler_CheckedNode<MaybeObject, true, true>;

pub type CodeAssembler_CheckedNode_312b = CodeAssembler_CheckedNode<Union_Smi_Object_aab6, true, false>;

pub type CodeAssembler_CheckedNode_Union_Smi_TrustedFixedArray_1_1 =
    CodeAssembler_CheckedNode<internal_Union_e13b5<Smi, TrustedFixedArray>, true, true>;

impl<PreviousType: Copy, const FromTyped: bool, const AllowDowncastToTrusted: bool>
    CodeAssembler_CheckedNode<PreviousType, FromTyped, AllowDowncastToTrusted>
{
    #[inline]
    pub unsafe fn new(node: *mut Node, p2: *mut CodeAssembler, p3: *const i8) -> Self {
        Self { node_: node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn to_TNode_Smi(this: *mut Self) -> TNode<Smi> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Smi>::UncheckedCast((*this).node_)
    }
}

impl<PreviousType: Copy, const FromTyped: bool> CodeAssembler_CheckedNode<PreviousType, FromTyped, false> {
    #[inline]
    pub unsafe fn to_TNode_NativeContext(this: *mut Self) -> TNode<NativeContext> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<NativeContext>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_FixedArray(this: *mut Self) -> TNode<FixedArray> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<FixedArray>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_NumberDictionary(this: *mut Self) -> TNode<NumberDictionary> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<NumberDictionary>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_OrderedHashMap(this: *mut Self) -> TNode<OrderedHashMap> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<OrderedHashMap>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_OrderedHashSet(this: *mut Self) -> TNode<OrderedHashSet> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<OrderedHashSet>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_AllocationSite(this: *mut Self) -> TNode<AllocationSite> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<AllocationSite>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_AsyncGeneratorRequest(this: *mut Self) -> TNode<AsyncGeneratorRequest> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<AsyncGeneratorRequest>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_ByteArray(this: *mut Self) -> TNode<ByteArray> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<ByteArray>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Cell(this: *mut Self) -> TNode<Cell> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Cell>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_ClosureFeedbackCellArray(this: *mut Self) -> TNode<ClosureFeedbackCellArray> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<ClosureFeedbackCellArray>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Context(this: *mut Self) -> TNode<Context> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Context>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_DataHandler(this: *mut Self) -> TNode<DataHandler> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<DataHandler>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_DescriptorArray(this: *mut Self) -> TNode<DescriptorArray> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<DescriptorArray>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_FeedbackVector(this: *mut Self) -> TNode<FeedbackVector> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<FeedbackVector>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_FixedArrayBase(this: *mut Self) -> TNode<FixedArrayBase> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<FixedArrayBase>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_GlobalDictionary(this: *mut Self) -> TNode<GlobalDictionary> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<GlobalDictionary>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSArray(this: *mut Self) -> TNode<JSArray> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSArray>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSFunction(this: *mut Self) -> TNode<JSFunction> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSFunction>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSObject(this: *mut Self) -> TNode<JSObject> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSObject>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSPrimitiveWrapper(this: *mut Self) -> TNode<JSPrimitiveWrapper> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSPrimitiveWrapper>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSPromise(this: *mut Self) -> TNode<JSPromise> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSPromise>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSProxy(this: *mut Self) -> TNode<JSProxy> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSProxy>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSReceiver(this: *mut Self) -> TNode<JSReceiver> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSReceiver>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSRegExp(this: *mut Self) -> TNode<JSRegExp> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSRegExp>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Map(this: *mut Self) -> TNode<Map> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Map>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Name(this: *mut Self) -> TNode<Name> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Name>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_NameDictionary(this: *mut Self) -> TNode<NameDictionary> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<NameDictionary>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_String_(this: *mut Self) -> TNode<String_> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<String_>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSCallable(this: *mut Self) -> TNode<JSCallable> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSCallable>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSAny(this: *mut Self) -> TNode<JSAny> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSAny>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSWrappedFunction(this: *mut Self) -> TNode<JSWrappedFunction> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSWrappedFunction>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Symbol(this: *mut Self) -> TNode<Symbol> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Symbol>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_ArrayList(this: *mut Self) -> TNode<ArrayList> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<ArrayList>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_HeapObject(this: *mut Self) -> TNode<HeapObject> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<HeapObject>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_InterceptorInfo(this: *mut Self) -> TNode<InterceptorInfo> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<InterceptorInfo>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Object(this: *mut Self) -> TNode<Object> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Object>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSAnyNotSmi(this: *mut Self) -> TNode<JSAnyNotSmi> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSAnyNotSmi>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSPrototype(this: *mut Self) -> TNode_JSPrototype {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_JSPrototype::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Number(this: *mut Self) -> TNode_Number {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Number::UncheckedCast((*this).node_)
    }
}

impl<PreviousType: Copy> CodeAssembler_CheckedNode<PreviousType, true, false> {
    #[inline]
    pub unsafe fn to_TNode_FixedDoubleArray(this: *mut Self) -> TNode<FixedDoubleArray> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<FixedDoubleArray>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_AccessorPair(this: *mut Self) -> TNode<AccessorPair> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<AccessorPair>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_BigInt(this: *mut Self) -> TNode<BigInt> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<BigInt>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_ForInEnumeratorHolder(this: *mut Self) -> TNode<ForInEnumeratorHolder> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<ForInEnumeratorHolder>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_FunctionTemplateInfo(this: *mut Self) -> TNode<FunctionTemplateInfo> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<FunctionTemplateInfo>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_HeapNumber(this: *mut Self) -> TNode<HeapNumber> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<HeapNumber>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSArrayBufferView(this: *mut Self) -> TNode<JSArrayBufferView> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSArrayBufferView>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSTypedArray(this: *mut Self) -> TNode<JSTypedArray> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSTypedArray>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_PropertyArray(this: *mut Self) -> TNode<PropertyArray> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<PropertyArray>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_PropertyCell(this: *mut Self) -> TNode<PropertyCell> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<PropertyCell>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_PropertyDescriptorObject(this: *mut Self) -> TNode<PropertyDescriptorObject> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<PropertyDescriptorObject>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Numeric(this: *mut Self) -> TNode<Numeric> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Numeric>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_WeakFixedArray(this: *mut Self) -> TNode<WeakFixedArray> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<WeakFixedArray>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_SeqOneByteString(this: *mut Self) -> TNode<SeqOneByteString> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<SeqOneByteString>::UncheckedCast((*this).node_)
    }
}

impl<PreviousType: Copy> CodeAssembler_CheckedNode<PreviousType, true, true> {
    #[inline]
    pub unsafe fn to_TNode_InterpreterData(this: *mut Self) -> TNode<InterpreterData> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<InterpreterData>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_WasmTrustedInstanceData(this: *mut Self) -> TNode<WasmTrustedInstanceData> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<WasmTrustedInstanceData>::UncheckedCast((*this).node_)
    }
}

impl<const FromTyped: bool> CodeAssembler_CheckedNode<Object, FromTyped, false> {
    #[inline]
    pub unsafe fn to_TNode_Boolean(this: *mut Self) -> TNode<Boolean> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Boolean>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_EphemeronHashTable(this: *mut Self) -> TNode<EphemeronHashTable> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<EphemeronHashTable>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSArrayBuffer(this: *mut Self) -> TNode<JSArrayBuffer> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSArrayBuffer>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSAsyncFunctionObject(this: *mut Self) -> TNode<JSAsyncFunctionObject> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSAsyncFunctionObject>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSAsyncGeneratorObject(this: *mut Self) -> TNode<JSAsyncGeneratorObject> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSAsyncGeneratorObject>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSGeneratorObject(this: *mut Self) -> TNode<JSGeneratorObject> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSGeneratorObject>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSGlobalProxy(this: *mut Self) -> TNode<JSGlobalProxy> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSGlobalProxy>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSMapIterator(this: *mut Self) -> TNode<JSMapIterator> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSMapIterator>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Microtask(this: *mut Self) -> TNode<Microtask> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Microtask>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_NameToIndexHashTable(this: *mut Self) -> TNode<NameToIndexHashTable> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<NameToIndexHashTable>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_ObjectBoilerplateDescription(this: *mut Self) -> TNode<ObjectBoilerplateDescription> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<ObjectBoilerplateDescription>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_RegExpMatchInfo(this: *mut Self) -> TNode<RegExpMatchInfo> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<RegExpMatchInfo>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_ScopeInfo(this: *mut Self) -> TNode<ScopeInfo> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<ScopeInfo>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_SharedFunctionInfo(this: *mut Self) -> TNode<SharedFunctionInfo> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<SharedFunctionInfo>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_TransitionArray(this: *mut Self) -> TNode<TransitionArray> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<TransitionArray>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_FeedbackVector_Undefined(this: *mut Self) -> TNode_Union_FeedbackVector_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_FeedbackVector_Undefined::UncheckedCast((*this).node_)
    }
}

impl<const FromTyped: bool> CodeAssembler_CheckedNode<Object, FromTyped, true> {
    #[inline]
    pub unsafe fn to_TNode_BytecodeArray(this: *mut Self) -> TNode<BytecodeArray> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<BytecodeArray>::UncheckedCast((*this).node_)
    }
}

impl<PreviousType: Copy, const FromTyped: bool> CodeAssembler_CheckedNode<PreviousType, FromTyped, true> {
    #[inline]
    pub unsafe fn to_TNode_Code(this: *mut Self) -> TNode<Code> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Code>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_TrustedFixedArray(this: *mut Self) -> TNode<TrustedFixedArray> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<TrustedFixedArray>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_WasmInternalFunction(this: *mut Self) -> TNode<WasmInternalFunction> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<WasmInternalFunction>::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn TrustedCastImpl(
        this: *mut Self,
        value: *mut Node,
        location: *const i8,
    ) -> CodeAssembler_CheckedNode_Object_0_1 {
        CodeAssembler_CheckedNode_Object_0_1::new(value, this, location)
    }

    #[inline]
    pub unsafe fn Cast(this: *mut Self, value: *mut Node, location: *const i8) -> CodeAssembler_CheckedNode_Object_0 {
        CodeAssembler_CheckedNode_Object_0::new(value, this, location)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint64Constant(this: *mut Self, value: usize) -> TNode<Uint64T> {
        Self::Unsigned_TNode_Word64T(
            this,
            TNode::<Word64T>::new_T::<Int64T>(Self::Int64Constant(
                this,
                base_bit_cast_T_144_2b5b3::<usize, isize>(&raw const value),
            )),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn UniqueUint32Constant(this: *mut Self, value: i32) -> TNode<Uint32T> {
        Self::Unsigned_TNode_Word32T(
            this,
            TNode::<Word32T>::new_T::<Int32T>(Self::UniqueInt32Constant(
                this,
                base_bit_cast_T_144_78137::<i32>(&raw const value),
            )),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint32Constant(this: *mut Self, value: u32) -> TNode<Uint32T> {
        Self::Unsigned_TNode_Word32T(
            this,
            TNode::<Word32T>::new_T::<Int32T>(Self::Int32Constant(
                this,
                base_bit_cast_T_144_2b5b3::<u32, i32>(&raw const value),
            )),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint64HighWordConstant(this: *mut Self, value: usize) -> TNode<Uint32T> {
        Self::Uint32Constant(this, (value >> 32) as u32)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint64HighWordConstantNoLowWord(this: *mut Self, value: usize) -> TNode<Uint32T> {
        Self::Uint64HighWordConstant(this, value)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint64LowWordConstant(this: *mut Self, value: usize) -> TNode<Uint32T> {
        Self::Uint32Constant(this, value as u32)
    }

    #[inline]
    pub unsafe fn UintPtrConstant(this: *mut Self, value: usize) -> TNode<UintPtrT> {
        Self::Unsigned(
            this,
            TNode::<WordT>::new_T::<IntPtrT>(Self::IntPtrConstant(
                this,
                base_bit_cast_T_144_2b5b3::<usize, isize>(&raw const value),
            )),
        )
    }

    #[inline]
    pub unsafe fn UniqueUintPtrConstant(this: *mut Self, value: usize) -> TNode<UintPtrT> {
        Self::Unsigned(
            this,
            TNode::<WordT>::new_T::<IntPtrT>(Self::UniqueIntPtrConstant(
                this,
                base_bit_cast_T_144_2b5b3::<usize, isize>(&raw const value),
            )),
        )
    }

    #[inline]
    pub unsafe fn PointerConstant(this: *mut Self, value: *mut rt::c_void) -> TNode<RawPtrT> {
        Self::ReinterpretCast::<RawPtrT>(this, Self::IntPtrConstant(this, value as usize as isize).to_Node_ptr())
    }

    #[inline]
    pub unsafe fn HeapConstantMaybeHole_HeapObject(this: *mut Self, object: Handle<HeapObject>) -> TNode<HeapObject> {
        Self::UncheckedCast::<HeapObject, HeapObject>(this, Self::UntypedHeapConstantMaybeHole(this, object))
    }

    #[inline]
    pub unsafe fn Int32TrueConstant(this: *mut Self) -> TNode<BoolT> {
        Self::ReinterpretCast::<BoolT>(this, Self::Int32Constant(this, 1).to_Node_ptr())
    }

    #[inline]
    pub unsafe fn Int32FalseConstant(this: *mut Self) -> TNode<BoolT> {
        Self::ReinterpretCast::<BoolT>(this, Self::Int32Constant(this, 0).to_Node_ptr())
    }

    #[inline]
    pub unsafe fn BoolConstant(this: *mut Self, value: bool) -> TNode<BoolT> {
        if value { Self::Int32TrueConstant(this) } else { Self::Int32FalseConstant(this) }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ExternalPointerHandleNullConstant(this: *mut Self) -> TNode<ExternalPointerHandleT> {
        Self::ReinterpretCast::<ExternalPointerHandleT>(this, Self::Uint32Constant(this, 0).to_Node_ptr())
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Signed_TNode_Word32T(this: *mut Self, x: TNode<Word32T>) -> TNode<Int32T> {
        Self::UncheckedCast::<Word32T, Int32T>(this, x)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Signed_TNode_Word64T(this: *mut Self, x: TNode<Word64T>) -> TNode<Int64T> {
        Self::UncheckedCast::<Word64T, Int64T>(this, x)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Signed(this: *mut Self, x: TNode<WordT>) -> TNode<IntPtrT> {
        Self::UncheckedCast::<WordT, IntPtrT>(this, x)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Unsigned_TNode_Word32T(this: *mut Self, x: TNode<Word32T>) -> TNode<Uint32T> {
        Self::UncheckedCast::<Word32T, Uint32T>(this, x)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Unsigned_TNode_Word64T(this: *mut Self, x: TNode<Word64T>) -> TNode<Uint64T> {
        Self::UncheckedCast::<Word64T, Uint64T>(this, x)
    }

    #[inline]
    pub unsafe fn Unsigned(this: *mut Self, x: TNode<WordT>) -> TNode<UintPtrT> {
        Self::UncheckedCast::<WordT, UintPtrT>(this, x)
    }

    pub const kTargetParameterIndex: i32 = kJSCallClosureParameterIndex;

    #[inline]
    pub unsafe fn Parameter_Context(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Context> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr((message as *mut u8).add(16) as *mut ostream, c"Parameter ".as_ptr()),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr((message as *mut u8).add(16) as *mut ostream, c" at ".as_ptr()),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, string);
            stringstream::str__const(t_1.p(), message);
            string::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::AllocateArray::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        CodeAssembler_CheckedNode_Object_0::to_TNode_Context(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }
}

/// Hack for supporting SourceLocation alongside template packs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssembler_MessageWithSourceLocation {
    pub message: *const i8,
    pub loc: SourceLocation,
}

impl CodeAssembler_MessageWithSourceLocation {
    /// Allow implicit construction, necessary for the hack.
    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new(message: *const i8, loc: SourceLocation) -> Self { Self { message, loc } }
}

impl CodeAssembler {
    #[inline]
    pub unsafe fn Bind_JSAny(this: *mut Self, label: *mut CodeAssemblerExceptionHandlerLabel, phis: *mut TNode<JSAny>) {
        Self::Bind(
            this,
            CodeAssemblerParameterizedLabelBase::plain_label(label as *mut CodeAssemblerParameterizedLabelBase),
        );
        CodeAssemblerExceptionHandlerLabel::CreatePhis(label, phis);
    }

    #[inline]
    pub unsafe fn Load_RawPtrT(this: *mut Self, base: *mut Node) -> TNode<RawPtrT> {
        Self::UncheckedCast_Node_ptr::<RawPtrT>(
            this,
            Self::Load(this, internal_MachineTypeOf_f5527::<RawPtrT>::internal_value_6e3e8, base),
        )
    }

    #[inline]
    pub unsafe fn Load_RawPtrT_TNode_WordT(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<RawPtrT> {
        Self::UncheckedCast_Node_ptr::<RawPtrT>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(
                this,
                internal_MachineTypeOf_f5527::<RawPtrT>::internal_value_6e3e8,
                base,
                offset.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn AtomicAdd_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode<Word32T> {
        Self::AtomicAdd(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn AtomicSub_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode<Word32T> {
        Self::AtomicSub(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn AtomicAnd_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode<Word32T> {
        Self::AtomicAnd(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn AtomicOr_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode<Word32T> {
        Self::AtomicOr(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn AtomicXor_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode<Word32T> {
        Self::AtomicXor(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    #[inline]
    pub unsafe fn WordShr_TNode_UintPtrT(
        this: *mut Self,
        left: TNode<UintPtrT>,
        right: TNode<IntegralT>,
    ) -> TNode<UintPtrT> {
        Self::Unsigned(this, Self::WordShr_TNode_IntegralT(this, TNode::<WordT>::new_T::<UintPtrT>(left), right))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn WordSar_TNode_IntPtrT_TNode_IntegralT(
        this: *mut Self,
        left: TNode<IntPtrT>,
        right: TNode<IntegralT>,
    ) -> TNode<IntPtrT> {
        Self::Signed(this, Self::WordSar_TNode_IntegralT(this, TNode::<WordT>::new_T::<IntPtrT>(left), right))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn WordShl_TNode_IntPtrT(
        this: *mut Self,
        left: TNode<IntPtrT>,
        right: TNode<IntegralT>,
    ) -> TNode<IntPtrT> {
        Self::Signed(this, Self::WordShl_TNode_IntegralT(this, TNode::<WordT>::new_T::<IntPtrT>(left), right))
    }

    #[inline]
    pub unsafe fn WordShl_TNode_UintPtrT(
        this: *mut Self,
        left: TNode<UintPtrT>,
        right: TNode<IntegralT>,
    ) -> TNode<UintPtrT> {
        Self::Unsigned(this, Self::WordShl_TNode_IntegralT(this, TNode::<WordT>::new_T::<UintPtrT>(left), right))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Shl_TNode_Int32T(this: *mut Self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        Self::Signed_TNode_Word32T(
            this,
            Self::Word32Shl_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<Int32T>(left),
                TNode::<Word32T>::new_T::<Int32T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Shl_TNode_Uint32T(
        this: *mut Self,
        left: TNode<Uint32T>,
        right: TNode<Uint32T>,
    ) -> TNode<Uint32T> {
        Self::Unsigned_TNode_Word32T(
            this,
            Self::Word32Shl_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<Uint32T>(left),
                TNode::<Word32T>::new_T::<Uint32T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Shr_TNode_Uint32T(
        this: *mut Self,
        left: TNode<Uint32T>,
        right: TNode<Uint32T>,
    ) -> TNode<Uint32T> {
        Self::Unsigned_TNode_Word32T(
            this,
            Self::Word32Shr_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<Uint32T>(left),
                TNode::<Word32T>::new_T::<Uint32T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Sar_TNode_Int32T(this: *mut Self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        Self::Signed_TNode_Word32T(
            this,
            Self::Word32Sar_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<Int32T>(left),
                TNode::<Word32T>::new_T::<Int32T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word64Shl(this: *mut Self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::Unsigned_TNode_Word64T(
            this,
            Self::Word64Shl_TNode_Word64T(
                this,
                TNode::<Word64T>::new_T::<Uint64T>(left),
                TNode::<Word64T>::new_T::<Uint64T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word64Shr(this: *mut Self, left: TNode<Int64T>, right: TNode<Uint64T>) -> TNode<Int64T> {
        Self::Signed_TNode_Word64T(
            this,
            Self::Word64Shr_TNode_Word64T(
                this,
                TNode::<Word64T>::new_T::<Int64T>(left),
                TNode::<Word64T>::new_T::<Uint64T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word64Shr_TNode_Uint64T(
        this: *mut Self,
        left: TNode<Uint64T>,
        right: TNode<Uint64T>,
    ) -> TNode<Uint64T> {
        Self::Unsigned_TNode_Word64T(
            this,
            Self::Word64Shr_TNode_Word64T(
                this,
                TNode::<Word64T>::new_T::<Uint64T>(left),
                TNode::<Word64T>::new_T::<Uint64T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word64Sar(this: *mut Self, left: TNode<Int64T>, right: TNode<Int64T>) -> TNode<Int64T> {
        Self::Signed_TNode_Word64T(
            this,
            Self::Word64Sar_TNode_Word64T(
                this,
                TNode::<Word64T>::new_T::<Int64T>(left),
                TNode::<Word64T>::new_T::<Int64T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word64And(this: *mut Self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::Unsigned_TNode_Word64T(
            this,
            Self::Word64And_TNode_Word64T(
                this,
                TNode::<Word64T>::new_T::<Uint64T>(left),
                TNode::<Word64T>::new_T::<Uint64T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word64Xor(this: *mut Self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::Unsigned_TNode_Word64T(
            this,
            Self::Word64Xor_TNode_Word64T(
                this,
                TNode::<Word64T>::new_T::<Uint64T>(left),
                TNode::<Word64T>::new_T::<Uint64T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word64Not(this: *mut Self, value: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::Unsigned_TNode_Word64T(
            this,
            Self::Word64Not_TNode_Word64T(this, TNode::<Word64T>::new_T::<Uint64T>(value)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn WordAnd_TNode_IntPtrT(
        this: *mut Self,
        left: TNode<IntPtrT>,
        right: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        Self::Signed(
            this,
            Self::WordAnd(this, TNode::<WordT>::new_T::<IntPtrT>(left), TNode::<WordT>::new_T::<IntPtrT>(right)),
        )
    }

    #[inline]
    pub unsafe fn WordAnd_TNode_UintPtrT(
        this: *mut Self,
        left: TNode<UintPtrT>,
        right: TNode<UintPtrT>,
    ) -> TNode<UintPtrT> {
        Self::Unsigned(
            this,
            Self::WordAnd(this, TNode::<WordT>::new_T::<UintPtrT>(left), TNode::<WordT>::new_T::<UintPtrT>(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32And_TNode_Int32T(this: *mut Self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        Self::Signed_TNode_Word32T(
            this,
            Self::Word32And_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<Int32T>(left),
                TNode::<Word32T>::new_T::<Int32T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32And_TNode_Uint32T(
        this: *mut Self,
        left: TNode<Uint32T>,
        right: TNode<Uint32T>,
    ) -> TNode<Uint32T> {
        Self::Unsigned_TNode_Word32T(
            this,
            Self::Word32And_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<Uint32T>(left),
                TNode::<Word32T>::new_T::<Uint32T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn WordOr_TNode_IntPtrT(this: *mut Self, left: TNode<IntPtrT>, right: TNode<IntPtrT>) -> TNode<IntPtrT> {
        Self::Signed(
            this,
            Self::WordOr(this, TNode::<WordT>::new_T::<IntPtrT>(left), TNode::<WordT>::new_T::<IntPtrT>(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Or_TNode_Int32T(this: *mut Self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        Self::Signed_TNode_Word32T(
            this,
            Self::Word32Or_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<Int32T>(left),
                TNode::<Word32T>::new_T::<Int32T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Or_TNode_Uint32T(
        this: *mut Self,
        left: TNode<Uint32T>,
        right: TNode<Uint32T>,
    ) -> TNode<Uint32T> {
        Self::Unsigned_TNode_Word32T(
            this,
            Self::Word32Or_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<Uint32T>(left),
                TNode::<Word32T>::new_T::<Uint32T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn WordNot_TNode_IntPtrT(this: *mut Self, a: TNode<IntPtrT>) -> TNode<IntPtrT> {
        Self::Signed(this, Self::WordNot(this, TNode::<WordT>::new_T::<IntPtrT>(a)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32BitwiseNot(this: *mut Self, a: TNode<Int32T>) -> TNode<Int32T> {
        Self::Signed_TNode_Word32T(
            this,
            Self::Word32BitwiseNot_TNode_Word32T(this, TNode::<Word32T>::new_T::<Int32T>(a)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Or(this: *mut Self, left: TNode<BoolT>, right: TNode<BoolT>) -> TNode<BoolT> {
        Self::UncheckedCast::<Word32T, BoolT>(
            this,
            Self::Word32Or_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<BoolT>(left),
                TNode::<Word32T>::new_T::<BoolT>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32And_TNode_BoolT(this: *mut Self, left: TNode<BoolT>, right: TNode<BoolT>) -> TNode<BoolT> {
        Self::UncheckedCast::<Word32T, BoolT>(
            this,
            Self::Word32And_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<BoolT>(left),
                TNode::<Word32T>::new_T::<BoolT>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Int32Add(this: *mut Self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        Self::Signed_TNode_Word32T(
            this,
            Self::Int32Add_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<Int32T>(left),
                TNode::<Word32T>::new_T::<Int32T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint32Add(this: *mut Self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        Self::Unsigned_TNode_Word32T(
            this,
            Self::Int32Add_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<Uint32T>(left),
                TNode::<Word32T>::new_T::<Uint32T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint32Sub(this: *mut Self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        Self::Unsigned_TNode_Word32T(
            this,
            Self::Int32Sub_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<Uint32T>(left),
                TNode::<Word32T>::new_T::<Uint32T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Int32Sub(this: *mut Self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        Self::Signed_TNode_Word32T(
            this,
            Self::Int32Sub_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<Int32T>(left),
                TNode::<Word32T>::new_T::<Int32T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Int32Mul(this: *mut Self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        Self::Signed_TNode_Word32T(
            this,
            Self::Int32Mul_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<Int32T>(left),
                TNode::<Word32T>::new_T::<Int32T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint32Mul(this: *mut Self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        Self::Unsigned_TNode_Word32T(
            this,
            Self::Int32Mul_TNode_Word32T(
                this,
                TNode::<Word32T>::new_T::<Uint32T>(left),
                TNode::<Word32T>::new_T::<Uint32T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint64Add(this: *mut Self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::Unsigned_TNode_Word64T(
            this,
            Self::Int64Add(this, TNode::<Word64T>::new_T::<Uint64T>(left), TNode::<Word64T>::new_T::<Uint64T>(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Int64Sub(this: *mut Self, left: TNode<Int64T>, right: TNode<Int64T>) -> TNode<Int64T> {
        Self::Signed_TNode_Word64T(
            this,
            Self::Int64Sub_TNode_Word64T(
                this,
                TNode::<Word64T>::new_T::<Int64T>(left),
                TNode::<Word64T>::new_T::<Int64T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint64Sub(this: *mut Self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::Unsigned_TNode_Word64T(
            this,
            Self::Int64Sub_TNode_Word64T(
                this,
                TNode::<Word64T>::new_T::<Uint64T>(left),
                TNode::<Word64T>::new_T::<Uint64T>(right),
            ),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint64Mul(this: *mut Self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        Self::Unsigned_TNode_Word64T(
            this,
            Self::Int64Mul(this, TNode::<Word64T>::new_T::<Uint64T>(left), TNode::<Word64T>::new_T::<Uint64T>(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn IntPtrAdd_TNode_IntPtrT(
        this: *mut Self,
        left: TNode<IntPtrT>,
        right: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        Self::Signed(
            this,
            Self::IntPtrAdd(this, TNode::<WordT>::new_T::<IntPtrT>(left), TNode::<WordT>::new_T::<IntPtrT>(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn IntPtrSub_TNode_IntPtrT(
        this: *mut Self,
        left: TNode<IntPtrT>,
        right: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        Self::Signed(
            this,
            Self::IntPtrSub(this, TNode::<WordT>::new_T::<IntPtrT>(left), TNode::<WordT>::new_T::<IntPtrT>(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn IntPtrMul_TNode_IntPtrT(
        this: *mut Self,
        left: TNode<IntPtrT>,
        right: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        Self::Signed(
            this,
            Self::IntPtrMul(this, TNode::<WordT>::new_T::<IntPtrT>(left), TNode::<WordT>::new_T::<IntPtrT>(right)),
        )
    }

    #[inline]
    pub unsafe fn UintPtrAdd(this: *mut Self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        Self::Unsigned(
            this,
            Self::IntPtrAdd(this, TNode::<WordT>::new_T::<UintPtrT>(left), TNode::<WordT>::new_T::<UintPtrT>(right)),
        )
    }

    #[inline]
    pub unsafe fn UintPtrSub(this: *mut Self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        Self::Unsigned(
            this,
            Self::IntPtrSub(this, TNode::<WordT>::new_T::<UintPtrT>(left), TNode::<WordT>::new_T::<UintPtrT>(right)),
        )
    }

    #[inline]
    pub unsafe fn RawPtrAdd(this: *mut Self, left: TNode<RawPtrT>, right: TNode<IntPtrT>) -> TNode<RawPtrT> {
        Self::ReinterpretCast::<RawPtrT>(
            this,
            Self::IntPtrAdd(this, TNode::<WordT>::new_T::<RawPtrT>(left), TNode::<WordT>::new_T::<IntPtrT>(right))
                .to_Node_ptr(),
        )
    }

    #[inline]
    pub unsafe fn RawPtrSub(this: *mut Self, left: TNode<RawPtrT>, right: TNode<IntPtrT>) -> TNode<RawPtrT> {
        Self::ReinterpretCast::<RawPtrT>(
            this,
            Self::IntPtrSub(this, TNode::<WordT>::new_T::<RawPtrT>(left), TNode::<WordT>::new_T::<IntPtrT>(right))
                .to_Node_ptr(),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn RawPtrSub_TNode_RawPtrT(
        this: *mut Self,
        left: TNode<RawPtrT>,
        right: TNode<RawPtrT>,
    ) -> TNode<IntPtrT> {
        Self::Signed(
            this,
            Self::IntPtrSub(this, TNode::<WordT>::new_T::<RawPtrT>(left), TNode::<WordT>::new_T::<RawPtrT>(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn WordShr_TNode_IntPtrT(this: *mut Self, value: TNode<IntPtrT>, shift: i32) -> TNode<IntPtrT> {
        Self::UncheckedCast::<WordT, IntPtrT>(this, Self::WordShr(this, TNode::<WordT>::new_T::<IntPtrT>(value), shift))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn WordSar_TNode_IntPtrT_i32(this: *mut Self, value: TNode<IntPtrT>, shift: i32) -> TNode<IntPtrT> {
        Self::UncheckedCast::<WordT, IntPtrT>(this, Self::WordSar(this, TNode::<WordT>::new_T::<IntPtrT>(value), shift))
    }

    #[inline]
    pub unsafe fn Word32And(this: *mut Self, left: TNode<Word32T>, right: i32) -> TNode<Word32T> {
        Self::Word32And_TNode_Word32T(this, left, TNode::<Word32T>::new_T::<Int32T>(Self::Int32Constant(this, right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Shl(this: *mut Self, left: TNode<Int32T>, right: i32) -> TNode<Int32T> {
        Self::Word32Shl_TNode_Int32T(this, left, Self::Int32Constant(this, right))
    }

    #[inline]
    pub unsafe fn Word32Equal(this: *mut Self, left: TNode<Word32T>, right: i32) -> TNode<BoolT> {
        Self::Word32Equal_TNode_Word32T(this, left, TNode::<Word32T>::new_T::<Int32T>(Self::Int32Constant(this, right)))
    }

    /// A specialized version of TailCallBuiltin for builtins with JS linkage.
    /// The JS arguments (including receiver) must already be on the stack.
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn TailCallJSBuiltin(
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
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::compiler_TailCallStub_CallInterfaceDescriptor_ref_TNode_Code_TNode_Ob_5b46d::<
            Object,
            Object,
            Int32T,
            JSDispatchHandleT,
        >(this, &callable.descriptor(), target, context, function, new_target, arg_count, dispatch_handle);
    }

    #[inline]
    pub unsafe fn state(this: *mut Self) -> *mut CodeAssemblerState { (*this).state_ }
}

/// TODO(solanes, v8:6949): this class should be merged into
/// TypedCodeAssemblerVariable. It's required to be separate for
/// CodeAssemblerVariableLists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerVariable {
    pub impl_: *mut CodeAssemblerVariable_Impl,
    pub state_: *mut CodeAssemblerState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerVariable_ImplComparator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedCodeAssemblerVariable<T> {
    pub base: CodeAssemblerVariable,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> rt::Destroy for TypedCodeAssemblerVariable<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedCodeAssemblerVariable<T>) { TypedCodeAssemblerVariable::<T>::dtor(this) }
}

impl<T: Copy> TypedCodeAssemblerVariable<T> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeAssemblerVariable::dtor(this as *mut CodeAssemblerVariable); }

    #[inline]
    pub unsafe fn ctor_T<const N: u8>(this: *mut Self, initial_value: TNode<T>, assembler: *mut CodeAssembler) {
        CodeAssemblerVariable::ctor_Node_ptr(
            this as *mut CodeAssemblerVariable,
            assembler,
            N,
            initial_value.to_Node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor<const N: u8>(this: *mut Self, assembler: *mut CodeAssembler) {
        CodeAssemblerVariable::ctor(this as *mut CodeAssemblerVariable, assembler, N);
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> TNode<T> {
        TNode::<T>::UncheckedCast(CodeAssemblerVariable::value(this as *const CodeAssemblerVariable))
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: TNode<T>) {
        CodeAssemblerVariable::Bind(this as *mut CodeAssemblerVariable, value.to_Node_ptr());
    }
}

pub type TypedCodeAssemblerVariable_67d7 =
    TypedCodeAssemblerVariable<internal_Union_e13b5<FixedArray, ForInEnumeratorHolder>>;

pub type TypedCodeAssemblerVariable_Union_FixedArray_PropertyArray =
    TypedCodeAssemblerVariable<internal_Union_e13b5<FixedArray, PropertyArray>>;

pub type TypedCodeAssemblerVariable_Union_Null_JSArray =
    TypedCodeAssemblerVariable<internal_Union_e13b5<Null, JSArray>>;

pub type TypedCodeAssemblerVariable_Number = TypedCodeAssemblerVariable<internal_Union_e13b5<Smi, HeapNumber>>;

pub type TypedCodeAssemblerVariable_Union_Undefined_JSObject =
    TypedCodeAssemblerVariable<internal_Union_e13b5<Undefined, JSObject>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerLabel {
    pub bound_: bool,
    pub merge_count_: usize,
    pub state_: *mut CodeAssemblerState,
    pub label_: *mut RawMachineLabel,
    /// Map of variables that need to be merged to their phi nodes (or placeholders
    /// for those phis).
    pub variable_phis_: map_Impl_ptr_Node_ptr_ImplComparator,
    /// Map of variables to the list of value nodes that have been added from each
    /// merge path in their order of merging.
    pub variable_merges_: map_Impl_ptr_e5d5,
}

impl rt::Destroy for CodeAssemblerLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeAssemblerLabel) { CodeAssemblerLabel::dtor(this) }
}

pub type CodeAssemblerLabel_Type = u32;
impl CodeAssemblerLabel {
    pub const kDeferred: CodeAssemblerLabel_Type = 0;
    pub const kNonDeferred: CodeAssemblerLabel_Type = 1;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, assembler: *mut CodeAssembler, type_: CodeAssemblerLabel_Type) {
        Self::ctor_usize(this, assembler, 0, std::ptr::null::<*mut CodeAssemblerVariable>(), type_);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ctor_ZoneVector_CodeAssemblerVariable_ptr_ref(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        merged_variables: *const ZoneVector<*mut CodeAssemblerVariable>,
        type_: CodeAssemblerLabel_Type,
    ) {
        Self::ctor_usize(
            this,
            assembler,
            ZoneVector::<*mut CodeAssemblerVariable>::size(merged_variables),
            ZoneVector::<*mut CodeAssemblerVariable>::op_index_const(merged_variables, 0),
            type_,
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ctor_initializer_list_CodeAssemblerVariable_ptr(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        vars: initializer_list<*mut CodeAssemblerVariable>,
        type_: CodeAssemblerLabel_Type,
    ) {
        Self::ctor_usize(this, assembler, vars.size(), vars.begin(), type_);
    }

    #[inline]
    pub unsafe fn ctor_CodeAssemblerVariable_ptr(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        merged_variable: *mut CodeAssemblerVariable,
        type_: CodeAssemblerLabel_Type,
    ) {
        Self::ctor_usize(this, assembler, 1, &raw const merged_variable, type_);
    }

    #[inline]
    pub unsafe fn is_bound(this: *const Self) -> bool { (*this).bound_ }

    #[inline]
    pub unsafe fn is_used(this: *const Self) -> bool { (*this).merge_count_ != 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerParameterizedLabelBase {
    pub state_: *mut CodeAssemblerState,
    pub phi_inputs_: vector_vector_Node_ptr,
    pub phi_nodes_: __Cr_vector_Node_ptr_6063a,
    pub plain_label_: CodeAssemblerLabel,
}

impl CodeAssemblerParameterizedLabelBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeAssemblerLabel::dtor(&raw mut (*this).plain_label_);
        __Cr_vector_Node_ptr_6063a::__Cr_dtor_6810b(&raw mut (*this).phi_nodes_);
        vector_vector_Node_ptr::__Cr_dtor_ac359(&raw mut (*this).phi_inputs_);
    }

    #[inline]
    pub unsafe fn is_used(this: *const Self) -> bool { CodeAssemblerLabel::is_used(&raw const (*this).plain_label_) }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, assembler: *mut CodeAssembler, arity: usize, type_: CodeAssemblerLabel_Type) {
        (*this).state_ = CodeAssembler::state(assembler);
        vector_vector_Node_ptr::__Cr_ctor_usize_7f8b1(&raw mut (*this).phi_inputs_, arity);
        (*this).phi_nodes_ = __Cr_vector_Node_ptr_6063a::new();
        CodeAssemblerLabel::ctor(&raw mut (*this).plain_label_, assembler, type_);
    }

    #[inline]
    pub unsafe fn plain_label(this: *mut Self) -> *mut CodeAssemblerLabel { &raw mut (*this).plain_label_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerExceptionHandlerLabel {
    pub base: CodeAssemblerParameterizedLabelBase,
}

impl CodeAssemblerExceptionHandlerLabel {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeAssemblerParameterizedLabelBase::dtor(this as *mut CodeAssemblerParameterizedLabelBase);
    }

    pub const kArity: usize = 1;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, assembler: *mut CodeAssembler, type_: CodeAssemblerLabel_Type) {
        CodeAssemblerParameterizedLabelBase::ctor(
            this as *mut CodeAssemblerParameterizedLabelBase,
            assembler,
            Self::kArity,
            type_,
        );
    }

    #[inline]
    pub unsafe fn AddInputs(this: *mut Self, inputs: TNode<JSAny>) {
        {
            let mut t_2 = rt::room!([*mut Node; 1]);
            rt::temp!(t_1, __Cr_vector_Node_ptr_6063a);
            __Cr_vector_Node_ptr_6063a::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<*mut Node> {
                    __begin_: {
                        t_2 = [inputs.to_Node_ptr()];
                        &raw const t_2
                    } as *const *mut Node,
                    __size_: 1,
                },
            );
            CodeAssemblerParameterizedLabelBase::AddInputs(
                this as *mut CodeAssemblerParameterizedLabelBase,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn CreatePhis(this: *mut Self, results: *mut TNode<JSAny>) {
        let phi_nodes: *const __Cr_vector_Node_ptr_6063a = {
            let mut t_2 = rt::room!([MachineRepresentation; 1]);
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<u8> {
                    __begin_: {
                        t_2 = [PhiMachineRepresentationOf_JSAny];
                        &raw const t_2
                    } as *const MachineRepresentation,
                    __size_: 1,
                },
            );
            CodeAssemblerParameterizedLabelBase::CreatePhis(
                this as *mut CodeAssemblerParameterizedLabelBase,
                t_1.live(),
            )
        };
        let mut it = __Cr_vector_Node_ptr_6063a::begin_const(phi_nodes);
        Self::AssignPhi_JSAny(
            results,
            *__wrap_iter::<*const *mut Node>::__Cr_op_post_inc_i32_051b7(&raw mut it, 0).op_deref(),
        );
    }

    #[inline]
    pub unsafe fn AssignPhi_JSAny(result: *mut TNode<JSAny>, phi: *mut Node) {
        if !phi.is_null() {
            *result = TNode::<JSAny>::UncheckedCast(phi);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerState {
    pub raw_assembler_: unique_ptr_RawMachineAssembler,
    pub kind_: CodeKind,
    pub name_: *const i8,
    pub builtin_: Builtin,
    pub code_generated_: bool,
    pub variables_: ZoneSet_Impl_ptr_ImplComparator,
    pub call_prologue_: __Cr_function_fn_d0930,
    pub call_epilogue_: __Cr_function_fn_d0930,
    pub exception_handler_labels_: vector_a344,
    pub next_variable_id_: u32,
    pub jsgraph_: *mut JSGraph,
    /// Only used by CodeStubAssembler builtins.
    pub macro_call_stack_: vector_pair_const_i8_ptr_i32,
}

impl CodeAssemblerState {
    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name_ }

    #[inline]
    pub unsafe fn NextVariableId(this: *mut Self) -> u32 {
        let v_1 = (*this).next_variable_id_;
        (*this).next_variable_id_ = v_1.wrapping_add(1);
        v_1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedExceptionHandler {
    pub has_handler_: bool,
    pub assembler_: *mut CodeAssembler,
    pub compatibility_label_: *mut CodeAssemblerLabel,
    pub label_: __Cr_unique_ptr_8f9f_18f9f,
    pub exception_: *mut TypedCodeAssemblerVariable<Object>,
}

impl rt::Destroy for ScopedExceptionHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedExceptionHandler) { ScopedExceptionHandler::dtor(this) }
}
