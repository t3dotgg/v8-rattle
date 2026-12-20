// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.cc, src/compiler/code-assembler.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{MB, kSmiShiftSize};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__thread::this_thread::yield_;
use crate::lib::source_location::{__Cr_source_location___impl_value_00299, source_location};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{CmpEQImpl_i32_usize, V8_Fatal};
use crate::src::base::macros::{bit_cast_i32_u32, bit_cast_isize_usize};
use crate::src::base::platform::platform::OS;
use crate::src::base::small_vector::SmallVector_i32_8;
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::constants_table_builder::BuiltinsConstantsTableBuilder;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::compiler::{CompilationJob, OptimizedCompilationJob, TurbofanCompilationJob};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CallInterfaceDescriptor, JSTrampolineDescriptor, StaticCallInterfaceDescriptor_JSTrampolineDescriptor,
};
use crate::src::codegen::machine_type::{CanBeTaggedPointer, MachineRepresentation, MachineType, machine_representation};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::MachineSignature;
use crate::src::codegen::tnode::{
    MachineTypeOf_RawPtrT, PhiMachineRepresentationOf_JSAny, PhiMachineRepresentationOf_RawPtrT, TNode_0ae0,
    TNode_BoolT, TNode_Boolean, TNode_BytecodeArray, TNode_Code, TNode_Context, TNode_ExternalReference,
    TNode_Float16RawBitsT, TNode_Float32T, TNode_Float64T, TNode_HeapNumber, TNode_HeapObject, TNode_I8x16T,
    TNode_Int32T, TNode_Int64T, TNode_IntPtrT, TNode_IntegralT, TNode_JSAny, TNode_JSDispatchHandleT, TNode_JSFunction,
    TNode_Map, TNode_MaybeObject, TNode_Number, TNode_Object, TNode_PairT_Int32T_BoolT, TNode_PairT_Int64T_BoolT,
    TNode_PairT_IntPtrT_BoolT, TNode_PairT_Word32T_Word32T, TNode_RawPtrT, TNode_Smi, TNode_String_, TNode_TaggedIndex,
    TNode_Uint16T, TNode_Uint32T, TNode_Uint64T, TNode_Uint8T, TNode_UintPtrT, TNode_Word32T, TNode_Word64T,
    TNode_WordT,
};
use crate::src::common::globals::{
    AllocationType, BranchHint, GotoHint, SaveFPRegsMode, StubCallMode, branch_hint, goto_hint,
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
use crate::src::compiler::node_matchers::{
    HeapObjectMatcher, Int32Matcher, Int64Matcher, ValueMatcher_i32_27, ValueMatcher_isize_28,
};
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::raw_machine_assembler::{RawMachineAssembler, RawMachineLabel};
use crate::src::compiler::turbofan_graph::{GraphDecorator, TFGraph};
use crate::src::compiler::write_barrier_kind::{
    WriteBarrierKind, kAssertNoWriteBarrier, kEphemeronKeyWriteBarrier, kFullWriteBarrier, kMapWriteBarrier,
    kNoWriteBarrier, kTrustedPointerWriteBarrier,
};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::flags::{Flags_Property_u8, base_Flags_Flag_u32_e813d};
use crate::src::copies::base::logging::{CmpEQImpl_Status_Status, CmpEQImpl_i32_isize};
use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_const_Node_ptr_ptr_0b575;
use crate::src::copies::lib::__memory::allocator::allocator_i32;
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_922a, unique_ptr_8f9f, unique_ptr_RawMachineAssembler, unique_ptr_TurbofanCompilationJob,
};
use crate::src::copies::lib::__optional::optional::{
    optional_MachineType, optional_TNode_JSDispatchHandleT, optional_TNode_Object,
};
use crate::src::copies::lib::__tree::{__tree_const_iterator_Impl_ptr_eb42, op_ne___tree_const_iterator_Impl_ptr_eb42_ref};
use crate::src::copies::lib::__utility::pair::{
    get_0_InstanceType_8a50, get_1_InstanceType_ff84, make_pair_MachineType_7a4e, make_pair_MachineType_TNode_RawPtrT,
    pair_MachineType_0b8e, pair_MachineType_Node_ptr, pair_MachineType_TNode_RawPtrT, pair_const_i8_ptr_i32,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_Node_ptr_6063a, vector_MachineRepresentation, vector_a344, vector_pair_const_i8_ptr_i32,
    vector_vector_Node_ptr,
};
use crate::src::copies::lib::deque::deque_0f0e;
use crate::src::copies::lib::initializer_list::{
    initializer_list_MachineRepresentation, initializer_list_Node_ptr, initializer_list_TNode_Object,
    initializer_list_a159, initializer_list_pair_MachineType_Node_ptr,
};
use crate::src::copies::lib::map::{
    __map_iterator_9546, __map_iterator_f568, map_Impl_ptr_Node_ptr_ImplComparator, map_Impl_ptr_e5d5,
    op_ne___map_iterator_9546_ref, op_ne___map_iterator_f568_ref,
};
use crate::src::copies::lib::set::set_Impl_ptr_7e4c;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::isolate_data_fields::{IsolateFieldId, isolate_field_id};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{Handle_Code, Handle_HeapNumber, Handle_HeapObject, Handle_Object, Handle_String_};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::logging::counters::Counters;
use crate::src::numbers::conversions::DoubleToSmiInteger;
use crate::src::objects::casting::{Cast_HeapObject_Boolean_Handle, Cast_HeapObject_Object_Handle, Cast_Smi_Object_Tagged};
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::objects::heap_object::IsInstructionStream;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::ZoneSet_Impl_ptr_ImplComparator;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::lib::initializer_list::initializer_list_CodeAssemblerVariable_ptr;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::base::macros::bit_cast_i32_i32;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::codegen::tnode::TNode_ExternalPointerHandleT;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::compiler::code_assembler::CodeAssembler_CheckedNode_Object_0_1;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::zone::zone_containers::ZoneVector_CodeAssemblerVariable_ptr;

impl CodeAssemblerState {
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
                base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
                Flags_Property_u8::new_Property(Operator::kNoProperties),
                stub_call_mode::kCallCodeObject,
            ),
            kind,
            name,
            builtin,
        );
    }

    pub unsafe fn ctor(
        this: *mut Self,
        mut isolate: *mut Isolate,
        mut zone: *mut Zone,
        call_descriptor: *mut CallDescriptor,
        kind: CodeKind,
        name: *const i8,
        builtin: Builtin,
    ) {
        let p_1 = rt::operator_new(size_of::<RawMachineAssembler>()) as *mut RawMachineAssembler;
        RawMachineAssembler::ctor(
            p_1,
            isolate,
            Zone::New_TFGraph_Zone_ptr_ref(zone, &raw mut zone),
            call_descriptor,
            MachineType::PointerRepresentation(),
            InstructionSelector::SupportedMachineOperatorFlags(),
            InstructionSelector::AlignmentRequirements(),
        );
        (*this).raw_assembler_ = unique_ptr_RawMachineAssembler::new_633f(p_1);
        (*this).kind_ = kind;
        (*this).name_ = name;
        (*this).builtin_ = builtin;
        (*this).code_generated_ = false;
        ZoneSet_Impl_ptr_ImplComparator::ctor(&raw mut (*this).variables_, zone);
        (*this).call_prologue_ = __Cr_function_fn_d0930::new();
        (*this).call_epilogue_ = __Cr_function_fn_d0930::new();
        (*this).exception_handler_labels_ = vector_a344::new();
        (*this).next_variable_id_ = 0;
        (*this).jsgraph_ = Zone::New_JSGraph_c884(
            zone,
            &raw mut isolate,
            &mut RawMachineAssembler::graph((*this).raw_assembler_.op_arrow()),
            &mut RawMachineAssembler::common((*this).raw_assembler_.op_arrow()),
            &mut Zone::New_JSOperatorBuilder_Zone_ptr_ref(zone, &raw mut zone),
            &mut RawMachineAssembler::simplified((*this).raw_assembler_.op_arrow()),
            &mut RawMachineAssembler::machine((*this).raw_assembler_.op_arrow()),
        );
        (*this).macro_call_stack_ = vector_pair_const_i8_ptr_i32::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        vector_pair_const_i8_ptr_i32::dtor(&raw mut (*this).macro_call_stack_);
        vector_a344::dtor(&raw mut (*this).exception_handler_labels_);
        __Cr_function_fn_d0930::dtor(&raw mut (*this).call_epilogue_);
        __Cr_function_fn_d0930::dtor(&raw mut (*this).call_prologue_);
        ZoneSet_Impl_ptr_ImplComparator::dtor(&raw mut (*this).variables_);
        unique_ptr_RawMachineAssembler::dtor(&raw mut (*this).raw_assembler_);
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
        let decorator = Zone::New_BreakOnNodeDecorator_u32(zone, &mut (node_id as u32)) as *mut GraphDecorator;
        TFGraph::AddDecorator(graph, decorator);
    }

    pub unsafe fn RegisterCallGenerationCallbacks(
        this: *mut Self,
        call_prologue: *const __Cr_function_fn_d0930,
        call_epilogue: *const __Cr_function_fn_d0930,
    ) {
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
        let _cmp = CmpEQImpl_i32_usize(0, (*this).current_batch_zone_size_);
        rt::check!(_cmp, V8_Fatal, c"0 == current_batch_zone_size_");
        rt::check!(
            deque_0f0e::empty(&raw const (*this).main_thread_output_queue_),
            V8_Fatal,
            c"main_thread_output_queue_.empty()"
        );
        deque_0f0e::dtor(&raw mut (*this).main_thread_output_queue_);
    }

    pub unsafe fn CompileCode(this: *mut Self, isolate: *mut Isolate, mut job: unique_ptr_TurbofanCompilationJob) {
        let _job = rt::guard(&raw mut job);
        let kInputZoneBatchSize: usize = 1536 * MB as usize;
        let _cmp = CmpEQImpl_Status_Status(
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
            let _cmp = CmpEQImpl_Status_Status(
                CompilationJob::SUCCEEDED,
                OptimizedCompilationJob::ExecuteJob(
                    job.op_arrow() as *mut OptimizedCompilationJob,
                    Counters::runtime_call_stats(Isolate::counters(isolate)),
                    Isolate::main_thread_local_isolate(isolate),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"CompilationJob::SUCCEEDED == job->ExecuteJob(isolate->counters()->runtime_call_stats(), isolate->main_thread_local_isolate())");
            if !(*v8_flags.p()).turbo_profiling.to_bool() {
                deque_0f0e::push_back(&raw mut (*this).main_thread_output_queue_, &raw mut job);
            } else {
                // When profiling builtins for PGO, each builtin must be completely
                // generated one at a time (i.e. PrepareJob, ExecuteJob, and FinalizeJob)
                // instead of batched.
                Self::FinalizeJobOnMainThread(this, isolate, job.get());
            }
        }
    }

    pub unsafe fn FinalizeJobOnMainThread(this: *mut Self, isolate: *mut Isolate, job: *mut TurbofanCompilationJob) {
        let _cmp = CmpEQImpl_Status_Status(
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
            while !deque_0f0e::empty(&raw const (*this).main_thread_output_queue_) {
                Self::FinalizeJobOnMainThread(
                    this,
                    isolate,
                    (*deque_0f0e::front(&raw mut (*this).main_thread_output_queue_)).get(),
                );
                deque_0f0e::pop_front(&raw mut (*this).main_thread_output_queue_);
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

    pub unsafe fn UniqueInt32Constant(this: *mut Self, value: i32) -> TNode_Int32T {
        Self::UncheckedCast_Int32T(
            this,
            MachineGraph::UniqueInt32Constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn Int32Constant(this: *mut Self, value: i32) -> TNode_Int32T {
        Self::UncheckedCast_Int32T(this, MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, value))
    }

    pub unsafe fn UniqueInt64Constant(this: *mut Self, value: isize) -> TNode_Int64T {
        Self::UncheckedCast_Int64T(
            this,
            MachineGraph::UniqueInt64Constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn Int64Constant(this: *mut Self, value: isize) -> TNode_Int64T {
        Self::UncheckedCast_Int64T(this, MachineGraph::Int64Constant(Self::jsgraph(this) as *mut MachineGraph, value))
    }

    pub unsafe fn UniqueIntPtrConstant(this: *mut Self, value: isize) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT(
            this,
            MachineGraph::UniqueIntPtrConstant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn IntPtrConstant(this: *mut Self, value: isize) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT(this, MachineGraph::IntPtrConstant(Self::jsgraph(this) as *mut MachineGraph, value))
    }

    pub unsafe fn TaggedIndexConstant(this: *mut Self, value: isize) -> TNode_TaggedIndex {
        Self::UncheckedCast_TaggedIndex(
            this,
            MachineGraph::TaggedIndexConstant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn NumberConstant(this: *mut Self, value: f64) -> TNode_Number {
        let mut smi_value: i32 = 0;
        if DoubleToSmiInteger(value, &raw mut smi_value) {
            Self::UncheckedCast_Number_Smi(this, Self::SmiConstant(this, smi_value))
        } else {
            // We allocate the heap number constant eagerly at this point instead of
            // deferring allocation to code generation
            // (see AllocateAndInstallRequestedHeapNumbers) since that makes it easier
            // to generate constant lookups for embedded builtins.
            Self::UncheckedCast_Number_HeapNumber(
                this,
                Self::HeapConstantNoHole_HeapNumber(
                    this,
                    Factory::NewHeapNumberForCodeAssembler(Isolate::factory(Self::isolate(this)), value),
                ),
            )
        }
    }

    pub unsafe fn SmiConstant_Tagged_Smi(this: *mut Self, value: Tagged_Smi) -> TNode_Smi {
        Self::UncheckedCast_Smi_Smi(
            this,
            Self::BitcastWordToTaggedSigned(
                this,
                TNode_WordT::new_IntPtrT(Self::IntPtrConstant(this, value.base.ptr() as isize)),
            ),
        )
    }

    pub unsafe fn SmiConstant(this: *mut Self, value: i32) -> TNode_Smi {
        Self::SmiConstant_Tagged_Smi(this, Smi::FromInt(value))
    }

    pub unsafe fn CanonicalizeEmbeddedBuiltinsConstantIfNeeded(this: *mut Self, object: Handle_HeapObject) {
        let mut dummy_root: RootIndex = 0;
        let mut dummy_builtin: Builtin = 0;
        if Isolate::IsGeneratingEmbeddedBuiltins(Self::isolate(this))
            && !RootsTable::IsRootHandle_HeapObject(
                Isolate::roots_table(Self::isolate(this)),
                object,
                &raw mut dummy_root,
            )
            && !Builtins::IsBuiltinHandle(Isolate::builtins(Self::isolate(this)), object, &raw mut dummy_builtin)
            && !IsInstructionStream(object.op_deref())
        {
            BuiltinsConstantsTableBuilder::AddObject(
                Isolate::builtins_constants_table_builder(Self::isolate(this)),
                Handle_Object::new_HeapObject(object),
            );
        }
    }

    // This emits an untyped heap constant that is never a hole.
    pub unsafe fn UntypedHeapConstantNoHole(this: *mut Self, object: Handle_HeapObject) -> TNode_HeapObject {
        // jsgraph()->HeapConstantNoHole does a CHECK that it is in fact a hole
        // value.
        Self::CanonicalizeEmbeddedBuiltinsConstantIfNeeded(this, object);
        Self::UncheckedCast_HeapObject(this, JSGraph::HeapConstantNoHole(Self::jsgraph(this), object))
    }

    // This is used to emit untyped heap constants that can be a hole value.
    // Only use this if you really need to and cannot use *NoHole or *Hole.
    pub unsafe fn UntypedHeapConstantMaybeHole(this: *mut Self, object: Handle_HeapObject) -> TNode_HeapObject {
        Self::CanonicalizeEmbeddedBuiltinsConstantIfNeeded(this, object);
        Self::UncheckedCast_HeapObject(this, JSGraph::HeapConstantMaybeHole(Self::jsgraph(this), object))
    }

    // This is used to emit an untyped heap constant that can only be Hole values.
    pub unsafe fn UntypedHeapConstantHole(this: *mut Self, object: Handle_HeapObject) -> TNode_HeapObject {
        Self::CanonicalizeEmbeddedBuiltinsConstantIfNeeded(this, object);
        Self::UncheckedCast_HeapObject(this, JSGraph::HeapConstantHole(Self::jsgraph(this), object))
    }

    pub unsafe fn StringConstant(this: *mut Self, str_: *const i8) -> TNode_String_ {
        let internalized_string = Handle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeString(
            Self::factory(this) as *mut FactoryBase_Factory,
            string_view::__Cr_new_i8_ptr_1bb49(str_),
        ));
        Self::CanonicalizeEmbeddedBuiltinsConstantIfNeeded(this, Handle_HeapObject::new_String_(internalized_string));
        Self::UncheckedCast_String__String_(this, Self::HeapConstantNoHole_String_(this, internalized_string))
    }

    pub unsafe fn BooleanConstant(this: *mut Self, value: bool) -> TNode_Boolean {
        let object =
            FactoryBase_Factory::ToBoolean(Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory, value);
        Self::UncheckedCast_Boolean(
            this,
            JSGraph::HeapConstantNoHole(
                Self::jsgraph(this),
                Cast_HeapObject_Boolean_Handle(object, SourceLocation::CurrentIfDebug()),
            ),
        )
    }

    pub unsafe fn ExternalConstant(this: *mut Self, address: ExternalReference) -> TNode_ExternalReference {
        Self::UncheckedCast_ExternalReference(
            this,
            RawMachineAssembler::ExternalConstant(Self::raw_assembler(this), address),
        )
    }

    pub unsafe fn IsolateField(this: *mut Self, id: IsolateFieldId) -> TNode_ExternalReference {
        Self::ExternalConstant(this, ExternalReference::Create_IsolateFieldId(id))
    }

    pub unsafe fn Float32Constant(this: *mut Self, value: f64) -> TNode_Float32T {
        Self::UncheckedCast_Float32T(
            this,
            MachineGraph::Float32Constant(Self::jsgraph(this) as *mut MachineGraph, value as f32),
        )
    }

    pub unsafe fn Float64Constant(this: *mut Self, value: f64) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn Float64Constant_Float64(this: *mut Self, value: Float64) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            MachineGraph::Float64Constant_Float64(Self::jsgraph(this) as *mut MachineGraph, value),
        )
    }

    pub unsafe fn IsMapOffsetConstant(this: *mut Self, node: *mut Node) -> bool {
        RawMachineAssembler::IsMapOffsetConstant(Self::raw_assembler(this), node)
    }

    pub unsafe fn TryToInt32Constant(this: *mut Self, node: TNode_IntegralT, out_value: *mut i32) -> bool {
        let m = Int64Matcher::new(node.to_Node_ptr());
        if ValueMatcher_isize_28::HasResolvedValue(&raw const m.base)
            && Int64Matcher::IsInRange(&raw const m, &(i32::MIN as isize), &(i32::MAX as isize))
        {
            *out_value = *ValueMatcher_isize_28::ResolvedValue(&raw const m.base) as i32;
            return true;
        }
        let m = Int32Matcher::new(node.to_Node_ptr());
        if m.base.HasResolvedValue() {
            *out_value = *ValueMatcher_i32_27::ResolvedValue(&raw const m.base);
            return true;
        }
        false
    }

    pub unsafe fn TryToInt64Constant(this: *mut Self, node: TNode_IntegralT, out_value: *mut isize) -> bool {
        let m = Int64Matcher::new(node.to_Node_ptr());
        if ValueMatcher_isize_28::HasResolvedValue(&raw const m.base) {
            *out_value = *ValueMatcher_isize_28::ResolvedValue(&raw const m.base);
        }
        ValueMatcher_isize_28::HasResolvedValue(&raw const m.base)
    }

    pub unsafe fn TryToSmiConstant(this: *mut Self, tnode: TNode_Smi, out_value: *mut Tagged_Smi) -> bool {
        let mut node: *mut Node = tnode.to_Node_ptr();
        if Node::opcode(node) as i32 == IrOpcode::kBitcastWordToTaggedSigned as i32 {
            node = Node::InputAt(node, 0);
        }
        Self::TryToSmiConstant_TNode_IntegralT(
            this,
            TNode_IntegralT::new_IntPtrT(Self::ReinterpretCast_IntPtrT(this, tnode.to_Node_ptr())),
            out_value,
        )
    }

    pub unsafe fn TryToSmiConstant_TNode_IntegralT(
        this: *mut Self,
        node: TNode_IntegralT,
        out_value: *mut Tagged_Smi,
    ) -> bool {
        let m = Int64Matcher::new(node.to_Node_ptr());
        if ValueMatcher_isize_28::HasResolvedValue(&raw const m.base) {
            let value = *ValueMatcher_isize_28::ResolvedValue(&raw const m.base);
            let _cmp = CmpEQImpl_i32_isize(0, value & ((1 << kSmiShiftSize) - 1));
            rt::check!(_cmp, V8_Fatal, c"0 == value & ((static_cast<intptr_t>(1) << kSmiShiftSize) - 1)");
            *out_value = Tagged_Smi::new_usize(value as usize);
            return true;
        }
        false
    }

    pub unsafe fn TryToIntPtrConstant(this: *mut Self, tnode: TNode_Smi, out_value: *mut isize) -> bool {
        let mut node: *mut Node = tnode.to_Node_ptr();
        if Node::opcode(node) as i32 == IrOpcode::kBitcastWordToTaggedSigned as i32
            || Node::opcode(node) as i32 == IrOpcode::kBitcastWordToTagged as i32
        {
            node = Node::InputAt(node, 0);
        }
        Self::TryToIntPtrConstant_TNode_IntegralT(
            this,
            TNode_IntegralT::new_IntPtrT(Self::ReinterpretCast_IntPtrT(this, tnode.to_Node_ptr())),
            out_value,
        )
    }

    pub unsafe fn TryToIntPtrConstant_TNode_IntegralT(
        this: *mut Self,
        node: TNode_IntegralT,
        out_value: *mut isize,
    ) -> bool {
        let m = Int64Matcher::new(node.to_Node_ptr());
        if ValueMatcher_isize_28::HasResolvedValue(&raw const m.base) {
            *out_value = *ValueMatcher_isize_28::ResolvedValue(&raw const m.base);
        }
        ValueMatcher_isize_28::HasResolvedValue(&raw const m.base)
    }

    pub unsafe fn IsUndefinedConstant(this: *mut Self, node: TNode_Object) -> bool {
        let m = HeapObjectMatcher::new(node.to_Node_ptr());
        HeapObjectMatcher::Is(
            &raw const m,
            &Handle_HeapObject::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory,
            )),
        )
    }

    pub unsafe fn IsNullConstant(this: *mut Self, node: TNode_Object) -> bool {
        let m = HeapObjectMatcher::new(node.to_Node_ptr());
        HeapObjectMatcher::Is(
            &raw const m,
            &Handle_HeapObject::new_Null(FactoryBase_Factory::null_value(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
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

    pub unsafe fn GetJSContextParameter(this: *mut Self) -> TNode_Context {
        let call_descriptor = RawMachineAssembler::call_descriptor(Self::raw_assembler(this));
        Self::Parameter_Context(
            this,
            Linkage::GetJSCallContextParamIndex(CallDescriptor::JSParameterCount(call_descriptor) as i32),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_00299.p() }),
        )
    }

    pub unsafe fn GetJSDispatchHandleParameter(this: *mut Self) -> TNode_JSDispatchHandleT {
        let call_descriptor = RawMachineAssembler::call_descriptor(Self::raw_assembler(this));
        // In JS call descriptors, implicit register parameters (new.target, argc,
        // dispatch_handle, context) are indexed immediately after the formal JS stack
        // parameters (0 .. JSParameterCount() - 1).
        Self::UncheckedParameter_JSDispatchHandleT(
            this,
            Linkage::GetJSCallDispatchHandleParamIndex(CallDescriptor::JSParameterCount(call_descriptor) as i32),
        )
    }

    pub unsafe fn IsAtStart(this: *const Self) -> bool { RawMachineAssembler::IsAtStart(Self::raw_assembler(this)) }

    pub unsafe fn HasDynamicJSParameterCount(this: *mut Self) -> bool {
        !RawMachineAssembler::dynamic_js_parameter_count(Self::raw_assembler(this)).is_null()
    }

    pub unsafe fn DynamicJSParameterCount(this: *mut Self) -> TNode_Uint16T {
        Self::UncheckedCast_Uint16T(this, RawMachineAssembler::dynamic_js_parameter_count(Self::raw_assembler(this)))
    }

    pub unsafe fn SetDynamicJSParameterCount(this: *mut Self, parameter_count: TNode_Uint16T) {
        RawMachineAssembler::set_dynamic_js_parameter_count(Self::raw_assembler(this), parameter_count.to_Node_ptr());
    }

    pub unsafe fn Return_TNode_Object(this: *mut Self, value: TNode_Object) {
        RawMachineAssembler::Return(Self::raw_assembler(this), value.to_Node_ptr());
    }

    pub unsafe fn Return_TNode_Object_TNode_Object(this: *mut Self, value1: TNode_Object, value2: TNode_Object) {
        RawMachineAssembler::Return_Node_ptr_Node_ptr(
            Self::raw_assembler(this),
            value1.to_Node_ptr(),
            value2.to_Node_ptr(),
        );
    }

    pub unsafe fn Return_TNode_Object_TNode_Object_TNode_Object(
        this: *mut Self,
        value1: TNode_Object,
        value2: TNode_Object,
        value3: TNode_Object,
    ) {
        RawMachineAssembler::Return_Node_ptr_Node_ptr_Node_ptr(
            Self::raw_assembler(this),
            value1.to_Node_ptr(),
            value2.to_Node_ptr(),
            value3.to_Node_ptr(),
        );
    }

    pub unsafe fn Return_TNode_Int32T(this: *mut Self, value: TNode_Int32T) {
        RawMachineAssembler::Return(Self::raw_assembler(this), value.to_Node_ptr());
    }

    pub unsafe fn Return_TNode_Uint32T(this: *mut Self, value: TNode_Uint32T) {
        RawMachineAssembler::Return(Self::raw_assembler(this), value.to_Node_ptr());
    }

    pub unsafe fn Return(this: *mut Self, value: TNode_WordT) {
        RawMachineAssembler::Return(Self::raw_assembler(this), value.to_Node_ptr());
    }

    pub unsafe fn Return_TNode_Float32T(this: *mut Self, value: TNode_Float32T) {
        RawMachineAssembler::Return(Self::raw_assembler(this), value.to_Node_ptr());
    }

    pub unsafe fn Return_TNode_Float64T(this: *mut Self, value: TNode_Float64T) {
        RawMachineAssembler::Return(Self::raw_assembler(this), value.to_Node_ptr());
    }

    pub unsafe fn Return_TNode_WordT(this: *mut Self, value1: TNode_WordT, value2: TNode_WordT) {
        RawMachineAssembler::Return_Node_ptr_Node_ptr(
            Self::raw_assembler(this),
            value1.to_Node_ptr(),
            value2.to_Node_ptr(),
        );
    }

    pub unsafe fn Return_TNode_Word32T_TNode_Word32T(this: *mut Self, value1: TNode_Word32T, value2: TNode_Word32T) {
        RawMachineAssembler::Return_Node_ptr_Node_ptr(
            Self::raw_assembler(this),
            value1.to_Node_ptr(),
            value2.to_Node_ptr(),
        );
    }

    pub unsafe fn Return_TNode_WordT_TNode_Object(this: *mut Self, value1: TNode_WordT, value2: TNode_Object) {
        RawMachineAssembler::Return_Node_ptr_Node_ptr(
            Self::raw_assembler(this),
            value1.to_Node_ptr(),
            value2.to_Node_ptr(),
        );
    }

    pub unsafe fn Return_TNode_Word32T_TNode_Object(this: *mut Self, value1: TNode_Word32T, value2: TNode_Object) {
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

    pub unsafe fn ReturnIf(this: *mut Self, condition: TNode_BoolT, value: TNode_Object) {
        let mut if_return = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_return, this, CodeAssemblerLabel::kNonDeferred);
        let _if_return = rt::guard(&raw mut if_return);
        let mut if_continue = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_continue, this, CodeAssemblerLabel::kNonDeferred);
        let _if_continue = rt::guard(&raw mut if_continue);
        Self::Branch_TNode_IntegralT(
            this,
            TNode_IntegralT::new_BoolT(condition),
            &raw mut if_return,
            &raw mut if_continue,
            branch_hint::kNone,
        );
        Self::Bind(this, &raw mut if_return);
        Self::Return_TNode_Object(this, value);
        Self::Bind(this, &raw mut if_continue);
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

    pub unsafe fn StaticAssert(this: *mut Self, value: TNode_BoolT, source: *const i8) {
        RawMachineAssembler::StaticAssert(Self::raw_assembler(this), value.to_Node_ptr(), source);
    }

    pub unsafe fn SetSourcePosition(this: *mut Self, file: *const i8, line: i32) {
        RawMachineAssembler::SetCurrentExternalSourcePosition(
            Self::raw_assembler(this),
            pair_const_i8_ptr_i32::new_i8_ptr_ref_i32_ref_0(file, line),
        );
    }

    pub unsafe fn PushSourcePosition(this: *mut Self) {
        let position = RawMachineAssembler::GetCurrentExternalSourcePosition(Self::raw_assembler(this));
        vector_pair_const_i8_ptr_i32::__Cr_push_back_pair_const_i8_ptr_i32_ref_1f5cf(
            &raw mut (*(*this).state_).macro_call_stack_,
            &raw const position,
        );
    }

    pub unsafe fn PopSourcePosition(this: *mut Self) {
        vector_pair_const_i8_ptr_i32::pop_back(&raw mut (*(*this).state_).macro_call_stack_);
    }

    pub unsafe fn GetMacroSourcePositionStack(this: *const Self) -> *const vector_pair_const_i8_ptr_i32 {
        &raw const (*(*this).state_).macro_call_stack_
    }

    pub unsafe fn Bind(this: *mut Self, label: *mut CodeAssemblerLabel) { CodeAssemblerLabel::Bind(label); }

    pub unsafe fn LoadFramePointer(this: *mut Self) -> TNode_RawPtrT {
        Self::UncheckedCast_RawPtrT(this, RawMachineAssembler::LoadFramePointer(Self::raw_assembler(this)))
    }

    pub unsafe fn LoadParentFramePointer(this: *mut Self) -> TNode_RawPtrT {
        Self::UncheckedCast_RawPtrT(this, RawMachineAssembler::LoadParentFramePointer(Self::raw_assembler(this)))
    }

    pub unsafe fn LoadStackPointer(this: *mut Self) -> TNode_RawPtrT {
        Self::UncheckedCast_RawPtrT(this, RawMachineAssembler::LoadStackPointer(Self::raw_assembler(this)))
    }

    pub unsafe fn SetStackPointer(this: *mut Self, ptr: TNode_RawPtrT) {
        RawMachineAssembler::SetStackPointer(Self::raw_assembler(this), ptr.to_Node_ptr());
    }

    pub unsafe fn LoadTaggedFromRootRegister(this: *mut Self, offset: TNode_IntPtrT) -> TNode_Object {
        Self::BitcastWordToTagged(this, TNode_WordT::new_RawPtrT(Self::LoadPointerFromRootRegister(this, offset)))
    }

    pub unsafe fn LoadPointerFromRootRegister(this: *mut Self, offset: TNode_IntPtrT) -> TNode_RawPtrT {
        Self::UncheckedCast_RawPtrT(
            this,
            Self::Load_Node_ptr(
                this,
                MachineType::IntPtr(),
                RawMachineAssembler::LoadRootRegister(Self::raw_assembler(this)),
                offset.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn LoadUint8FromRootRegister(this: *mut Self, offset: TNode_IntPtrT) -> TNode_Uint8T {
        Self::UncheckedCast_Uint8T(
            this,
            Self::Load_Node_ptr(
                this,
                MachineType::Uint8(),
                RawMachineAssembler::LoadRootRegister(Self::raw_assembler(this)),
                offset.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn StackSlotPtr(this: *mut Self, size: i32, alignment: i32) -> TNode_RawPtrT {
        Self::UncheckedCast_RawPtrT(this, RawMachineAssembler::StackSlot(Self::raw_assembler(this), size, alignment))
    }

    pub unsafe fn Float32Add(this: *mut Self, a: TNode_Float32T, b: TNode_Float32T) -> TNode_Float32T {
        Self::UncheckedCast_Float32T(
            this,
            RawMachineAssembler::Float32Add(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32Equal(this: *mut Self, a: TNode_Float32T, b: TNode_Float32T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Float32Equal(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32GreaterThan(this: *mut Self, a: TNode_Float32T, b: TNode_Float32T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Float32GreaterThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32GreaterThanOrEqual(this: *mut Self, a: TNode_Float32T, b: TNode_Float32T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Float32GreaterThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32LessThan(this: *mut Self, a: TNode_Float32T, b: TNode_Float32T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Float32LessThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32LessThanOrEqual(this: *mut Self, a: TNode_Float32T, b: TNode_Float32T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Float32LessThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32Mul(this: *mut Self, a: TNode_Float32T, b: TNode_Float32T) -> TNode_Float32T {
        Self::UncheckedCast_Float32T(
            this,
            RawMachineAssembler::Float32Mul(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32Sub(this: *mut Self, a: TNode_Float32T, b: TNode_Float32T) -> TNode_Float32T {
        Self::UncheckedCast_Float32T(
            this,
            RawMachineAssembler::Float32Sub(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Add(this: *mut Self, a: TNode_Float64T, b: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64Add(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Atan2(this: *mut Self, a: TNode_Float64T, b: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64Atan2(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Div(this: *mut Self, a: TNode_Float64T, b: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64Div(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Equal(this: *mut Self, a: TNode_Float64T, b: TNode_Float64T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Float64Equal(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64GreaterThan(this: *mut Self, a: TNode_Float64T, b: TNode_Float64T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Float64GreaterThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64GreaterThanOrEqual(this: *mut Self, a: TNode_Float64T, b: TNode_Float64T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Float64GreaterThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64InsertHighWord32(this: *mut Self, a: TNode_Float64T, b: TNode_Word32T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64InsertHighWord32(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64InsertLowWord32(this: *mut Self, a: TNode_Float64T, b: TNode_Word32T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64InsertLowWord32(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64LessThan(this: *mut Self, a: TNode_Float64T, b: TNode_Float64T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Float64LessThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64LessThanOrEqual(this: *mut Self, a: TNode_Float64T, b: TNode_Float64T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Float64LessThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Max(this: *mut Self, a: TNode_Float64T, b: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64Max(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Min(this: *mut Self, a: TNode_Float64T, b: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64Min(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Mod(this: *mut Self, a: TNode_Float64T, b: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64Mod(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Mul(this: *mut Self, a: TNode_Float64T, b: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64Mul(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64NotEqual(this: *mut Self, a: TNode_Float64T, b: TNode_Float64T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Float64NotEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Pow(this: *mut Self, a: TNode_Float64T, b: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64Pow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Sub(this: *mut Self, a: TNode_Float64T, b: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64Sub(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn I8x16Eq(this: *mut Self, a: TNode_I8x16T, b: TNode_I8x16T) -> TNode_I8x16T {
        Self::UncheckedCast_I8x16T(
            this,
            RawMachineAssembler::I8x16Eq(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32Add_TNode_Word32T(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
            this,
            RawMachineAssembler::Int32Add(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32AddWithOverflow(this: *mut Self, a: TNode_Int32T, b: TNode_Int32T) -> TNode_PairT_Int32T_BoolT {
        Self::UncheckedCast_PairT_Int32T_BoolT(
            this,
            RawMachineAssembler::Int32AddWithOverflow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32Div(this: *mut Self, a: TNode_Int32T, b: TNode_Int32T) -> TNode_Int32T {
        Self::UncheckedCast_Int32T(
            this,
            RawMachineAssembler::Int32Div(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32GreaterThan(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Int32GreaterThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32GreaterThanOrEqual(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Int32GreaterThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32LessThan(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Int32LessThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32LessThanOrEqual(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Int32LessThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32Mod(this: *mut Self, a: TNode_Int32T, b: TNode_Int32T) -> TNode_Int32T {
        Self::UncheckedCast_Int32T(
            this,
            RawMachineAssembler::Int32Mod(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32Mul_TNode_Word32T(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
            this,
            RawMachineAssembler::Int32Mul(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32MulWithOverflow(this: *mut Self, a: TNode_Int32T, b: TNode_Int32T) -> TNode_PairT_Int32T_BoolT {
        Self::UncheckedCast_PairT_Int32T_BoolT(
            this,
            RawMachineAssembler::Int32MulWithOverflow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32Sub_TNode_Word32T(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
            this,
            RawMachineAssembler::Int32Sub(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32SubWithOverflow(this: *mut Self, a: TNode_Int32T, b: TNode_Int32T) -> TNode_PairT_Int32T_BoolT {
        Self::UncheckedCast_PairT_Int32T_BoolT(
            this,
            RawMachineAssembler::Int32SubWithOverflow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64Add(this: *mut Self, a: TNode_Word64T, b: TNode_Word64T) -> TNode_Word64T {
        Self::UncheckedCast_Word64T(
            this,
            RawMachineAssembler::Int64Add(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64Div(this: *mut Self, a: TNode_Int64T, b: TNode_Int64T) -> TNode_Int64T {
        Self::UncheckedCast_Int64T(
            this,
            RawMachineAssembler::Int64Div(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64Mod(this: *mut Self, a: TNode_Int64T, b: TNode_Int64T) -> TNode_Int64T {
        Self::UncheckedCast_Int64T(
            this,
            RawMachineAssembler::Int64Mod(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64Mul(this: *mut Self, a: TNode_Word64T, b: TNode_Word64T) -> TNode_Word64T {
        Self::UncheckedCast_Word64T(
            this,
            RawMachineAssembler::Int64Mul(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64MulHigh(this: *mut Self, a: TNode_Int64T, b: TNode_Int64T) -> TNode_Int64T {
        Self::UncheckedCast_Int64T(
            this,
            RawMachineAssembler::Int64MulHigh(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64Sub_TNode_Word64T(this: *mut Self, a: TNode_Word64T, b: TNode_Word64T) -> TNode_Word64T {
        Self::UncheckedCast_Word64T(
            this,
            RawMachineAssembler::Int64Sub(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64SubWithOverflow(this: *mut Self, a: TNode_Int64T, b: TNode_Int64T) -> TNode_PairT_Int64T_BoolT {
        Self::UncheckedCast_PairT_Int64T_BoolT(
            this,
            RawMachineAssembler::Int64SubWithOverflow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrAdd(this: *mut Self, a: TNode_WordT, b: TNode_WordT) -> TNode_WordT {
        Self::UncheckedCast_WordT(
            this,
            RawMachineAssembler::IntPtrAdd(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrAddWithOverflow(
        this: *mut Self,
        a: TNode_IntPtrT,
        b: TNode_IntPtrT,
    ) -> TNode_PairT_IntPtrT_BoolT {
        Self::UncheckedCast_PairT_IntPtrT_BoolT(
            this,
            RawMachineAssembler::IntPtrAddWithOverflow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrDiv(this: *mut Self, a: TNode_IntPtrT, b: TNode_IntPtrT) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT(
            this,
            RawMachineAssembler::IntPtrDiv(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrGreaterThan(this: *mut Self, a: TNode_WordT, b: TNode_WordT) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::IntPtrGreaterThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrGreaterThanOrEqual(this: *mut Self, a: TNode_WordT, b: TNode_WordT) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::IntPtrGreaterThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrLessThan(this: *mut Self, a: TNode_WordT, b: TNode_WordT) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::IntPtrLessThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrLessThanOrEqual(this: *mut Self, a: TNode_WordT, b: TNode_WordT) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::IntPtrLessThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrMod(this: *mut Self, a: TNode_IntPtrT, b: TNode_IntPtrT) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT(
            this,
            RawMachineAssembler::IntPtrMod(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrMul(this: *mut Self, a: TNode_WordT, b: TNode_WordT) -> TNode_WordT {
        Self::UncheckedCast_WordT(
            this,
            RawMachineAssembler::IntPtrMul(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrMulHigh(this: *mut Self, a: TNode_IntPtrT, b: TNode_IntPtrT) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT(
            this,
            RawMachineAssembler::IntPtrMulHigh(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrMulWithOverflow(
        this: *mut Self,
        a: TNode_IntPtrT,
        b: TNode_IntPtrT,
    ) -> TNode_PairT_IntPtrT_BoolT {
        Self::UncheckedCast_PairT_IntPtrT_BoolT(
            this,
            RawMachineAssembler::IntPtrMulWithOverflow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrSub(this: *mut Self, a: TNode_WordT, b: TNode_WordT) -> TNode_WordT {
        Self::UncheckedCast_WordT(
            this,
            RawMachineAssembler::IntPtrSub(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrSubWithOverflow(
        this: *mut Self,
        a: TNode_IntPtrT,
        b: TNode_IntPtrT,
    ) -> TNode_PairT_IntPtrT_BoolT {
        Self::UncheckedCast_PairT_IntPtrT_BoolT(
            this,
            RawMachineAssembler::IntPtrSubWithOverflow(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint32Div(this: *mut Self, a: TNode_Uint32T, b: TNode_Uint32T) -> TNode_Uint32T {
        Self::UncheckedCast_Uint32T(
            this,
            RawMachineAssembler::Uint32Div(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint32GreaterThan(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Uint32GreaterThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint32GreaterThanOrEqual(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Uint32GreaterThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint32LessThan(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Uint32LessThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint32LessThanOrEqual(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Uint32LessThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint32Mod(this: *mut Self, a: TNode_Uint32T, b: TNode_Uint32T) -> TNode_Uint32T {
        Self::UncheckedCast_Uint32T(
            this,
            RawMachineAssembler::Uint32Mod(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint64GreaterThan(this: *mut Self, a: TNode_Word64T, b: TNode_Word64T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Uint64GreaterThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint64GreaterThanOrEqual(this: *mut Self, a: TNode_Word64T, b: TNode_Word64T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Uint64GreaterThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint64LessThan(this: *mut Self, a: TNode_Word64T, b: TNode_Word64T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Uint64LessThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint64LessThanOrEqual(this: *mut Self, a: TNode_Word64T, b: TNode_Word64T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Uint64LessThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Uint64MulHigh(this: *mut Self, a: TNode_Uint64T, b: TNode_Uint64T) -> TNode_Uint64T {
        Self::UncheckedCast_Uint64T(
            this,
            RawMachineAssembler::Uint64MulHigh(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn UintPtrGreaterThan(this: *mut Self, a: TNode_WordT, b: TNode_WordT) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::UintPtrGreaterThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn UintPtrGreaterThanOrEqual(this: *mut Self, a: TNode_WordT, b: TNode_WordT) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::UintPtrGreaterThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn UintPtrLessThan(this: *mut Self, a: TNode_WordT, b: TNode_WordT) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::UintPtrLessThan(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn UintPtrLessThanOrEqual(this: *mut Self, a: TNode_WordT, b: TNode_WordT) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::UintPtrLessThanOrEqual(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn UintPtrMulHigh(this: *mut Self, a: TNode_UintPtrT, b: TNode_UintPtrT) -> TNode_UintPtrT {
        Self::UncheckedCast_UintPtrT(
            this,
            RawMachineAssembler::UintPtrMulHigh(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32And_TNode_Word32T(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
            this,
            RawMachineAssembler::Word32And(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Or_TNode_Word32T(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
            this,
            RawMachineAssembler::Word32Or(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Ror(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
            this,
            RawMachineAssembler::Word32Ror(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Sar_TNode_Word32T(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
            this,
            RawMachineAssembler::Word32Sar(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32SarShiftOutZeros(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
            this,
            RawMachineAssembler::Word32SarShiftOutZeros(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Shl_TNode_Word32T(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
            this,
            RawMachineAssembler::Word32Shl(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Shr_TNode_Word32T(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
            this,
            RawMachineAssembler::Word32Shr(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Xor(this: *mut Self, a: TNode_Word32T, b: TNode_Word32T) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
            this,
            RawMachineAssembler::Word32Xor(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64And_TNode_Word64T(this: *mut Self, a: TNode_Word64T, b: TNode_Word64T) -> TNode_Word64T {
        Self::UncheckedCast_Word64T(
            this,
            RawMachineAssembler::Word64And(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Or(this: *mut Self, a: TNode_Word64T, b: TNode_Word64T) -> TNode_Word64T {
        Self::UncheckedCast_Word64T(
            this,
            RawMachineAssembler::Word64Or(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Sar_TNode_Word64T(this: *mut Self, a: TNode_Word64T, b: TNode_Word64T) -> TNode_Word64T {
        Self::UncheckedCast_Word64T(
            this,
            RawMachineAssembler::Word64Sar(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Shl_TNode_Word64T(this: *mut Self, a: TNode_Word64T, b: TNode_Word64T) -> TNode_Word64T {
        Self::UncheckedCast_Word64T(
            this,
            RawMachineAssembler::Word64Shl(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Shr_TNode_Word64T(this: *mut Self, a: TNode_Word64T, b: TNode_Word64T) -> TNode_Word64T {
        Self::UncheckedCast_Word64T(
            this,
            RawMachineAssembler::Word64Shr(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Xor_TNode_Word64T(this: *mut Self, a: TNode_Word64T, b: TNode_Word64T) -> TNode_Word64T {
        Self::UncheckedCast_Word64T(
            this,
            RawMachineAssembler::Word64Xor(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordAnd(this: *mut Self, a: TNode_WordT, b: TNode_WordT) -> TNode_WordT {
        Self::UncheckedCast_WordT(
            this,
            RawMachineAssembler::WordAnd(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordOr(this: *mut Self, a: TNode_WordT, b: TNode_WordT) -> TNode_WordT {
        Self::UncheckedCast_WordT(
            this,
            RawMachineAssembler::WordOr(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordRor(this: *mut Self, a: TNode_WordT, b: TNode_IntegralT) -> TNode_WordT {
        Self::UncheckedCast_WordT(
            this,
            RawMachineAssembler::WordRor(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordSar_TNode_IntegralT(this: *mut Self, a: TNode_WordT, b: TNode_IntegralT) -> TNode_WordT {
        Self::UncheckedCast_WordT(
            this,
            RawMachineAssembler::WordSar(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordSarShiftOutZeros(this: *mut Self, a: TNode_WordT, b: TNode_IntegralT) -> TNode_WordT {
        Self::UncheckedCast_WordT(
            this,
            RawMachineAssembler::WordSarShiftOutZeros(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordShl_TNode_IntegralT(this: *mut Self, a: TNode_WordT, b: TNode_IntegralT) -> TNode_WordT {
        Self::UncheckedCast_WordT(
            this,
            RawMachineAssembler::WordShl(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordShr_TNode_IntegralT(this: *mut Self, a: TNode_WordT, b: TNode_IntegralT) -> TNode_WordT {
        Self::UncheckedCast_WordT(
            this,
            RawMachineAssembler::WordShr(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn WordXor(this: *mut Self, a: TNode_WordT, b: TNode_WordT) -> TNode_WordT {
        Self::UncheckedCast_WordT(
            this,
            RawMachineAssembler::WordXor(Self::raw_assembler(this), a.to_Node_ptr(), b.to_Node_ptr()),
        )
    }

    pub unsafe fn Int32PairAdd(
        this: *mut Self,
        lhs_lo_word: TNode_Word32T,
        lhs_hi_word: TNode_Word32T,
        rhs_lo_word: TNode_Word32T,
        rhs_hi_word: TNode_Word32T,
    ) -> TNode_PairT_Word32T_Word32T {
        Self::UncheckedCast_PairT_Word32T_Word32T(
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
        lhs_lo_word: TNode_Word32T,
        lhs_hi_word: TNode_Word32T,
        rhs_lo_word: TNode_Word32T,
        rhs_hi_word: TNode_Word32T,
    ) -> TNode_PairT_Word32T_Word32T {
        Self::UncheckedCast_PairT_Word32T_Word32T(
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

    pub unsafe fn WordShl(this: *mut Self, value: TNode_WordT, shift: i32) -> TNode_WordT {
        if shift != 0 {
            Self::WordShl_TNode_IntegralT(
                this,
                value,
                TNode_IntegralT::new_IntPtrT(Self::IntPtrConstant(this, shift as isize)),
            )
        } else {
            value
        }
    }

    pub unsafe fn WordShr(this: *mut Self, value: TNode_WordT, shift: i32) -> TNode_WordT {
        if shift != 0 {
            Self::WordShr_TNode_IntegralT(
                this,
                value,
                TNode_IntegralT::new_IntPtrT(Self::IntPtrConstant(this, shift as isize)),
            )
        } else {
            value
        }
    }

    pub unsafe fn WordSar(this: *mut Self, value: TNode_WordT, shift: i32) -> TNode_WordT {
        if shift != 0 {
            Self::WordSar_TNode_IntegralT(
                this,
                value,
                TNode_IntegralT::new_IntPtrT(Self::IntPtrConstant(this, shift as isize)),
            )
        } else {
            value
        }
    }

    pub unsafe fn Word32Shr(this: *mut Self, value: TNode_Word32T, shift: i32) -> TNode_Word32T {
        if shift != 0 {
            Self::Word32Shr_TNode_Word32T(this, value, TNode_Word32T::new_Int32T(Self::Int32Constant(this, shift)))
        } else {
            value
        }
    }

    pub unsafe fn Word32Sar(this: *mut Self, value: TNode_Word32T, shift: i32) -> TNode_Word32T {
        if shift != 0 {
            Self::Word32Sar_TNode_Word32T(this, value, TNode_Word32T::new_Int32T(Self::Int32Constant(this, shift)))
        } else {
            value
        }
    }

    pub unsafe fn IntPtrEqual(this: *mut Self, left: TNode_WordT, right: TNode_WordT) -> TNode_BoolT {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if Self::TryToIntPtrConstant_TNode_IntegralT(this, TNode_IntegralT::new_WordT(left), &raw mut lhs)
            && Self::TryToIntPtrConstant_TNode_IntegralT(this, TNode_IntegralT::new_WordT(right), &raw mut rhs)
        {
            return Self::BoolConstant(this, lhs == rhs);
        }
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::IntPtrEqual(Self::raw_assembler(this), left.to_Node_ptr(), right.to_Node_ptr()),
        )
    }

    pub unsafe fn WordEqual(this: *mut Self, left: TNode_WordT, right: TNode_WordT) -> TNode_BoolT {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if Self::TryToIntPtrConstant_TNode_IntegralT(this, TNode_IntegralT::new_WordT(left), &raw mut lhs)
            && Self::TryToIntPtrConstant_TNode_IntegralT(this, TNode_IntegralT::new_WordT(right), &raw mut rhs)
        {
            return Self::BoolConstant(this, lhs == rhs);
        }
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::WordEqual(Self::raw_assembler(this), left.to_Node_ptr(), right.to_Node_ptr()),
        )
    }

    pub unsafe fn WordNotEqual(this: *mut Self, left: TNode_WordT, right: TNode_WordT) -> TNode_BoolT {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if Self::TryToIntPtrConstant_TNode_IntegralT(this, TNode_IntegralT::new_WordT(left), &raw mut lhs)
            && Self::TryToIntPtrConstant_TNode_IntegralT(this, TNode_IntegralT::new_WordT(right), &raw mut rhs)
        {
            return Self::BoolConstant(this, lhs != rhs);
        }
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::WordNotEqual(Self::raw_assembler(this), left.to_Node_ptr(), right.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Equal_TNode_Word32T(this: *mut Self, left: TNode_Word32T, right: TNode_Word32T) -> TNode_BoolT {
        let mut lhs: i32 = 0;
        let mut rhs: i32 = 0;
        if Self::TryToInt32Constant(this, TNode_IntegralT::new_Word32T(left), &raw mut lhs)
            && Self::TryToInt32Constant(this, TNode_IntegralT::new_Word32T(right), &raw mut rhs)
        {
            return Self::BoolConstant(this, lhs == rhs);
        }
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Word32Equal(Self::raw_assembler(this), left.to_Node_ptr(), right.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32NotEqual(this: *mut Self, left: TNode_Word32T, right: TNode_Word32T) -> TNode_BoolT {
        let mut lhs: i32 = 0;
        let mut rhs: i32 = 0;
        if Self::TryToInt32Constant(this, TNode_IntegralT::new_Word32T(left), &raw mut lhs)
            && Self::TryToInt32Constant(this, TNode_IntegralT::new_Word32T(right), &raw mut rhs)
        {
            return Self::BoolConstant(this, lhs != rhs);
        }
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Word32NotEqual(Self::raw_assembler(this), left.to_Node_ptr(), right.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64Equal(this: *mut Self, left: TNode_Word64T, right: TNode_Word64T) -> TNode_BoolT {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if Self::TryToInt64Constant(this, TNode_IntegralT::new_Word64T(left), &raw mut lhs)
            && Self::TryToInt64Constant(this, TNode_IntegralT::new_Word64T(right), &raw mut rhs)
        {
            return Self::BoolConstant(this, lhs == rhs);
        }
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Word64Equal(Self::raw_assembler(this), left.to_Node_ptr(), right.to_Node_ptr()),
        )
    }

    pub unsafe fn Word64NotEqual(this: *mut Self, left: TNode_Word64T, right: TNode_Word64T) -> TNode_BoolT {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if Self::TryToInt64Constant(this, TNode_IntegralT::new_Word64T(left), &raw mut lhs)
            && Self::TryToInt64Constant(this, TNode_IntegralT::new_Word64T(right), &raw mut rhs)
        {
            return Self::BoolConstant(this, lhs != rhs);
        }
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Word64NotEqual(Self::raw_assembler(this), left.to_Node_ptr(), right.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeUint32ToWord(this: *mut Self, value: TNode_Word32T) -> TNode_UintPtrT {
        if MachineOperatorBuilder::Is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::UncheckedCast_UintPtrT(
                this,
                RawMachineAssembler::ChangeUint32ToUint64(Self::raw_assembler(this), value.to_Node_ptr()),
            );
        }
        Self::ReinterpretCast_UintPtrT(this, value.to_Node_ptr())
    }

    pub unsafe fn ChangeInt32ToIntPtr(this: *mut Self, value: TNode_Word32T) -> TNode_IntPtrT {
        if MachineOperatorBuilder::Is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::UncheckedCast_IntPtrT(
                this,
                RawMachineAssembler::ChangeInt32ToInt64(Self::raw_assembler(this), value.to_Node_ptr()),
            );
        }
        Self::ReinterpretCast_IntPtrT(this, value.to_Node_ptr())
    }

    pub unsafe fn ChangeFloat64ToIntPtr(this: *mut Self, value: TNode_Float64T) -> TNode_IntPtrT {
        if MachineOperatorBuilder::Is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::UncheckedCast_IntPtrT(
                this,
                RawMachineAssembler::ChangeFloat64ToInt64(Self::raw_assembler(this), value.to_Node_ptr()),
            );
        }
        Self::UncheckedCast_IntPtrT(
            this,
            RawMachineAssembler::ChangeFloat64ToInt32(Self::raw_assembler(this), value.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeFloat64ToUintPtr(this: *mut Self, value: TNode_Float64T) -> TNode_UintPtrT {
        if MachineOperatorBuilder::Is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::UncheckedCast_UintPtrT(
                this,
                RawMachineAssembler::ChangeFloat64ToUint64(Self::raw_assembler(this), value.to_Node_ptr()),
            );
        }
        Self::UncheckedCast_UintPtrT(
            this,
            RawMachineAssembler::ChangeFloat64ToUint32(Self::raw_assembler(this), value.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeUintPtrToFloat64(this: *mut Self, value: TNode_UintPtrT) -> TNode_Float64T {
        if MachineOperatorBuilder::Is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::ChangeUint64ToFloat64(this, Self::ReinterpretCast_Uint64T(this, value.to_Node_ptr()));
        }
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::ChangeUint32ToFloat64(Self::raw_assembler(this), value.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeUint64ToFloat64(this: *mut Self, value: TNode_Uint64T) -> TNode_Float64T {
        // TODO(turbofan): Maybe we should introduce a ChangeUint64ToFloat64
        // machine operator to TurboFan here?
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::RoundUint64ToFloat64(Self::raw_assembler(this), value.to_Node_ptr()),
        )
    }

    pub unsafe fn RoundIntPtrToFloat64(this: *mut Self, value: *mut Node) -> TNode_Float64T {
        if MachineOperatorBuilder::Is64(RawMachineAssembler::machine(Self::raw_assembler(this))) {
            return Self::UncheckedCast_Float64T(
                this,
                RawMachineAssembler::RoundInt64ToFloat64(Self::raw_assembler(this), value),
            );
        }
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::ChangeInt32ToFloat64(Self::raw_assembler(this), value))
    }

    pub unsafe fn TruncateFloat32ToInt32(this: *mut Self, value: TNode_Float32T) -> TNode_Int32T {
        Self::UncheckedCast_Int32T(
            this,
            RawMachineAssembler::TruncateFloat32ToInt32(
                Self::raw_assembler(this),
                value.to_Node_ptr(),
                truncate_kind::kSetOverflowToMin,
            ),
        )
    }

    pub unsafe fn TruncateFloat64ToInt64(this: *mut Self, value: TNode_Float64T) -> TNode_Int64T {
        Self::UncheckedCast_Int64T(
            this,
            RawMachineAssembler::TruncateFloat64ToInt64(
                Self::raw_assembler(this),
                value.to_Node_ptr(),
                truncate_kind::kSetOverflowToMin,
            ),
        )
    }

    pub unsafe fn BitcastFloat32ToInt32(this: *mut Self, a: TNode_Float32T) -> TNode_Uint32T {
        Self::UncheckedCast_Uint32T(
            this,
            RawMachineAssembler::BitcastFloat32ToInt32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastFloat64ToInt64(this: *mut Self, a: TNode_Float64T) -> TNode_Int64T {
        Self::UncheckedCast_Int64T(
            this,
            RawMachineAssembler::BitcastFloat64ToInt64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastInt32ToFloat32(this: *mut Self, a: TNode_Word32T) -> TNode_Float32T {
        Self::UncheckedCast_Float32T(
            this,
            RawMachineAssembler::BitcastInt32ToFloat32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastInt64ToFloat64(this: *mut Self, a: TNode_Int64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::BitcastInt64ToFloat64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastMaybeObjectToWord(this: *mut Self, a: TNode_MaybeObject) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT(
            this,
            RawMachineAssembler::BitcastMaybeObjectToWord(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastTaggedToWord(this: *mut Self, a: TNode_Object) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT(
            this,
            RawMachineAssembler::BitcastTaggedToWord(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastTaggedToWordForTagAndSmiBits(this: *mut Self, a: TNode_0ae0) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT(
            this,
            RawMachineAssembler::BitcastTaggedToWordForTagAndSmiBits(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastWordToTagged(this: *mut Self, a: TNode_WordT) -> TNode_Object {
        Self::UncheckedCast_Object(
            this,
            RawMachineAssembler::BitcastWordToTagged(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn BitcastWordToTaggedSigned(this: *mut Self, a: TNode_WordT) -> TNode_Smi {
        Self::UncheckedCast_Smi(
            this,
            RawMachineAssembler::BitcastWordToTaggedSigned(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeFloat16RawBitsToFloat64(this: *mut Self, a: TNode_Float16RawBitsT) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::ChangeFloat16RawBitsToFloat64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeFloat32ToFloat64(this: *mut Self, a: TNode_Float32T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::ChangeFloat32ToFloat64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeFloat64ToInt64(this: *mut Self, a: TNode_Float64T) -> TNode_Int64T {
        Self::UncheckedCast_Int64T(
            this,
            RawMachineAssembler::ChangeFloat64ToInt64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeFloat64ToUint32(this: *mut Self, a: TNode_Float64T) -> TNode_Uint32T {
        Self::UncheckedCast_Uint32T(
            this,
            RawMachineAssembler::ChangeFloat64ToUint32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeFloat64ToUint64(this: *mut Self, a: TNode_Float64T) -> TNode_Uint64T {
        Self::UncheckedCast_Uint64T(
            this,
            RawMachineAssembler::ChangeFloat64ToUint64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeInt32ToFloat64(this: *mut Self, a: TNode_Int32T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::ChangeInt32ToFloat64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeInt32ToInt64(this: *mut Self, a: TNode_Int32T) -> TNode_Int64T {
        Self::UncheckedCast_Int64T(
            this,
            RawMachineAssembler::ChangeInt32ToInt64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeInt64ToFloat64(this: *mut Self, a: TNode_Int64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::ChangeInt64ToFloat64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeUint32ToFloat64(this: *mut Self, a: TNode_Word32T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::ChangeUint32ToFloat64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn ChangeUint32ToUint64(this: *mut Self, a: TNode_Word32T) -> TNode_Uint64T {
        Self::UncheckedCast_Uint64T(
            this,
            RawMachineAssembler::ChangeUint32ToUint64(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float32Abs(this: *mut Self, a: TNode_Float32T) -> TNode_Float32T {
        Self::UncheckedCast_Float32T(this, RawMachineAssembler::Float32Abs(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64Abs(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Abs(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64Acos(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Acos(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64Acosh(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64Acosh(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Asin(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Asin(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64Asinh(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64Asinh(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Atan(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Atan(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64Atanh(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64Atanh(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Cbrt(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Cbrt(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64Cos(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Cos(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64Cosh(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Cosh(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64Exp(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Exp(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64Expm1(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64Expm1(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64ExtractHighWord32(this: *mut Self, a: TNode_Float64T) -> TNode_Uint32T {
        Self::UncheckedCast_Uint32T(
            this,
            RawMachineAssembler::Float64ExtractHighWord32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64ExtractLowWord32(this: *mut Self, a: TNode_Float64T) -> TNode_Uint32T {
        Self::UncheckedCast_Uint32T(
            this,
            RawMachineAssembler::Float64ExtractLowWord32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Log(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Log(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64Log10(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64Log10(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Log1p(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64Log1p(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Log2(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Log2(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64Neg(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Neg(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64RoundDown(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64RoundDown(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64RoundTiesEven(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64RoundTiesEven(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64RoundTruncate(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64RoundTruncate(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64RoundUp(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64RoundUp(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64SilenceNaN(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(
            this,
            RawMachineAssembler::Float64SilenceNaN(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Float64Sin(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Sin(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64Sinh(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Sinh(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64Sqrt(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Sqrt(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64Tan(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Tan(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Float64Tanh(this: *mut Self, a: TNode_Float64T) -> TNode_Float64T {
        Self::UncheckedCast_Float64T(this, RawMachineAssembler::Float64Tanh(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn I8x16BitMask(this: *mut Self, a: TNode_I8x16T) -> TNode_Int32T {
        Self::UncheckedCast_Int32T(this, RawMachineAssembler::I8x16BitMask(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn I8x16Splat(this: *mut Self, a: TNode_Int32T) -> TNode_I8x16T {
        Self::UncheckedCast_I8x16T(this, RawMachineAssembler::I8x16Splat(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Int32AbsWithOverflow(this: *mut Self, a: TNode_Int32T) -> TNode_PairT_Int32T_BoolT {
        Self::UncheckedCast_PairT_Int32T_BoolT(
            this,
            RawMachineAssembler::Int32AbsWithOverflow(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Int64AbsWithOverflow(this: *mut Self, a: TNode_Int64T) -> TNode_PairT_Int64T_BoolT {
        Self::UncheckedCast_PairT_Int64T_BoolT(
            this,
            RawMachineAssembler::Int64AbsWithOverflow(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn IntPtrAbsWithOverflow(this: *mut Self, a: TNode_IntPtrT) -> TNode_PairT_IntPtrT_BoolT {
        Self::UncheckedCast_PairT_IntPtrT_BoolT(
            this,
            RawMachineAssembler::IntPtrAbsWithOverflow(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn RoundFloat64ToInt32(this: *mut Self, a: TNode_Float64T) -> TNode_Int32T {
        Self::UncheckedCast_Int32T(
            this,
            RawMachineAssembler::RoundFloat64ToInt32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn RoundInt32ToFloat32(this: *mut Self, a: TNode_Int32T) -> TNode_Float32T {
        Self::UncheckedCast_Float32T(
            this,
            RawMachineAssembler::RoundInt32ToFloat32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn StackPointerGreaterThan(this: *mut Self, a: TNode_WordT) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::StackPointerGreaterThan(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn TruncateFloat64ToFloat16RawBits(this: *mut Self, a: TNode_Float64T) -> TNode_Float16RawBitsT {
        Self::UncheckedCast_Float16RawBitsT(
            this,
            RawMachineAssembler::TruncateFloat64ToFloat16RawBits(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn TruncateFloat64ToFloat32(this: *mut Self, a: TNode_Float64T) -> TNode_Float32T {
        Self::UncheckedCast_Float32T(
            this,
            RawMachineAssembler::TruncateFloat64ToFloat32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn TruncateFloat64ToWord32(this: *mut Self, a: TNode_Float64T) -> TNode_Uint32T {
        Self::UncheckedCast_Uint32T(
            this,
            RawMachineAssembler::TruncateFloat64ToWord32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn TruncateInt64ToInt32(this: *mut Self, a: TNode_Int64T) -> TNode_Int32T {
        Self::UncheckedCast_Int32T(
            this,
            RawMachineAssembler::TruncateInt64ToInt32(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32BinaryNot(this: *mut Self, a: TNode_Word32T) -> TNode_BoolT {
        Self::UncheckedCast_BoolT(
            this,
            RawMachineAssembler::Word32BinaryNot(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32BitwiseNot_TNode_Word32T(this: *mut Self, a: TNode_Word32T) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
            this,
            RawMachineAssembler::Word32BitwiseNot(Self::raw_assembler(this), a.to_Node_ptr()),
        )
    }

    pub unsafe fn Word32Clz(this: *mut Self, a: TNode_Word32T) -> TNode_Int32T {
        Self::UncheckedCast_Int32T(this, RawMachineAssembler::Word32Clz(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Word32Ctz(this: *mut Self, a: TNode_Word32T) -> TNode_Int32T {
        Self::UncheckedCast_Int32T(this, RawMachineAssembler::Word32Ctz(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Word32Popcnt(this: *mut Self, a: TNode_Word32T) -> TNode_Int32T {
        Self::UncheckedCast_Int32T(this, RawMachineAssembler::Word32Popcnt(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Word64Clz(this: *mut Self, a: TNode_Word64T) -> TNode_Int64T {
        Self::UncheckedCast_Int64T(this, RawMachineAssembler::Word64Clz(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Word64Ctz(this: *mut Self, a: TNode_Word64T) -> TNode_Int64T {
        Self::UncheckedCast_Int64T(this, RawMachineAssembler::Word64Ctz(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Word64Not_TNode_Word64T(this: *mut Self, a: TNode_Word64T) -> TNode_Word64T {
        Self::UncheckedCast_Word64T(this, RawMachineAssembler::Word64Not(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Word64Popcnt(this: *mut Self, a: TNode_Word64T) -> TNode_Int64T {
        Self::UncheckedCast_Int64T(this, RawMachineAssembler::Word64Popcnt(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn WordNot(this: *mut Self, a: TNode_WordT) -> TNode_WordT {
        Self::UncheckedCast_WordT(this, RawMachineAssembler::WordNot(Self::raw_assembler(this), a.to_Node_ptr()))
    }

    pub unsafe fn Load(this: *mut Self, type_: MachineType, base: *mut Node) -> *mut Node {
        RawMachineAssembler::Load(Self::raw_assembler(this), type_, base)
    }

    pub unsafe fn Load_Node_ptr(this: *mut Self, type_: MachineType, base: *mut Node, offset: *mut Node) -> *mut Node {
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

    pub unsafe fn LoadFullTagged(this: *mut Self, base: *mut Node) -> TNode_Object {
        Self::BitcastWordToTagged(this, TNode_WordT::new_RawPtrT(Self::Load_RawPtrT(this, base)))
    }

    pub unsafe fn LoadFullTagged_TNode_IntPtrT(
        this: *mut Self,
        base: *mut Node,
        offset: TNode_IntPtrT,
    ) -> TNode_Object {
        Self::BitcastWordToTagged(
            this,
            TNode_WordT::new_RawPtrT(Self::Load_RawPtrT_TNode_WordT(this, base, TNode_WordT::new_IntPtrT(offset))),
        )
    }

    pub unsafe fn AtomicLoad(
        this: *mut Self,
        type_: MachineType,
        order: AtomicMemoryOrder,
        base: TNode_RawPtrT,
        offset: TNode_WordT,
    ) -> *mut Node {
        RawMachineAssembler::AtomicLoad(
            Self::raw_assembler(this),
            AtomicLoadParameters::new(type_, order, memory_access_kind::kNormal),
            base.to_Node_ptr(),
            offset.to_Node_ptr(),
        )
    }

    pub unsafe fn AtomicLoad64_IntPtrT(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode_RawPtrT,
        offset: TNode_WordT,
    ) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT(
            this,
            RawMachineAssembler::AtomicLoad64(
                Self::raw_assembler(this),
                AtomicLoadParameters::new(MachineType::Uint64(), order, memory_access_kind::kNormal),
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn AtomicLoad64_UintPtrT(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode_RawPtrT,
        offset: TNode_WordT,
    ) -> TNode_UintPtrT {
        Self::UncheckedCast_UintPtrT(
            this,
            RawMachineAssembler::AtomicLoad64(
                Self::raw_assembler(this),
                AtomicLoadParameters::new(MachineType::Uint64(), order, memory_access_kind::kNormal),
                base.to_Node_ptr(),
                offset.to_Node_ptr(),
            ),
        )
    }

    pub unsafe fn LoadFromObject(
        this: *mut Self,
        type_: MachineType,
        object: TNode_Object,
        offset: TNode_IntPtrT,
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
        object: TNode_Object,
        offset: TNode_IntPtrT,
    ) -> *mut Node {
        RawMachineAssembler::LoadProtectedPointerFromObject(
            Self::raw_assembler(this),
            object.to_Node_ptr(),
            offset.to_Node_ptr(),
        )
    }

    pub unsafe fn LoadRootMapWord(this: *mut Self, root_index: RootIndex) -> TNode_0ae0 {
        TNode_0ae0::new_Object(Self::LoadRoot(this, root_index))
    }

    pub unsafe fn LoadRoot(this: *mut Self, root_index: RootIndex) -> TNode_Object {
        if RootsTable::IsImmortalImmovable(root_index) {
            let root = Isolate::root_handle(Self::isolate(this), root_index);
            if IsSmi_Tagged_Object(root.op_deref()) {
                return TNode_Object::new_Smi(Self::SmiConstant_Tagged_Smi(
                    this,
                    Cast_Smi_Object_Tagged(root.op_deref(), SourceLocation::CurrentIfDebug()),
                ));
            } else {
                return TNode_Object::new_HeapObject(Self::HeapConstantMaybeHole_HeapObject(
                    this,
                    Cast_HeapObject_Object_Handle(root, SourceLocation::CurrentIfDebug()),
                ));
            }
        }
        let roots_table = Self::IsolateField(this, isolate_field_id::kRootsTable);
        let offset = RootsTable::offset_of(root_index);
        Self::UncheckedCast_Object_Object(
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
        base: TNode_RawPtrT,
        offset: TNode_WordT,
    ) -> *mut Node {
        RawMachineAssembler::UnalignedLoad(Self::raw_assembler(this), type_, base.to_Node_ptr(), offset.to_Node_ptr())
    }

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
        object: TNode_Object,
        offset: TNode_IntPtrT,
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
        object: TNode_HeapObject,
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
        object: TNode_HeapObject,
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
        object: TNode_HeapObject,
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
        object: TNode_HeapObject,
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
        object: TNode_HeapObject,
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

    pub unsafe fn OptimizedStoreMap(this: *mut Self, object: TNode_HeapObject, map: TNode_Map) {
        RawMachineAssembler::OptimizedStoreMap(
            Self::raw_assembler(this),
            object.to_Node_ptr(),
            map.to_Node_ptr(),
            kMapWriteBarrier,
        );
    }

    pub unsafe fn Store_Node_ptr(this: *mut Self, base: *mut Node, offset: *mut Node, value: *mut Node) {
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
        base: TNode_BytecodeArray,
        offset: TNode_IntPtrT,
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
            let base_raw: *mut Node =
                Self::BitcastTaggedToWord(this, TNode_Object::new_BytecodeArray(base)).to_Node_ptr();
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
        RawMachineAssembler::Store_Node_ptr(Self::raw_assembler(this), rep, base, offset, value, kNoWriteBarrier);
    }

    pub unsafe fn StoreFullTaggedNoWriteBarrier(this: *mut Self, base: TNode_RawPtrT, tagged_value: TNode_Object) {
        Self::StoreNoWriteBarrier(
            this,
            MachineType::PointerRepresentation(),
            base.to_Node_ptr(),
            Self::BitcastTaggedToWord(this, tagged_value).to_Node_ptr(),
        );
    }

    pub unsafe fn StoreFullTaggedNoWriteBarrier_TNode_IntPtrT(
        this: *mut Self,
        base: TNode_RawPtrT,
        offset: TNode_IntPtrT,
        tagged_value: TNode_Object,
    ) {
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
        base: TNode_RawPtrT,
        offset: TNode_WordT,
        value: TNode_Word32T,
    ) {
        RawMachineAssembler::AtomicStore(
            Self::raw_assembler(this),
            AtomicStoreParameters::new(rep, kNoWriteBarrier, order, memory_access_kind::kNormal),
            base.to_Node_ptr(),
            offset.to_Node_ptr(),
            value.to_Node_ptr(),
        );
    }

    pub unsafe fn AtomicStore64(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode_RawPtrT,
        offset: TNode_WordT,
        value: TNode_UintPtrT,
        value_high: TNode_UintPtrT,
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
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_Word32T,
    ) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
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

    pub unsafe fn AtomicAdd64_IntPtrT(
        this: *mut Self,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_UintPtrT,
        value_high: TNode_UintPtrT,
    ) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT(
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

    pub unsafe fn AtomicAdd64_UintPtrT(
        this: *mut Self,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_UintPtrT,
        value_high: TNode_UintPtrT,
    ) -> TNode_UintPtrT {
        Self::UncheckedCast_UintPtrT(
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

    pub unsafe fn AtomicSub(
        this: *mut Self,
        type_: MachineType,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_Word32T,
    ) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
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

    pub unsafe fn AtomicSub64_IntPtrT(
        this: *mut Self,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_UintPtrT,
        value_high: TNode_UintPtrT,
    ) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT(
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

    pub unsafe fn AtomicSub64_UintPtrT(
        this: *mut Self,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_UintPtrT,
        value_high: TNode_UintPtrT,
    ) -> TNode_UintPtrT {
        Self::UncheckedCast_UintPtrT(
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

    pub unsafe fn AtomicAnd(
        this: *mut Self,
        type_: MachineType,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_Word32T,
    ) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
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

    pub unsafe fn AtomicAnd64_IntPtrT(
        this: *mut Self,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_UintPtrT,
        value_high: TNode_UintPtrT,
    ) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT(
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

    pub unsafe fn AtomicAnd64_UintPtrT(
        this: *mut Self,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_UintPtrT,
        value_high: TNode_UintPtrT,
    ) -> TNode_UintPtrT {
        Self::UncheckedCast_UintPtrT(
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

    pub unsafe fn AtomicOr(
        this: *mut Self,
        type_: MachineType,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_Word32T,
    ) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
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

    pub unsafe fn AtomicOr64_IntPtrT(
        this: *mut Self,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_UintPtrT,
        value_high: TNode_UintPtrT,
    ) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT(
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

    pub unsafe fn AtomicOr64_UintPtrT(
        this: *mut Self,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_UintPtrT,
        value_high: TNode_UintPtrT,
    ) -> TNode_UintPtrT {
        Self::UncheckedCast_UintPtrT(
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

    pub unsafe fn AtomicXor(
        this: *mut Self,
        type_: MachineType,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_Word32T,
    ) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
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

    pub unsafe fn AtomicXor64_IntPtrT(
        this: *mut Self,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_UintPtrT,
        value_high: TNode_UintPtrT,
    ) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT(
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

    pub unsafe fn AtomicXor64_UintPtrT(
        this: *mut Self,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_UintPtrT,
        value_high: TNode_UintPtrT,
    ) -> TNode_UintPtrT {
        Self::UncheckedCast_UintPtrT(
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

    pub unsafe fn AtomicExchange(
        this: *mut Self,
        type_: MachineType,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_Word32T,
    ) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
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

    pub unsafe fn AtomicExchange64_IntPtrT(
        this: *mut Self,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_UintPtrT,
        value_high: TNode_UintPtrT,
    ) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT(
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

    pub unsafe fn AtomicExchange64_UintPtrT(
        this: *mut Self,
        base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_UintPtrT,
        value_high: TNode_UintPtrT,
    ) -> TNode_UintPtrT {
        Self::UncheckedCast_UintPtrT(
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

    pub unsafe fn AtomicCompareExchange(
        this: *mut Self,
        type_: MachineType,
        base: TNode_RawPtrT,
        offset: TNode_WordT,
        old_value: TNode_Word32T,
        new_value: TNode_Word32T,
    ) -> TNode_Word32T {
        Self::UncheckedCast_Word32T(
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

    pub unsafe fn AtomicCompareExchange64_IntPtrT(
        this: *mut Self,
        base: TNode_RawPtrT,
        offset: TNode_WordT,
        old_value: TNode_UintPtrT,
        new_value: TNode_UintPtrT,
        old_value_high: TNode_UintPtrT,
        new_value_high: TNode_UintPtrT,
    ) -> TNode_IntPtrT {
        // This uses Uint64() intentionally: AtomicCompareExchange is not implemented
        // for Int64(), which is fine because the machine instruction only cares
        // about words.
        Self::UncheckedCast_IntPtrT(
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

    pub unsafe fn AtomicCompareExchange64_UintPtrT(
        this: *mut Self,
        base: TNode_RawPtrT,
        offset: TNode_WordT,
        old_value: TNode_UintPtrT,
        new_value: TNode_UintPtrT,
        old_value_high: TNode_UintPtrT,
        new_value_high: TNode_UintPtrT,
    ) -> TNode_UintPtrT {
        // This uses Uint64() intentionally: AtomicCompareExchange is not implemented
        // for Int64(), which is fine because the machine instruction only cares
        // about words.
        Self::UncheckedCast_UintPtrT(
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

    pub unsafe fn MemoryBarrier(this: *mut Self, order: AtomicMemoryOrder) {
        RawMachineAssembler::MemoryBarrier(Self::raw_assembler(this), order);
    }

    pub unsafe fn StoreRoot(this: *mut Self, root_index: RootIndex, value: TNode_Object) {
        let roots_table = Self::IsolateField(this, isolate_field_id::kRootsTable);
        let offset = RootsTable::offset_of(root_index);
        Self::StoreFullTaggedNoWriteBarrier_TNode_IntPtrT(
            this,
            TNode_RawPtrT::new_ExternalReference(roots_table),
            Self::IntPtrConstant(this, offset as isize),
            value,
        );
    }

    pub unsafe fn Retain(this: *mut Self, value: TNode_Object) {
        RawMachineAssembler::Retain(Self::raw_assembler(this), value.to_Node_ptr());
    }

    pub unsafe fn Projection(this: *mut Self, index: i32, value: *mut Node) -> *mut Node {
        RawMachineAssembler::Projection(Self::raw_assembler(this), index, value)
    }

    pub unsafe fn OptimizedAllocate(
        this: *mut Self,
        size: TNode_IntPtrT,
        allocation: AllocationType,
    ) -> TNode_HeapObject {
        Self::UncheckedCast_HeapObject(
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
        let mut success = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut success, this, CodeAssemblerLabel::kNonDeferred);
        let _success = rt::guard(&raw mut success);
        let mut exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut exception, this, CodeAssemblerLabel::kDeferred);
        let _exception = rt::guard(&raw mut exception);
        CodeAssemblerLabel::MergeVariables(&raw mut success);
        CodeAssemblerLabel::MergeVariables(&raw mut exception);
        RawMachineAssembler::Continuations(Self::raw_assembler(this), node, success.label_, exception.label_);
        Self::Bind(this, &raw mut exception);
        let op = CommonOperatorBuilder::IfException(RawMachineAssembler::common(Self::raw_assembler(this)));
        let exception_value = RawMachineAssembler::AddNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_1166(
            Self::raw_assembler(this),
            op,
            node,
            node,
        );
        CodeAssemblerExceptionHandlerLabel::AddInputs(
            label,
            CodeAssembler_CheckedNode_Object_0::to_TNode_JSAny_JSAny(&mut Self::Cast(
                this,
                exception_value,
                rt::EMPTY.as_ptr(),
            )),
        );
        Self::Goto(
            this,
            CodeAssemblerParameterizedLabelBase::plain_label(label as *mut CodeAssemblerParameterizedLabelBase),
        );
        Self::Bind(this, &raw mut success);
        RawMachineAssembler::AddNode_Operator_ptr_Node_ptr_1166(
            Self::raw_assembler(this),
            CommonOperatorBuilder::IfSuccess(RawMachineAssembler::common(Self::raw_assembler(this))),
            node,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeArray_10 {
    pub arr_: [*mut Node; 10],
    pub ptr_: *mut *mut Node,
}

impl NodeArray_10 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).ptr_ = &raw mut (*this).arr_ as *mut *mut Node; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeArray_11 {
    pub arr_: [*mut Node; 11],
    pub ptr_: *mut *mut Node,
}

impl NodeArray_11 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).ptr_ = &raw mut (*this).arr_ as *mut *mut Node; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeArray_12 {
    pub arr_: [*mut Node; 12],
    pub ptr_: *mut *mut Node,
}

impl NodeArray_12 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).ptr_ = &raw mut (*this).arr_ as *mut *mut Node; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeArray_13 {
    pub arr_: [*mut Node; 13],
    pub ptr_: *mut *mut Node,
}

impl NodeArray_13 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).ptr_ = &raw mut (*this).arr_ as *mut *mut Node; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeArray_16 {
    pub arr_: [*mut Node; 16],
    pub ptr_: *mut *mut Node,
}

impl NodeArray_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).ptr_ = &raw mut (*this).arr_ as *mut *mut Node; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeArray_8 {
    pub arr_: [*mut Node; 8],
    pub ptr_: *mut *mut Node,
}

impl NodeArray_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).ptr_ = &raw mut (*this).arr_ as *mut *mut Node; }
}

impl NodeArray_10 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, node: *mut Node) {
        let v_1 = (*this).ptr_;
        (*this).ptr_ = v_1.add(1);
        *v_1 = node;
    }
}

impl NodeArray_11 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, node: *mut Node) {
        let v_1 = (*this).ptr_;
        (*this).ptr_ = v_1.add(1);
        *v_1 = node;
    }
}

impl NodeArray_12 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, node: *mut Node) {
        let v_1 = (*this).ptr_;
        (*this).ptr_ = v_1.add(1);
        *v_1 = node;
    }
}

impl NodeArray_13 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, node: *mut Node) {
        let v_1 = (*this).ptr_;
        (*this).ptr_ = v_1.add(1);
        *v_1 = node;
    }
}

impl NodeArray_16 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, node: *mut Node) {
        let v_1 = (*this).ptr_;
        (*this).ptr_ = v_1.add(1);
        *v_1 = node;
    }
}

impl NodeArray_8 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, node: *mut Node) {
        let v_1 = (*this).ptr_;
        (*this).ptr_ = v_1.add(1);
        *v_1 = node;
    }
}

impl NodeArray_10 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const *mut Node { &raw const (*this).arr_ as *const *mut Node }
}

impl NodeArray_11 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const *mut Node { &raw const (*this).arr_ as *const *mut Node }
}

impl NodeArray_12 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const *mut Node { &raw const (*this).arr_ as *const *mut Node }
}

impl NodeArray_13 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const *mut Node { &raw const (*this).arr_ as *const *mut Node }
}

impl NodeArray_16 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const *mut Node { &raw const (*this).arr_ as *const *mut Node }
}

impl NodeArray_8 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const *mut Node { &raw const (*this).arr_ as *const *mut Node }
}

impl NodeArray_10 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        rt::ptr_diff((*this).ptr_, &raw const (*this).arr_ as *const *mut Node) as i32
    }
}

impl NodeArray_11 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        rt::ptr_diff((*this).ptr_, &raw const (*this).arr_ as *const *mut Node) as i32
    }
}

impl NodeArray_12 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        rt::ptr_diff((*this).ptr_, &raw const (*this).arr_ as *const *mut Node) as i32
    }
}

impl NodeArray_13 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        rt::ptr_diff((*this).ptr_, &raw const (*this).arr_ as *const *mut Node) as i32
    }
}

impl NodeArray_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        rt::ptr_diff((*this).ptr_, &raw const (*this).arr_ as *const *mut Node) as i32
    }
}

impl NodeArray_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        rt::ptr_diff((*this).ptr_, &raw const (*this).arr_ as *const *mut Node) as i32
    }
}

impl CodeAssembler {
    pub unsafe fn CallRuntimeImpl(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode_Object,
        args: initializer_list_TNode_Object,
    ) -> *mut Node {
        let result_size = (*Runtime::FunctionForId(function)).result_size as i32;
        let switch_to_the_central_stack: bool = (*(*this).state_).kind_ == code_kind::WASM_FUNCTION
            || (*(*this).state_).kind_ == code_kind::WASM_TO_JS_FUNCTION
            || (*(*this).state_).kind_ == code_kind::JS_TO_WASM_FUNCTION
            || (*(*this).state_).builtin_ == builtin::JSToWasmWrapper
            || (*(*this).state_).builtin_ == builtin::JSToWasmHandleReturns
            || (*(*this).state_).builtin_ == builtin::WasmToJsWrapperCSA
            || BuiltinLookup::IsWasmBuiltinId((*(*this).state_).builtin_);
        let centry = Builtins::RuntimeCEntry(result_size, switch_to_the_central_stack);
        let centry_code =
            Self::HeapConstantNoHole_Code(this, Builtins::code_handle(Isolate::builtins(Self::isolate(this)), centry));
        let argc = args.size() as i32;
        let call_descriptor = Linkage::GetRuntimeCallDescriptor(
            Self::zone(this),
            function,
            argc,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            base_Flags_Flag_u32_e813d::new_Flag(if Runtime::MayAllocate(function) {
                CallDescriptor::kNoFlags
            } else {
                CallDescriptor::kNoAllocate
            }),
            LazyDeoptOnThrow::new(false),
        );
        let ref_ = Self::ExternalConstant(this, ExternalReference::Create(function));
        let arity = Self::Int32Constant(this, argc);
        rt::large!(inputs, NodeArray_11);
        NodeArray_11::ctor(inputs);
        NodeArray_11::Add(inputs, centry_code.to_Node_ptr());
        for arg in rt::each(args.begin(), args.end()) {
            NodeArray_11::Add(inputs, (*arg).to_Node_ptr());
        }
        NodeArray_11::Add(inputs, ref_.to_Node_ptr());
        NodeArray_11::Add(inputs, arity.to_Node_ptr());
        NodeArray_11::Add(inputs, context.to_Node_ptr());
        Self::CallPrologue(this);
        let return_value = RawMachineAssembler::CallN(
            Self::raw_assembler(this),
            call_descriptor,
            NodeArray_11::size(inputs),
            NodeArray_11::data(inputs),
        );
        Self::HandleException(this, return_value);
        Self::CallEpilogue(this);
        return_value
    }

    pub unsafe fn builtin(this: *mut Self) -> Builtin { (*Self::state(this)).builtin_ }

    pub unsafe fn SwitchToTheCentralStack(this: *mut Self) -> TNode_RawPtrT {
        let do_switch = Self::ExternalConstant(this, ExternalReference::wasm_switch_to_the_central_stack_for_js());
        let central_stack_sp = TNode_RawPtrT::UncheckedCast(Self::CallCFunction_0287(
            this,
            do_switch.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::Pointer()),
            make_pair_MachineType_7a4e(
                MachineType::Pointer(),
                Self::ExternalConstant(this, ExternalReference::isolate_address()),
            ),
            make_pair_MachineType_TNode_RawPtrT(MachineType::Pointer(), Self::LoadFramePointer(this)),
        ));
        let old_sp = Self::LoadStackPointer(this);
        Self::SetStackPointer(this, central_stack_sp);
        old_sp
    }

    pub unsafe fn SwitchFromTheCentralStack(this: *mut Self, old_sp: TNode_RawPtrT) {
        let do_switch = Self::ExternalConstant(this, ExternalReference::wasm_switch_from_the_central_stack_for_js());
        let mut skip = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut skip, this, CodeAssemblerLabel::kNonDeferred);
        let _skip = rt::guard(&raw mut skip);
        Self::GotoIf(
            this,
            TNode_IntegralT::new_BoolT(Self::IntPtrEqual(
                this,
                TNode_WordT::new_RawPtrT(old_sp),
                TNode_WordT::new_UintPtrT(Self::UintPtrConstant(this, 0)),
            )),
            &raw mut skip,
            goto_hint::kNone,
        );
        Self::CallCFunction_e79a(
            this,
            do_switch.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::Pointer()),
            make_pair_MachineType_7a4e(
                MachineType::Pointer(),
                Self::ExternalConstant(this, ExternalReference::isolate_address()),
            ),
        );
        Self::SetStackPointer(this, old_sp);
        Self::Goto(this, &raw mut skip);
        Self::Bind(this, &raw mut skip);
    }

    pub unsafe fn SwitchToTheCentralStackIfNeeded(this: *mut Self) -> TNode_RawPtrT {
        let mut old_sp = rt::room!(TypedCodeAssemblerVariable_RawPtrT);
        TypedCodeAssemblerVariable_RawPtrT::ctor_TNode_RawPtrT(
            &raw mut old_sp,
            Self::PointerConstant(this, std::ptr::null_mut::<rt::c_void>()),
            this,
        );
        let _old_sp = rt::guard(&raw mut old_sp);
        let mut no_switch = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut no_switch, this, CodeAssemblerLabel::kNonDeferred);
        let _no_switch = rt::guard(&raw mut no_switch);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut end, this, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(&raw mut end);
        let is_on_central_stack_flag = Self::LoadUint8FromRootRegister(
            this,
            Self::IntPtrConstant(this, IsolateData::is_on_central_stack_flag_offset() as isize),
        );
        Self::GotoIf(this, TNode_IntegralT::new_Uint8T(is_on_central_stack_flag), &raw mut no_switch, goto_hint::kNone);
        TypedCodeAssemblerVariable_RawPtrT::op_assign(&raw mut old_sp, Self::SwitchToTheCentralStack(this));
        Self::Goto(this, &raw mut no_switch);
        Self::Bind(this, &raw mut no_switch);
        TypedCodeAssemblerVariable_RawPtrT::value(&raw const old_sp)
    }

    pub unsafe fn TailCallRuntimeImpl(
        this: *mut Self,
        function: Runtime_FunctionId,
        arity: TNode_Int32T,
        context: TNode_Object,
        args: initializer_list_TNode_Object,
    ) {
        let result_size = (*Runtime::FunctionForId(function)).result_size as i32;
        let switch_to_the_central_stack: bool = (*(*this).state_).kind_ == code_kind::WASM_FUNCTION
            || (*(*this).state_).kind_ == code_kind::WASM_TO_JS_FUNCTION
            || (*(*this).state_).kind_ == code_kind::JS_TO_WASM_FUNCTION
            || (*(*this).state_).builtin_ == builtin::JSToWasmWrapper
            || (*(*this).state_).builtin_ == builtin::JSToWasmHandleReturns
            || (*(*this).state_).builtin_ == builtin::WasmToJsWrapperCSA
            || BuiltinLookup::IsWasmBuiltinId((*(*this).state_).builtin_);
        let centry = Builtins::RuntimeCEntry(result_size, switch_to_the_central_stack);
        let centry_code =
            Self::HeapConstantNoHole_Code(this, Builtins::code_handle(Isolate::builtins(Self::isolate(this)), centry));
        let argc = args.size() as i32;
        let call_descriptor = Linkage::GetRuntimeCallDescriptor(
            Self::zone(this),
            function,
            argc,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            LazyDeoptOnThrow::new(false),
        );
        let ref_ = Self::ExternalConstant(this, ExternalReference::Create(function));
        rt::large!(inputs, NodeArray_10);
        NodeArray_10::ctor(inputs);
        NodeArray_10::Add(inputs, centry_code.to_Node_ptr());
        for arg in rt::each(args.begin(), args.end()) {
            NodeArray_10::Add(inputs, (*arg).to_Node_ptr());
        }
        NodeArray_10::Add(inputs, ref_.to_Node_ptr());
        NodeArray_10::Add(inputs, arity.to_Node_ptr());
        NodeArray_10::Add(inputs, context.to_Node_ptr());
        RawMachineAssembler::TailCallN(
            Self::raw_assembler(this),
            call_descriptor,
            NodeArray_10::size(inputs),
            NodeArray_10::data(inputs),
        );
    }

    // LINT.IfChange
    pub unsafe fn CallStubN(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        // implicit nodes are target and optionally context.
        let implicit_nodes: i32 = if (*descriptor).HasContextParameter() { 2 } else { 1 };
        let argc: i32 = input_count.wrapping_sub(implicit_nodes);
        // Extra arguments not mentioned in the descriptor are passed on the stack.
        let stack_parameter_count: i32 = argc.wrapping_sub((*descriptor).GetRegisterParameterCount());
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            descriptor,
            stack_parameter_count,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            call_mode,
        );
        Self::CallPrologue(this);
        let return_value = RawMachineAssembler::CallN(Self::raw_assembler(this), call_descriptor, input_count, inputs);
        Self::HandleException(this, return_value);
        Self::CallEpilogue(this);
        return_value
    }

    pub unsafe fn TailCallStubImpl(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Code,
        context: TNode_Object,
        args: initializer_list_Node_ptr,
    ) {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            descriptor,
            (*descriptor).GetStackParameterCount(),
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        rt::large!(inputs, NodeArray_13);
        NodeArray_13::ctor(inputs);
        NodeArray_13::Add(inputs, target.to_Node_ptr());
        for arg in rt::values(args.begin(), args.end()) {
            NodeArray_13::Add(inputs, arg);
        }
        if (*descriptor).HasContextParameter() {
            NodeArray_13::Add(inputs, context.to_Node_ptr());
        }
        RawMachineAssembler::TailCallN(
            Self::raw_assembler(this),
            call_descriptor,
            NodeArray_13::size(inputs),
            NodeArray_13::data(inputs),
        );
    }

    pub unsafe fn CallStubRImpl(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Object,
        context: TNode_Object,
        args: initializer_list_Node_ptr,
    ) -> *mut Node {
        rt::large!(inputs, NodeArray_12);
        NodeArray_12::ctor(inputs);
        NodeArray_12::Add(inputs, target.to_Node_ptr());
        for arg in rt::values(args.begin(), args.end()) {
            NodeArray_12::Add(inputs, arg);
        }
        if (*descriptor).HasContextParameter() {
            NodeArray_12::Add(inputs, context.to_Node_ptr());
        }
        Self::CallStubN(this, call_mode, descriptor, NodeArray_12::size(inputs), NodeArray_12::data(inputs))
    }

    // LINT.IfChange
    pub unsafe fn CallJSStubImpl(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Object,
        context: TNode_Object,
        function: TNode_Object,
        mut new_target: optional_TNode_Object,
        arity: TNode_Int32T,
        mut dispatch_handle: optional_TNode_JSDispatchHandleT,
        args: initializer_list_Node_ptr,
    ) -> *mut Node {
        rt::large!(inputs, NodeArray_16);
        NodeArray_16::ctor(inputs);
        NodeArray_16::Add(inputs, target.to_Node_ptr());
        NodeArray_16::Add(inputs, function.to_Node_ptr());
        if new_target.to_bool() {
            NodeArray_16::Add(inputs, (*optional_TNode_Object::op_deref(&raw mut new_target)).to_Node_ptr());
        }
        NodeArray_16::Add(inputs, arity.to_Node_ptr());
        if dispatch_handle.to_bool() {
            NodeArray_16::Add(
                inputs,
                (*optional_TNode_JSDispatchHandleT::op_deref(&raw mut dispatch_handle)).to_Node_ptr(),
            );
        }
        for arg in rt::values(args.begin(), args.end()) {
            NodeArray_16::Add(inputs, arg);
        }
        if (*descriptor).HasContextParameter() {
            NodeArray_16::Add(inputs, context.to_Node_ptr());
        }
        Self::CallStubN(
            this,
            stub_call_mode::kCallCodeObject,
            descriptor,
            NodeArray_16::size(inputs),
            NodeArray_16::data(inputs),
        )
    }

    pub unsafe fn TailCallStubThenBytecodeDispatchImpl(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: *mut Node,
        context: *mut Node,
        args: initializer_list_Node_ptr,
    ) {
        let argc = args.size() as i32;
        // Extra arguments not mentioned in the descriptor are passed on the stack.
        let stack_parameter_count: i32 = argc.wrapping_sub((*descriptor).GetRegisterParameterCount());
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            descriptor,
            stack_parameter_count,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        rt::large!(inputs, NodeArray_8);
        NodeArray_8::ctor(inputs);
        NodeArray_8::Add(inputs, target);
        for arg in rt::values(args.begin(), args.end()) {
            NodeArray_8::Add(inputs, arg);
        }
        NodeArray_8::Add(inputs, context);
        RawMachineAssembler::TailCallN(
            Self::raw_assembler(this),
            call_descriptor,
            NodeArray_8::size(inputs),
            NodeArray_8::data(inputs),
        );
    }

    pub unsafe fn TailCallBytecodeDispatch_TNode_Object_bab4(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_RawPtrT,
        args: TNode_Object,
        args_4: TNode_IntPtrT,
        args_5: TNode_BytecodeArray,
        args_6: TNode_ExternalReference,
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
        let _cmp = CmpEQImpl_i32_usize((*descriptor).GetParameterCount().wrapping_add(1), size_of::<[i8; 5]>());
        rt::check!(_cmp, V8_Fatal, c"descriptor.GetParameterCount() + 1 == (sizeof(ArraySizeHelper(nodes)))");
        RawMachineAssembler::TailCallN(
            Self::raw_assembler(this),
            call_descriptor,
            size_of::<[i8; 5]>() as i32,
            &raw mut nodes as *const *mut Node,
        );
    }

    pub unsafe fn TailCallJSCode(
        this: *mut Self,
        code: TNode_Code,
        context: TNode_Context,
        function: TNode_JSFunction,
        new_target: TNode_Object,
        arg_count: TNode_Int32T,
        dispatch_handle: TNode_JSDispatchHandleT,
    ) {
        let descriptor = JSTrampolineDescriptor::new();
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Self::zone(this),
            &raw const descriptor.base.base.base,
            StaticCallInterfaceDescriptor_JSTrampolineDescriptor::GetStackParameterCount(),
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kFixedTargetRegister),
            Flags_Property_u8::new_Property(Operator::kNoProperties),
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
        let _cmp = CmpEQImpl_i32_usize(
            StaticCallInterfaceDescriptor_JSTrampolineDescriptor::GetParameterCount().wrapping_add(2),
            size_of::<[i8; 6]>(),
        );
        rt::check!(_cmp, V8_Fatal, c"descriptor.GetParameterCount() + 2 == (sizeof(ArraySizeHelper(nodes)))");
        RawMachineAssembler::TailCallN(
            Self::raw_assembler(this),
            call_descriptor,
            size_of::<[i8; 6]>() as i32,
            &raw mut nodes as *const *mut Node,
        );
    }

    pub unsafe fn CallCFunctionN(
        this: *mut Self,
        signature: *mut MachineSignature,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        let call_descriptor = Linkage::GetSimplifiedCDescriptor(
            Self::zone(this),
            signature,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            Flags_Property_u8::new_Property(Operator::kNoThrow),
        );
        RawMachineAssembler::CallN(Self::raw_assembler(this), call_descriptor, input_count, inputs)
    }

    pub unsafe fn CallCFunction_initializer_list_pair_MachineType_Node_ptr(
        this: *mut Self,
        function: *mut Node,
        return_type: optional_MachineType,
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
        condition: TNode_IntegralT,
        true_label: *mut CodeAssemblerLabel,
        goto_hint: GotoHint,
    ) {
        let mut false_label = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut false_label, this, CodeAssemblerLabel::kNonDeferred);
        let _false_label = rt::guard(&raw mut false_label);
        let mut branch_hint: BranchHint = branch_hint::kNone;
        if goto_hint == goto_hint::kLabel {
            branch_hint = branch_hint::kTrue;
        } else if goto_hint == goto_hint::kFallthrough {
            branch_hint = branch_hint::kFalse;
        }
        Self::Branch_TNode_IntegralT(this, condition, true_label, &raw mut false_label, branch_hint);
        Self::Bind(this, &raw mut false_label);
    }

    pub unsafe fn GotoIfNot(
        this: *mut Self,
        condition: TNode_IntegralT,
        false_label: *mut CodeAssemblerLabel,
        goto_hint: GotoHint,
    ) {
        let mut true_label = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut true_label, this, CodeAssemblerLabel::kNonDeferred);
        let _true_label = rt::guard(&raw mut true_label);
        let mut branch_hint: BranchHint = branch_hint::kNone;
        if goto_hint == goto_hint::kLabel {
            branch_hint = branch_hint::kFalse;
        } else if goto_hint == goto_hint::kFallthrough {
            branch_hint = branch_hint::kTrue;
        }
        Self::Branch_TNode_IntegralT(this, condition, &raw mut true_label, false_label, branch_hint);
        Self::Bind(this, &raw mut true_label);
    }

    pub unsafe fn Branch_TNode_IntegralT(
        this: *mut Self,
        condition: TNode_IntegralT,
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
        condition: TNode_BoolT,
        true_body: *const __Cr_function_fn_d0930,
        false_body: *const __Cr_function_fn_d0930,
    ) {
        let mut constant: i32 = 0;
        if Self::TryToInt32Constant(this, TNode_IntegralT::new_BoolT(condition), &raw mut constant) {
            if constant != 0 {
                __Cr_function_fn_d0930::call(true_body);
            } else {
                __Cr_function_fn_d0930::call(false_body);
            }
            return;
        }
        let mut vtrue = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut vtrue, this, CodeAssemblerLabel::kNonDeferred);
        let _vtrue = rt::guard(&raw mut vtrue);
        let mut vfalse = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut vfalse, this, CodeAssemblerLabel::kNonDeferred);
        let _vfalse = rt::guard(&raw mut vfalse);
        Self::Branch_TNode_IntegralT(
            this,
            TNode_IntegralT::new_BoolT(condition),
            &raw mut vtrue,
            &raw mut vfalse,
            branch_hint::kNone,
        );
        Self::Bind(this, &raw mut vtrue);
        __Cr_function_fn_d0930::call(true_body);
        Self::Bind(this, &raw mut vfalse);
        __Cr_function_fn_d0930::call(false_body);
    }

    pub unsafe fn Branch_TNode_BoolT_CodeAssemblerLabel_ptr_function_fn_(
        this: *mut Self,
        condition: TNode_BoolT,
        true_label: *mut CodeAssemblerLabel,
        false_body: *const __Cr_function_fn_d0930,
    ) {
        let mut constant: i32 = 0;
        if Self::TryToInt32Constant(this, TNode_IntegralT::new_BoolT(condition), &raw mut constant) {
            if constant != 0 {
                Self::Goto(this, true_label);
            } else {
                __Cr_function_fn_d0930::call(false_body);
            }
            return;
        }
        let mut vfalse = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut vfalse, this, CodeAssemblerLabel::kNonDeferred);
        let _vfalse = rt::guard(&raw mut vfalse);
        Self::Branch_TNode_IntegralT(
            this,
            TNode_IntegralT::new_BoolT(condition),
            true_label,
            &raw mut vfalse,
            branch_hint::kNone,
        );
        Self::Bind(this, &raw mut vfalse);
        __Cr_function_fn_d0930::call(false_body);
    }

    pub unsafe fn Branch_TNode_BoolT_function_fn_ref_CodeAssemblerLabel_(
        this: *mut Self,
        condition: TNode_BoolT,
        true_body: *const __Cr_function_fn_d0930,
        false_label: *mut CodeAssemblerLabel,
    ) {
        let mut constant: i32 = 0;
        if Self::TryToInt32Constant(this, TNode_IntegralT::new_BoolT(condition), &raw mut constant) {
            if constant != 0 {
                __Cr_function_fn_d0930::call(true_body);
            } else {
                Self::Goto(this, false_label);
            }
            return;
        }
        let mut vtrue = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut vtrue, this, CodeAssemblerLabel::kNonDeferred);
        let _vtrue = rt::guard(&raw mut vtrue);
        Self::Branch_TNode_IntegralT(
            this,
            TNode_IntegralT::new_BoolT(condition),
            &raw mut vtrue,
            false_label,
            branch_hint::kNone,
        );
        Self::Bind(this, &raw mut vtrue);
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
        let labels = Zone::AllocateArray_d8e2(Self::zone(this), case_count);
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
        let case_count: usize = (*cases).size();
        let labels = Zone::AllocateArray_d8e2(Self::zone(this), case_count);
        let mut i: usize = 0;
        rt::large!(case_values, SmallVector_i32_8);
        SmallVector_i32_8::ctor(case_values, case_count, rt::zeroed!(allocator_i32));
        let _case_values = rt::guard(case_values);
        for at_1 in rt::each((*cases).begin(), (*cases).end()) {
            let mut parts = *at_1;
            let value: *mut InstanceType = get_0_InstanceType_8a50(&raw mut parts);
            let label: *mut *mut CodeAssemblerLabel = get_1_InstanceType_ff84(&raw mut parts);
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

    // RawMachineAssembler delegate helpers:
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { RawMachineAssembler::isolate(Self::raw_assembler(this)) }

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

// The core implementation of Variable is stored through an indirection so
// that it can outlive the often block-scoped Variable declarations. This is
// needed to ensure that variable binding and merging through phis can
// properly be verified.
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
    pub unsafe fn ctor(this: *mut Self, assembler: *mut CodeAssembler, mut rep: MachineRepresentation) {
        (*this).impl_ = Zone::New_Impl_86bc(
            CodeAssembler::zone(assembler),
            &raw mut rep,
            &mut CodeAssemblerState::NextVariableId(CodeAssembler::state(assembler)),
        );
        (*this).state_ = CodeAssembler::state(assembler);
        set_Impl_ptr_7e4c::insert(&raw mut (*(*this).state_).variables_.base, &raw const (*this).impl_);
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
        set_Impl_ptr_7e4c::erase(&raw mut (*(*this).state_).variables_.base, &raw const (*this).impl_);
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
        (*this).label_ = Zone::New_RawMachineLabel_Type(
            CodeAssembler::zone(assembler),
            &mut if type_ as i32 == Self::kDeferred as i32 {
                RawMachineLabel::kDeferred
            } else {
                RawMachineLabel::kNonDeferred
            },
        );
        for i in 0..vars_count {
            *map_Impl_ptr_Node_ptr_ImplComparator::op_index(
                &raw mut (*this).variable_phis_,
                &raw const (**vars.add(i)).impl_,
            ) = std::ptr::null_mut::<Node>();
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        RawMachineLabel::dtor((*this).label_);
        map_Impl_ptr_e5d5::dtor(&raw mut (*this).variable_merges_);
        map_Impl_ptr_Node_ptr_ImplComparator::dtor(&raw mut (*this).variable_phis_);
    }

    pub unsafe fn MergeVariables(this: *mut Self) {
        (*this).merge_count_ = (*this).merge_count_.wrapping_add(1);
        let range_1: *mut ZoneSet_Impl_ptr_ImplComparator = &raw mut (*(*this).state_).variables_;
        let mut begin_1 = set_Impl_ptr_7e4c::begin(range_1 as *mut set_Impl_ptr_7e4c);
        let end_1 = set_Impl_ptr_7e4c::end(range_1 as *mut set_Impl_ptr_7e4c);
        while op_ne___tree_const_iterator_Impl_ptr_eb42_ref(begin_1, end_1) {
            let var = *__tree_const_iterator_Impl_ptr_eb42::op_deref(&raw const begin_1);
            let mut count: usize = 0;
            let node = (*var).value_;
            if !node.is_null() {
                let i = map_Impl_ptr_e5d5::find(&raw mut (*this).variable_merges_, &raw const var);
                if op_ne___map_iterator_9546_ref(i, map_Impl_ptr_e5d5::end(&raw mut (*this).variable_merges_)) {
                    __Cr_vector_Node_ptr_6063a::__Cr_push_back_Node_ptr_ref_92d29(
                        &raw mut (*__map_iterator_9546::op_arrow(&raw const i)).second,
                        &raw const node,
                    );
                    count = __Cr_vector_Node_ptr_6063a::size(
                        &raw const (*__map_iterator_9546::op_arrow(&raw const i)).second,
                    );
                } else {
                    count = 1;
                    {
                        rt::temp!(t_1, __Cr_vector_Node_ptr_6063a);
                        __Cr_vector_Node_ptr_6063a::ctor_Node_ptr_ref(t_1.p(), 1, &raw const node);
                        let a_2 = t_1.live();
                        __Cr_vector_Node_ptr_6063a::op_assign(
                            map_Impl_ptr_e5d5::op_index(&raw mut (*this).variable_merges_, &raw const var),
                            a_2,
                        )
                    };
                }
            }
            // If the label is already bound, we already know the set of variables to
            // merge and phi nodes have already been created.
            if (*this).bound_ {
                let phi = map_Impl_ptr_Node_ptr_ImplComparator::find(&raw mut (*this).variable_phis_, &raw const var);
                if op_ne___map_iterator_f568_ref(
                    phi,
                    map_Impl_ptr_Node_ptr_ImplComparator::end(&raw mut (*this).variable_phis_),
                ) {
                    RawMachineAssembler::AppendPhiInput(
                        (*(*this).state_).raw_assembler_.op_arrow(),
                        (*__map_iterator_f568::op_arrow(&raw const phi)).second,
                        node,
                    );
                } else {
                    let i = map_Impl_ptr_e5d5::find(&raw mut (*this).variable_merges_, &raw const var);
                    if op_ne___map_iterator_9546_ref(i, map_Impl_ptr_e5d5::end(&raw mut (*this).variable_merges_)) {}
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
        let range_1: *mut ZoneSet_Impl_ptr_ImplComparator = &raw mut (*(*this).state_).variables_;
        let mut begin_1 = set_Impl_ptr_7e4c::begin(range_1 as *mut set_Impl_ptr_7e4c);
        let end_1 = set_Impl_ptr_7e4c::end(range_1 as *mut set_Impl_ptr_7e4c);
        while op_ne___tree_const_iterator_Impl_ptr_eb42_ref(begin_1, end_1) {
            let var = *__tree_const_iterator_Impl_ptr_eb42::op_deref(&raw const begin_1);
            let mut shared_value: *mut Node = std::ptr::null_mut::<Node>();
            let i = map_Impl_ptr_e5d5::find(&raw mut (*this).variable_merges_, &raw const var);
            if op_ne___map_iterator_9546_ref(i, map_Impl_ptr_e5d5::end(&raw mut (*this).variable_merges_)) {
                let range_2: *mut __Cr_vector_Node_ptr_6063a =
                    &raw mut (*__map_iterator_9546::op_arrow(&raw const i)).second;
                for value in rt::values(
                    __Cr_vector_Node_ptr_6063a::begin(range_2).__i_,
                    __Cr_vector_Node_ptr_6063a::end(range_2).__i_,
                ) {
                    if value != shared_value {
                        if shared_value.is_null() {
                            shared_value = value;
                        } else {
                            *map_Impl_ptr_Node_ptr_ImplComparator::op_index(
                                &raw mut (*this).variable_phis_,
                                &raw const var,
                            ) = std::ptr::null_mut::<Node>();
                        }
                    }
                }
            }
            __tree_const_iterator_Impl_ptr_eb42::op_inc(&raw mut begin_1);
        }
        let mut begin_3 = map_Impl_ptr_Node_ptr_ImplComparator::begin(&raw mut (*this).variable_phis_);
        let end_3 = map_Impl_ptr_Node_ptr_ImplComparator::end(&raw mut (*this).variable_phis_);
        while op_ne___map_iterator_f568_ref(begin_3, end_3) {
            let var = *__map_iterator_f568::op_deref(&raw const begin_3);
            let var_impl = var.first;
            let i = map_Impl_ptr_e5d5::find(&raw mut (*this).variable_merges_, &raw const var_impl);
            let phi = RawMachineAssembler::Phi(
                (*(*this).state_).raw_assembler_.op_arrow(),
                (*var.first).rep_,
                (*this).merge_count_ as i32,
                __Cr_vector_Node_ptr_6063a::op_index(&raw mut (*__map_iterator_9546::op_arrow(&raw const i)).second, 0),
            );
            *map_Impl_ptr_Node_ptr_ImplComparator::op_index(&raw mut (*this).variable_phis_, &raw const var_impl) = phi;
            __map_iterator_f568::op_inc(&raw mut begin_3);
        }
        // Bind all variables to a merge phi, the common value along all paths or
        // null.
        let range_4: *mut ZoneSet_Impl_ptr_ImplComparator = &raw mut (*(*this).state_).variables_;
        let mut begin_4 = set_Impl_ptr_7e4c::begin(range_4 as *mut set_Impl_ptr_7e4c);
        let end_4 = set_Impl_ptr_7e4c::end(range_4 as *mut set_Impl_ptr_7e4c);
        while op_ne___tree_const_iterator_Impl_ptr_eb42_ref(begin_4, end_4) {
            let var = *__tree_const_iterator_Impl_ptr_eb42::op_deref(&raw const begin_4);
            let i = map_Impl_ptr_Node_ptr_ImplComparator::find(&raw mut (*this).variable_phis_, &raw const var);
            if op_ne___map_iterator_f568_ref(
                i,
                map_Impl_ptr_Node_ptr_ImplComparator::end(&raw mut (*this).variable_phis_),
            ) {
                (*var).value_ = (*__map_iterator_f568::op_arrow(&raw const i)).second;
            } else {
                let j = map_Impl_ptr_e5d5::find(&raw mut (*this).variable_merges_, &raw const var);
                if op_ne___map_iterator_9546_ref(j, map_Impl_ptr_e5d5::end(&raw mut (*this).variable_merges_))
                    && __Cr_vector_Node_ptr_6063a::size(
                        &raw const (*__map_iterator_9546::op_arrow(&raw const j)).second,
                    ) == (*this).merge_count_
                {
                    (*var).value_ = *__Cr_vector_Node_ptr_6063a::back(
                        &raw mut (*__map_iterator_9546::op_arrow(&raw const j)).second,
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
                __Cr_vector_Node_ptr_6063a::__Cr_push_back_Node_ptr_ref_92d29(
                    vector_vector_Node_ptr::op_index(&raw mut (*this).phi_inputs_, i),
                    __Cr_vector_Node_ptr_6063a::op_index(inputs, i),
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
        representations: *mut vector_MachineRepresentation,
    ) -> *const __Cr_vector_Node_ptr_6063a {
        __Cr_vector_Node_ptr_6063a::reserve(
            &raw mut (*this).phi_nodes_,
            vector_vector_Node_ptr::size(&raw const (*this).phi_inputs_),
        );
        let mut i: usize = 0;
        while i < vector_vector_Node_ptr::size(&raw const (*this).phi_inputs_) {
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_Node_ptr_ref_a80c3(
                &raw mut (*this).phi_nodes_,
                &mut Self::CreatePhi(
                    this,
                    *vector_MachineRepresentation::op_index(representations, i),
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
        vector_a344::push_back(&raw mut (*this).exception_handler_labels_, &raw const label);
    }

    pub unsafe fn PopExceptionHandler(this: *mut Self) {
        vector_a344::pop_back(&raw mut (*this).exception_handler_labels_);
    }
}

impl ScopedExceptionHandler {
    pub unsafe fn ctor(this: *mut Self, assembler: *mut CodeAssembler, label: *mut CodeAssemblerExceptionHandlerLabel) {
        (*this).has_handler_ = !label.is_null();
        (*this).assembler_ = assembler;
        (*this).compatibility_label_ = std::ptr::null_mut::<CodeAssemblerLabel>();
        (*this).label_ = unique_ptr_8f9f::new_c828();
        (*this).exception_ = std::ptr::null_mut::<TypedCodeAssemblerVariable_Object>();
        if (*this).has_handler_ {
            CodeAssemblerState::PushExceptionHandler(CodeAssembler::state((*this).assembler_), label);
        }
    }

    pub unsafe fn ctor_CodeAssemblerLabel_ptr(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        label: *mut CodeAssemblerLabel,
        exception: *mut TypedCodeAssemblerVariable_Object,
    ) {
        (*this).has_handler_ = !label.is_null();
        (*this).assembler_ = assembler;
        (*this).compatibility_label_ = label;
        (*this).label_ = unique_ptr_8f9f::new_c828();
        (*this).exception_ = exception;
        if (*this).has_handler_ {
            unique_ptr_8f9f::op_assign(
                &raw mut (*this).label_,
                &mut rt::scoped(make_unique_922a(assembler, CodeAssemblerLabel::kDeferred)).0,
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
            let mut skip = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(&raw mut skip, (*this).assembler_, CodeAssemblerLabel::kNonDeferred);
            let _skip = rt::guard(&raw mut skip);
            let inside_block = CodeAssemblerState::InsideBlock(CodeAssembler::state((*this).assembler_));
            if inside_block {
                CodeAssembler::Goto((*this).assembler_, &raw mut skip);
            }
            let mut e = TNode_JSAny::new();
            CodeAssembler::Bind_JSAny((*this).assembler_, (*this).label_.get(), &raw mut e);
            if !(*this).exception_.is_null() {
                TypedCodeAssemblerVariable_Object::op_assign((*this).exception_, TNode_Object::new_JSAny(e));
            }
            CodeAssembler::Goto((*this).assembler_, (*this).compatibility_label_);
            if inside_block {
                CodeAssembler::Bind((*this).assembler_, &raw mut skip);
            }
        }
        unique_ptr_8f9f::dtor(&raw mut (*this).label_);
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

// A "public" interface used by components outside of compiler directory to
// create code objects with TurboFan's backend. This class is mostly a thin
// shim around the RawMachineAssembler, and its primary job is to ensure that
// the innards of the RawMachineAssembler and other compiler implementation
// details don't leak outside of the compiler directory.
//
// V8 components that need to generate low-level code using this interface
// should include this header--and this header only--from the compiler
// directory (this is actually enforced). Since all interesting data
// structures are forward declared, it's not possible for clients to peek
// inside the compiler internals.
//
// In addition to providing isolation between TurboFan and code generation
// clients, CodeAssembler also provides an abstraction for creating variables
// and enhanced Label functionality to merge variable values along paths where
// they have differing values, including loops.
//
// The CodeAssembler itself is stateless (and instances are expected to be
// temporary-scoped and short-lived); all its state is encapsulated into
// a CodeAssemblerState instance.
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

// A scheduler to ensure deterministic builtin compilation regardless of
// v8_flags.concurrent_builtin_generation.
//
// Builtin jobs are compiled in three (3) stages: PrepareJob, ExecuteJob, and
// FinalizeJob.
//
// PrepareJob and FinalizeJob may allocate on the heap and must run on the
// main thread. ExecuteJob only allocates in the job's Zone and may run on a
// helper thread. To ensure deterministic builds, there must be a total order
// of all heap allocations across all spaces. In other words, there must be a
// single total order of PrepareJob and FinalizeJob calls.
//
// This order is enforced by batching according to zone size. For each batch,
//
//   1. In ascending order of job->FinalizeOrder(), call PrepareJob for each
//      job.
//   2. Call ExecuteJob for each job in the batch in any order, possibly in
//      parallel.
//   3. In ascending order of job->FinalizeOrder(), call FinalizeJob for each
//      job.
//
// Example use:
//
// BuiltinCompilationScheduler scheduler;
// scheduler.CompileCode(job1);
// scheduler.CompileCode(job2);
// scheduler.AwaitAndFinalizeCurrentBatch();
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssembler_BuiltinCompilationScheduler {
    pub builtins_installed_count_: i32,
    // The sum of the size of Zones of all queued jobs.
    pub current_batch_zone_size_: usize,
    // Only used when !v8_flags.concurrent_builtin_generation. Used to keep the
    // allocation order identical between generating builtins concurrently and
    // non-concurrently for reproducible builds.
    pub main_thread_output_queue_: deque_0f0e,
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
        Self { builtins_installed_count_: 0, current_batch_zone_size_: 0, main_thread_output_queue_: deque_0f0e::new() }
    }

    #[inline]
    pub unsafe fn builtins_installed_count(this: *const Self) -> i32 { (*this).builtins_installed_count_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssembler_CheckedNode_Object_0 {
    pub node_: *mut Node,
}

impl CodeAssembler_CheckedNode_Object_0 {
    #[inline]
    pub unsafe fn new(node: *mut Node, p2: *mut CodeAssembler, p3: *const i8) -> Self { Self { node_: node } }

    #[inline]
    pub unsafe fn to_TNode_Context_Context(this: *mut Self) -> TNode_Context {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Context::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSAny_JSAny(this: *mut Self) -> TNode_JSAny {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_JSAny::UncheckedCast((*this).node_)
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
    pub unsafe fn UncheckedCast_BoolT(this: *mut Self, value: *mut Node) -> TNode_BoolT {
        TNode_BoolT::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Boolean(this: *mut Self, value: *mut Node) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_ExternalReference(this: *mut Self, value: *mut Node) -> TNode_ExternalReference {
        TNode_ExternalReference::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Float16RawBitsT(this: *mut Self, value: *mut Node) -> TNode_Float16RawBitsT {
        TNode_Float16RawBitsT::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Float32T(this: *mut Self, value: *mut Node) -> TNode_Float32T {
        TNode_Float32T::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Float64T(this: *mut Self, value: *mut Node) -> TNode_Float64T {
        TNode_Float64T::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_HeapObject(this: *mut Self, value: *mut Node) -> TNode_HeapObject {
        TNode_HeapObject::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_I8x16T(this: *mut Self, value: *mut Node) -> TNode_I8x16T {
        TNode_I8x16T::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Int32T(this: *mut Self, value: *mut Node) -> TNode_Int32T {
        TNode_Int32T::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Int64T(this: *mut Self, value: *mut Node) -> TNode_Int64T {
        TNode_Int64T::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_IntPtrT(this: *mut Self, value: *mut Node) -> TNode_IntPtrT {
        TNode_IntPtrT::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_JSDispatchHandleT(this: *mut Self, value: *mut Node) -> TNode_JSDispatchHandleT {
        TNode_JSDispatchHandleT::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Object(this: *mut Self, value: *mut Node) -> TNode_Object {
        TNode_Object::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_PairT_Int32T_BoolT(this: *mut Self, value: *mut Node) -> TNode_PairT_Int32T_BoolT {
        TNode_PairT_Int32T_BoolT::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_PairT_Int64T_BoolT(this: *mut Self, value: *mut Node) -> TNode_PairT_Int64T_BoolT {
        TNode_PairT_Int64T_BoolT::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_PairT_IntPtrT_BoolT(this: *mut Self, value: *mut Node) -> TNode_PairT_IntPtrT_BoolT {
        TNode_PairT_IntPtrT_BoolT::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_PairT_Word32T_Word32T(
        this: *mut Self,
        value: *mut Node,
    ) -> TNode_PairT_Word32T_Word32T {
        TNode_PairT_Word32T_Word32T::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_RawPtrT(this: *mut Self, value: *mut Node) -> TNode_RawPtrT {
        TNode_RawPtrT::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Smi(this: *mut Self, value: *mut Node) -> TNode_Smi { TNode_Smi::UncheckedCast(value) }

    #[inline]
    pub unsafe fn UncheckedCast_TaggedIndex(this: *mut Self, value: *mut Node) -> TNode_TaggedIndex {
        TNode_TaggedIndex::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Uint16T(this: *mut Self, value: *mut Node) -> TNode_Uint16T {
        TNode_Uint16T::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Uint32T(this: *mut Self, value: *mut Node) -> TNode_Uint32T {
        TNode_Uint32T::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Uint64T(this: *mut Self, value: *mut Node) -> TNode_Uint64T {
        TNode_Uint64T::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Uint8T(this: *mut Self, value: *mut Node) -> TNode_Uint8T {
        TNode_Uint8T::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_UintPtrT(this: *mut Self, value: *mut Node) -> TNode_UintPtrT {
        TNode_UintPtrT::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Word32T(this: *mut Self, value: *mut Node) -> TNode_Word32T {
        TNode_Word32T::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Word64T(this: *mut Self, value: *mut Node) -> TNode_Word64T {
        TNode_Word64T::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_WordT(this: *mut Self, value: *mut Node) -> TNode_WordT {
        TNode_WordT::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn UncheckedCast_Code_HeapObject(this: *mut Self, value: TNode_HeapObject) -> TNode_Code {
        TNode_Code::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn UncheckedCast_HeapNumber_HeapObject(this: *mut Self, value: TNode_HeapObject) -> TNode_HeapNumber {
        TNode_HeapNumber::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn UncheckedCast_HeapObject_HeapObject(this: *mut Self, value: TNode_HeapObject) -> TNode_HeapObject {
        TNode_HeapObject::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn UncheckedCast_Object_Object(this: *mut Self, value: TNode_Object) -> TNode_Object {
        TNode_Object::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn UncheckedCast_Smi_Smi(this: *mut Self, value: TNode_Smi) -> TNode_Smi {
        TNode_Smi::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn UncheckedCast_String__HeapObject(this: *mut Self, value: TNode_HeapObject) -> TNode_String_ {
        TNode_String_::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn UncheckedCast_String__String_(this: *mut Self, value: TNode_String_) -> TNode_String_ {
        TNode_String_::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn UncheckedCast_UintPtrT_WordT(this: *mut Self, value: TNode_WordT) -> TNode_UintPtrT {
        TNode_UintPtrT::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn UncheckedCast_Number_HeapNumber(this: *mut Self, value: TNode_HeapNumber) -> TNode_Number {
        TNode_Number::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn UncheckedCast_Number_Smi(this: *mut Self, value: TNode_Smi) -> TNode_Number {
        TNode_Number::UncheckedCast(value.to_Node_ptr())
    }

    // ReinterpretCast<T>(v) has the power to cast even when the type of v is
    // unrelated to T. Use with care.
    #[inline]
    pub unsafe fn ReinterpretCast_BoolT(this: *mut Self, value: *mut Node) -> TNode_BoolT {
        TNode_BoolT::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn ReinterpretCast_IntPtrT(this: *mut Self, value: *mut Node) -> TNode_IntPtrT {
        TNode_IntPtrT::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn ReinterpretCast_RawPtrT(this: *mut Self, value: *mut Node) -> TNode_RawPtrT {
        TNode_RawPtrT::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn ReinterpretCast_Uint64T(this: *mut Self, value: *mut Node) -> TNode_Uint64T {
        TNode_Uint64T::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn ReinterpretCast_UintPtrT(this: *mut Self, value: *mut Node) -> TNode_UintPtrT {
        TNode_UintPtrT::UncheckedCast(value)
    }

    #[inline]
    pub unsafe fn Cast(this: *mut Self, value: *mut Node, location: *const i8) -> CodeAssembler_CheckedNode_Object_0 {
        CodeAssembler_CheckedNode_Object_0::new(value, this, location)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint64Constant(this: *mut Self, value: usize) -> TNode_Uint64T {
        Self::Unsigned_TNode_Word64T(
            this,
            TNode_Word64T::new_Int64T(Self::Int64Constant(this, bit_cast_isize_usize(&raw const value))),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn UniqueUint32Constant(this: *mut Self, value: i32) -> TNode_Uint32T {
        Self::Unsigned_TNode_Word32T(
            this,
            TNode_Word32T::new_Int32T(Self::UniqueInt32Constant(this, bit_cast_i32_i32(&raw const value))),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint32Constant(this: *mut Self, value: u32) -> TNode_Uint32T {
        Self::Unsigned_TNode_Word32T(
            this,
            TNode_Word32T::new_Int32T(Self::Int32Constant(this, bit_cast_i32_u32(&raw const value))),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint64HighWordConstant(this: *mut Self, value: usize) -> TNode_Uint32T {
        Self::Uint32Constant(this, (value >> 32) as u32)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint64HighWordConstantNoLowWord(this: *mut Self, value: usize) -> TNode_Uint32T {
        Self::Uint64HighWordConstant(this, value)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint64LowWordConstant(this: *mut Self, value: usize) -> TNode_Uint32T {
        Self::Uint32Constant(this, value as u32)
    }

    #[inline]
    pub unsafe fn UintPtrConstant(this: *mut Self, value: usize) -> TNode_UintPtrT {
        Self::Unsigned(
            this,
            TNode_WordT::new_IntPtrT(Self::IntPtrConstant(this, bit_cast_isize_usize(&raw const value))),
        )
    }

    #[inline]
    pub unsafe fn UniqueUintPtrConstant(this: *mut Self, value: usize) -> TNode_UintPtrT {
        Self::Unsigned(
            this,
            TNode_WordT::new_IntPtrT(Self::UniqueIntPtrConstant(this, bit_cast_isize_usize(&raw const value))),
        )
    }

    #[inline]
    pub unsafe fn PointerConstant(this: *mut Self, value: *mut rt::c_void) -> TNode_RawPtrT {
        Self::ReinterpretCast_RawPtrT(this, Self::IntPtrConstant(this, value as usize as isize).to_Node_ptr())
    }

    #[inline]
    pub unsafe fn HeapConstantNoHole_Code(this: *mut Self, object: Handle_Code) -> TNode_Code {
        Self::UncheckedCast_Code_HeapObject(
            this,
            Self::UntypedHeapConstantNoHole(this, Handle_HeapObject::new_Code(object)),
        )
    }

    #[inline]
    pub unsafe fn HeapConstantNoHole_HeapNumber(this: *mut Self, object: Handle_HeapNumber) -> TNode_HeapNumber {
        Self::UncheckedCast_HeapNumber_HeapObject(
            this,
            Self::UntypedHeapConstantNoHole(this, Handle_HeapObject::new_HeapNumber(object)),
        )
    }

    #[inline]
    pub unsafe fn HeapConstantNoHole_String_(this: *mut Self, object: Handle_String_) -> TNode_String_ {
        Self::UncheckedCast_String__HeapObject(
            this,
            Self::UntypedHeapConstantNoHole(this, Handle_HeapObject::new_String_(object)),
        )
    }

    #[inline]
    pub unsafe fn HeapConstantMaybeHole_HeapObject(this: *mut Self, object: Handle_HeapObject) -> TNode_HeapObject {
        Self::UncheckedCast_HeapObject_HeapObject(this, Self::UntypedHeapConstantMaybeHole(this, object))
    }

    #[inline]
    pub unsafe fn Int32TrueConstant(this: *mut Self) -> TNode_BoolT {
        Self::ReinterpretCast_BoolT(this, Self::Int32Constant(this, 1).to_Node_ptr())
    }

    #[inline]
    pub unsafe fn Int32FalseConstant(this: *mut Self) -> TNode_BoolT {
        Self::ReinterpretCast_BoolT(this, Self::Int32Constant(this, 0).to_Node_ptr())
    }

    #[inline]
    pub unsafe fn BoolConstant(this: *mut Self, value: bool) -> TNode_BoolT {
        if value { Self::Int32TrueConstant(this) } else { Self::Int32FalseConstant(this) }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ExternalPointerHandleNullConstant(this: *mut Self) -> TNode_ExternalPointerHandleT {
        Self::ReinterpretCast_ExternalPointerHandleT(this, Self::Uint32Constant(this, 0).to_Node_ptr())
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Signed_TNode_Word32T(this: *mut Self, x: TNode_Word32T) -> TNode_Int32T {
        Self::UncheckedCast_Int32T_Word32T(this, x)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Signed_TNode_Word64T(this: *mut Self, x: TNode_Word64T) -> TNode_Int64T {
        Self::UncheckedCast_Int64T_Word64T(this, x)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Signed(this: *mut Self, x: TNode_WordT) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT_WordT(this, x)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Unsigned_TNode_Word32T(this: *mut Self, x: TNode_Word32T) -> TNode_Uint32T {
        Self::UncheckedCast_Uint32T_Word32T(this, x)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Unsigned_TNode_Word64T(this: *mut Self, x: TNode_Word64T) -> TNode_Uint64T {
        Self::UncheckedCast_Uint64T_Word64T(this, x)
    }

    #[inline]
    pub unsafe fn Unsigned(this: *mut Self, x: TNode_WordT) -> TNode_UintPtrT {
        Self::UncheckedCast_UintPtrT_WordT(this, x)
    }

    pub const kTargetParameterIndex: i32 = kJSCallClosureParameterIndex;

    #[inline]
    pub unsafe fn Parameter_Context(this: *mut Self, value: i32, loc: SourceLocation) -> TNode_Context {
        rt::large!(message, stringstream);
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
            string::size(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::AllocateArray_i8_i8_array(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            )
        };
        CodeAssembler_CheckedNode_Object_0::to_TNode_Context_Context(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn UncheckedParameter_JSDispatchHandleT(this: *mut Self, value: i32) -> TNode_JSDispatchHandleT {
        Self::UncheckedCast_JSDispatchHandleT(this, Self::UntypedParameter(this, value))
    }
}

// Hack for supporting SourceLocation alongside template packs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssembler_MessageWithSourceLocation {
    pub message: *const i8,
    pub loc: SourceLocation,
}

impl CodeAssembler_MessageWithSourceLocation {
    // Allow implicit construction, necessary for the hack.
    // NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new(message: *const i8, loc: SourceLocation) -> Self { Self { message, loc } }
}

impl CodeAssembler {
    #[inline]
    pub unsafe fn Bind_JSAny(this: *mut Self, label: *mut CodeAssemblerExceptionHandlerLabel, phis: *mut TNode_JSAny) {
        Self::Bind(
            this,
            CodeAssemblerParameterizedLabelBase::plain_label(label as *mut CodeAssemblerParameterizedLabelBase),
        );
        CodeAssemblerExceptionHandlerLabel::CreatePhis(label, phis);
    }

    #[inline]
    pub unsafe fn Load_RawPtrT(this: *mut Self, base: *mut Node) -> TNode_RawPtrT {
        Self::UncheckedCast_RawPtrT(this, Self::Load(this, MachineTypeOf_RawPtrT::value, base))
    }

    #[inline]
    pub unsafe fn Load_RawPtrT_TNode_WordT(this: *mut Self, base: *mut Node, offset: TNode_WordT) -> TNode_RawPtrT {
        Self::UncheckedCast_RawPtrT(
            this,
            Self::Load_Node_ptr(this, MachineTypeOf_RawPtrT::value, base, offset.to_Node_ptr()),
        )
    }

    pub unsafe fn AtomicAdd_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode_Word32T {
        Self::AtomicAdd(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn AtomicSub_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode_Word32T {
        Self::AtomicSub(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn AtomicAnd_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode_Word32T {
        Self::AtomicAnd(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn AtomicOr_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode_Word32T {
        Self::AtomicOr(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn AtomicXor_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode_Word32T {
        Self::AtomicXor(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    #[inline]
    pub unsafe fn WordShr_TNode_UintPtrT(
        this: *mut Self,
        left: TNode_UintPtrT,
        right: TNode_IntegralT,
    ) -> TNode_UintPtrT {
        Self::Unsigned(this, Self::WordShr_TNode_IntegralT(this, TNode_WordT::new_UintPtrT(left), right))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn WordSar_TNode_IntPtrT_TNode_IntegralT(
        this: *mut Self,
        left: TNode_IntPtrT,
        right: TNode_IntegralT,
    ) -> TNode_IntPtrT {
        Self::Signed(this, Self::WordSar_TNode_IntegralT(this, TNode_WordT::new_IntPtrT(left), right))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn WordShl_TNode_IntPtrT(this: *mut Self, left: TNode_IntPtrT, right: TNode_IntegralT) -> TNode_IntPtrT {
        Self::Signed(this, Self::WordShl_TNode_IntegralT(this, TNode_WordT::new_IntPtrT(left), right))
    }

    #[inline]
    pub unsafe fn WordShl_TNode_UintPtrT(
        this: *mut Self,
        left: TNode_UintPtrT,
        right: TNode_IntegralT,
    ) -> TNode_UintPtrT {
        Self::Unsigned(this, Self::WordShl_TNode_IntegralT(this, TNode_WordT::new_UintPtrT(left), right))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Shl_TNode_Int32T(this: *mut Self, left: TNode_Int32T, right: TNode_Int32T) -> TNode_Int32T {
        Self::Signed_TNode_Word32T(
            this,
            Self::Word32Shl_TNode_Word32T(this, TNode_Word32T::new_Int32T(left), TNode_Word32T::new_Int32T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Shl_TNode_Uint32T(this: *mut Self, left: TNode_Uint32T, right: TNode_Uint32T) -> TNode_Uint32T {
        Self::Unsigned_TNode_Word32T(
            this,
            Self::Word32Shl_TNode_Word32T(this, TNode_Word32T::new_Uint32T(left), TNode_Word32T::new_Uint32T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Shr_TNode_Uint32T(this: *mut Self, left: TNode_Uint32T, right: TNode_Uint32T) -> TNode_Uint32T {
        Self::Unsigned_TNode_Word32T(
            this,
            Self::Word32Shr_TNode_Word32T(this, TNode_Word32T::new_Uint32T(left), TNode_Word32T::new_Uint32T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Sar_TNode_Int32T(this: *mut Self, left: TNode_Int32T, right: TNode_Int32T) -> TNode_Int32T {
        Self::Signed_TNode_Word32T(
            this,
            Self::Word32Sar_TNode_Word32T(this, TNode_Word32T::new_Int32T(left), TNode_Word32T::new_Int32T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word64Shl(this: *mut Self, left: TNode_Uint64T, right: TNode_Uint64T) -> TNode_Uint64T {
        Self::Unsigned_TNode_Word64T(
            this,
            Self::Word64Shl_TNode_Word64T(this, TNode_Word64T::new_Uint64T(left), TNode_Word64T::new_Uint64T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word64Shr(this: *mut Self, left: TNode_Int64T, right: TNode_Uint64T) -> TNode_Int64T {
        Self::Signed_TNode_Word64T(
            this,
            Self::Word64Shr_TNode_Word64T(this, TNode_Word64T::new_Int64T(left), TNode_Word64T::new_Uint64T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word64Shr_TNode_Uint64T(this: *mut Self, left: TNode_Uint64T, right: TNode_Uint64T) -> TNode_Uint64T {
        Self::Unsigned_TNode_Word64T(
            this,
            Self::Word64Shr_TNode_Word64T(this, TNode_Word64T::new_Uint64T(left), TNode_Word64T::new_Uint64T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word64Sar(this: *mut Self, left: TNode_Int64T, right: TNode_Int64T) -> TNode_Int64T {
        Self::Signed_TNode_Word64T(
            this,
            Self::Word64Sar_TNode_Word64T(this, TNode_Word64T::new_Int64T(left), TNode_Word64T::new_Int64T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word64And(this: *mut Self, left: TNode_Uint64T, right: TNode_Uint64T) -> TNode_Uint64T {
        Self::Unsigned_TNode_Word64T(
            this,
            Self::Word64And_TNode_Word64T(this, TNode_Word64T::new_Uint64T(left), TNode_Word64T::new_Uint64T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word64Xor(this: *mut Self, left: TNode_Uint64T, right: TNode_Uint64T) -> TNode_Uint64T {
        Self::Unsigned_TNode_Word64T(
            this,
            Self::Word64Xor_TNode_Word64T(this, TNode_Word64T::new_Uint64T(left), TNode_Word64T::new_Uint64T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word64Not(this: *mut Self, value: TNode_Uint64T) -> TNode_Uint64T {
        Self::Unsigned_TNode_Word64T(this, Self::Word64Not_TNode_Word64T(this, TNode_Word64T::new_Uint64T(value)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn WordAnd_TNode_IntPtrT(this: *mut Self, left: TNode_IntPtrT, right: TNode_IntPtrT) -> TNode_IntPtrT {
        Self::Signed(this, Self::WordAnd(this, TNode_WordT::new_IntPtrT(left), TNode_WordT::new_IntPtrT(right)))
    }

    #[inline]
    pub unsafe fn WordAnd_TNode_UintPtrT(
        this: *mut Self,
        left: TNode_UintPtrT,
        right: TNode_UintPtrT,
    ) -> TNode_UintPtrT {
        Self::Unsigned(this, Self::WordAnd(this, TNode_WordT::new_UintPtrT(left), TNode_WordT::new_UintPtrT(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32And_TNode_Int32T(this: *mut Self, left: TNode_Int32T, right: TNode_Int32T) -> TNode_Int32T {
        Self::Signed_TNode_Word32T(
            this,
            Self::Word32And_TNode_Word32T(this, TNode_Word32T::new_Int32T(left), TNode_Word32T::new_Int32T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32And_TNode_Uint32T(this: *mut Self, left: TNode_Uint32T, right: TNode_Uint32T) -> TNode_Uint32T {
        Self::Unsigned_TNode_Word32T(
            this,
            Self::Word32And_TNode_Word32T(this, TNode_Word32T::new_Uint32T(left), TNode_Word32T::new_Uint32T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn WordOr_TNode_IntPtrT(this: *mut Self, left: TNode_IntPtrT, right: TNode_IntPtrT) -> TNode_IntPtrT {
        Self::Signed(this, Self::WordOr(this, TNode_WordT::new_IntPtrT(left), TNode_WordT::new_IntPtrT(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Or_TNode_Int32T(this: *mut Self, left: TNode_Int32T, right: TNode_Int32T) -> TNode_Int32T {
        Self::Signed_TNode_Word32T(
            this,
            Self::Word32Or_TNode_Word32T(this, TNode_Word32T::new_Int32T(left), TNode_Word32T::new_Int32T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Or_TNode_Uint32T(this: *mut Self, left: TNode_Uint32T, right: TNode_Uint32T) -> TNode_Uint32T {
        Self::Unsigned_TNode_Word32T(
            this,
            Self::Word32Or_TNode_Word32T(this, TNode_Word32T::new_Uint32T(left), TNode_Word32T::new_Uint32T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn WordNot_TNode_IntPtrT(this: *mut Self, a: TNode_IntPtrT) -> TNode_IntPtrT {
        Self::Signed(this, Self::WordNot(this, TNode_WordT::new_IntPtrT(a)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32BitwiseNot(this: *mut Self, a: TNode_Int32T) -> TNode_Int32T {
        Self::Signed_TNode_Word32T(this, Self::Word32BitwiseNot_TNode_Word32T(this, TNode_Word32T::new_Int32T(a)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Or(this: *mut Self, left: TNode_BoolT, right: TNode_BoolT) -> TNode_BoolT {
        Self::UncheckedCast_BoolT_Word32T(
            this,
            Self::Word32Or_TNode_Word32T(this, TNode_Word32T::new_BoolT(left), TNode_Word32T::new_BoolT(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32And_TNode_BoolT(this: *mut Self, left: TNode_BoolT, right: TNode_BoolT) -> TNode_BoolT {
        Self::UncheckedCast_BoolT_Word32T(
            this,
            Self::Word32And_TNode_Word32T(this, TNode_Word32T::new_BoolT(left), TNode_Word32T::new_BoolT(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Int32Add(this: *mut Self, left: TNode_Int32T, right: TNode_Int32T) -> TNode_Int32T {
        Self::Signed_TNode_Word32T(
            this,
            Self::Int32Add_TNode_Word32T(this, TNode_Word32T::new_Int32T(left), TNode_Word32T::new_Int32T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint32Add(this: *mut Self, left: TNode_Uint32T, right: TNode_Uint32T) -> TNode_Uint32T {
        Self::Unsigned_TNode_Word32T(
            this,
            Self::Int32Add_TNode_Word32T(this, TNode_Word32T::new_Uint32T(left), TNode_Word32T::new_Uint32T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint32Sub(this: *mut Self, left: TNode_Uint32T, right: TNode_Uint32T) -> TNode_Uint32T {
        Self::Unsigned_TNode_Word32T(
            this,
            Self::Int32Sub_TNode_Word32T(this, TNode_Word32T::new_Uint32T(left), TNode_Word32T::new_Uint32T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Int32Sub(this: *mut Self, left: TNode_Int32T, right: TNode_Int32T) -> TNode_Int32T {
        Self::Signed_TNode_Word32T(
            this,
            Self::Int32Sub_TNode_Word32T(this, TNode_Word32T::new_Int32T(left), TNode_Word32T::new_Int32T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Int32Mul(this: *mut Self, left: TNode_Int32T, right: TNode_Int32T) -> TNode_Int32T {
        Self::Signed_TNode_Word32T(
            this,
            Self::Int32Mul_TNode_Word32T(this, TNode_Word32T::new_Int32T(left), TNode_Word32T::new_Int32T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint32Mul(this: *mut Self, left: TNode_Uint32T, right: TNode_Uint32T) -> TNode_Uint32T {
        Self::Unsigned_TNode_Word32T(
            this,
            Self::Int32Mul_TNode_Word32T(this, TNode_Word32T::new_Uint32T(left), TNode_Word32T::new_Uint32T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint64Add(this: *mut Self, left: TNode_Uint64T, right: TNode_Uint64T) -> TNode_Uint64T {
        Self::Unsigned_TNode_Word64T(
            this,
            Self::Int64Add(this, TNode_Word64T::new_Uint64T(left), TNode_Word64T::new_Uint64T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Int64Sub(this: *mut Self, left: TNode_Int64T, right: TNode_Int64T) -> TNode_Int64T {
        Self::Signed_TNode_Word64T(
            this,
            Self::Int64Sub_TNode_Word64T(this, TNode_Word64T::new_Int64T(left), TNode_Word64T::new_Int64T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint64Sub(this: *mut Self, left: TNode_Uint64T, right: TNode_Uint64T) -> TNode_Uint64T {
        Self::Unsigned_TNode_Word64T(
            this,
            Self::Int64Sub_TNode_Word64T(this, TNode_Word64T::new_Uint64T(left), TNode_Word64T::new_Uint64T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Uint64Mul(this: *mut Self, left: TNode_Uint64T, right: TNode_Uint64T) -> TNode_Uint64T {
        Self::Unsigned_TNode_Word64T(
            this,
            Self::Int64Mul(this, TNode_Word64T::new_Uint64T(left), TNode_Word64T::new_Uint64T(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn IntPtrAdd_TNode_IntPtrT(this: *mut Self, left: TNode_IntPtrT, right: TNode_IntPtrT) -> TNode_IntPtrT {
        Self::Signed(this, Self::IntPtrAdd(this, TNode_WordT::new_IntPtrT(left), TNode_WordT::new_IntPtrT(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn IntPtrSub_TNode_IntPtrT(this: *mut Self, left: TNode_IntPtrT, right: TNode_IntPtrT) -> TNode_IntPtrT {
        Self::Signed(this, Self::IntPtrSub(this, TNode_WordT::new_IntPtrT(left), TNode_WordT::new_IntPtrT(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn IntPtrMul_TNode_IntPtrT(this: *mut Self, left: TNode_IntPtrT, right: TNode_IntPtrT) -> TNode_IntPtrT {
        Self::Signed(this, Self::IntPtrMul(this, TNode_WordT::new_IntPtrT(left), TNode_WordT::new_IntPtrT(right)))
    }

    #[inline]
    pub unsafe fn UintPtrAdd(this: *mut Self, left: TNode_UintPtrT, right: TNode_UintPtrT) -> TNode_UintPtrT {
        Self::Unsigned(this, Self::IntPtrAdd(this, TNode_WordT::new_UintPtrT(left), TNode_WordT::new_UintPtrT(right)))
    }

    #[inline]
    pub unsafe fn UintPtrSub(this: *mut Self, left: TNode_UintPtrT, right: TNode_UintPtrT) -> TNode_UintPtrT {
        Self::Unsigned(this, Self::IntPtrSub(this, TNode_WordT::new_UintPtrT(left), TNode_WordT::new_UintPtrT(right)))
    }

    #[inline]
    pub unsafe fn RawPtrAdd(this: *mut Self, left: TNode_RawPtrT, right: TNode_IntPtrT) -> TNode_RawPtrT {
        Self::ReinterpretCast_RawPtrT(
            this,
            Self::IntPtrAdd(this, TNode_WordT::new_RawPtrT(left), TNode_WordT::new_IntPtrT(right)).to_Node_ptr(),
        )
    }

    #[inline]
    pub unsafe fn RawPtrSub(this: *mut Self, left: TNode_RawPtrT, right: TNode_IntPtrT) -> TNode_RawPtrT {
        Self::ReinterpretCast_RawPtrT(
            this,
            Self::IntPtrSub(this, TNode_WordT::new_RawPtrT(left), TNode_WordT::new_IntPtrT(right)).to_Node_ptr(),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn RawPtrSub_TNode_RawPtrT(this: *mut Self, left: TNode_RawPtrT, right: TNode_RawPtrT) -> TNode_IntPtrT {
        Self::Signed(this, Self::IntPtrSub(this, TNode_WordT::new_RawPtrT(left), TNode_WordT::new_RawPtrT(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn WordShr_TNode_IntPtrT(this: *mut Self, value: TNode_IntPtrT, shift: i32) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT_WordT(this, Self::WordShr(this, TNode_WordT::new_IntPtrT(value), shift))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn WordSar_TNode_IntPtrT_i32(this: *mut Self, value: TNode_IntPtrT, shift: i32) -> TNode_IntPtrT {
        Self::UncheckedCast_IntPtrT_WordT(this, Self::WordSar(this, TNode_WordT::new_IntPtrT(value), shift))
    }

    #[inline]
    pub unsafe fn Word32And(this: *mut Self, left: TNode_Word32T, right: i32) -> TNode_Word32T {
        Self::Word32And_TNode_Word32T(this, left, TNode_Word32T::new_Int32T(Self::Int32Constant(this, right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn Word32Shl(this: *mut Self, left: TNode_Int32T, right: i32) -> TNode_Int32T {
        Self::Word32Shl_TNode_Int32T(this, left, Self::Int32Constant(this, right))
    }

    #[inline]
    pub unsafe fn Word32Equal(this: *mut Self, left: TNode_Word32T, right: i32) -> TNode_BoolT {
        Self::Word32Equal_TNode_Word32T(this, left, TNode_Word32T::new_Int32T(Self::Int32Constant(this, right)))
    }

    // A specialized version of TailCallBuiltin for builtins with JS linkage.
    // The JS arguments (including receiver) must already be on the stack.
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn TailCallJSBuiltin(
        this: *mut Self,
        id: Builtin,
        context: TNode_Object,
        function: TNode_Object,
        new_target: TNode_Object,
        arg_count: TNode_Int32T,
        dispatch_handle: TNode_JSDispatchHandleT,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole_Code(this, callable.code());
        Self::TailCallStub_TNode_Object_ffcb(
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

    // Call to a C function.
    #[inline]
    pub unsafe fn CallCFunction_0287(
        this: *mut Self,
        function: *mut Node,
        return_type: optional_MachineType,
        cargs: pair_MachineType_0b8e,
        cargs_4: pair_MachineType_TNode_RawPtrT,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[
                    pair_MachineType_Node_ptr::new_MachineType_9a0e(cargs),
                    pair_MachineType_Node_ptr::new_MachineType_TNode_RawPtrT_0(cargs_4),
                ] as *const [pair_MachineType_Node_ptr; 2]
                    as *const pair_MachineType_Node_ptr,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn CallCFunction_e79a(
        this: *mut Self,
        function: *mut Node,
        return_type: optional_MachineType,
        cargs: pair_MachineType_0b8e,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[pair_MachineType_Node_ptr::new_MachineType_9a0e(cargs)]
                    as *const [pair_MachineType_Node_ptr; 1]
                    as *const pair_MachineType_Node_ptr,
                __size_: 1,
            },
        )
    }

    #[inline]
    pub unsafe fn state(this: *mut Self) -> *mut CodeAssemblerState { (*this).state_ }
}

// TODO(solanes, v8:6949): this class should be merged into
// TypedCodeAssemblerVariable. It's required to be separate for
// CodeAssemblerVariableLists.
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
pub struct TypedCodeAssemblerVariable_Object {
    pub base: CodeAssemblerVariable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedCodeAssemblerVariable_RawPtrT {
    pub base: CodeAssemblerVariable,
}

impl rt::Destroy for TypedCodeAssemblerVariable_RawPtrT {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedCodeAssemblerVariable_RawPtrT) { TypedCodeAssemblerVariable_RawPtrT::dtor(this) }
}

impl TypedCodeAssemblerVariable_RawPtrT {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeAssemblerVariable::dtor(this as *mut CodeAssemblerVariable); }

    #[inline]
    pub unsafe fn ctor_TNode_RawPtrT(this: *mut Self, initial_value: TNode_RawPtrT, assembler: *mut CodeAssembler) {
        CodeAssemblerVariable::ctor_Node_ptr(
            this as *mut CodeAssemblerVariable,
            assembler,
            PhiMachineRepresentationOf_RawPtrT,
            initial_value.to_Node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> TNode_RawPtrT {
        TNode_RawPtrT::UncheckedCast(CodeAssemblerVariable::value(this as *const CodeAssemblerVariable))
    }
}

impl TypedCodeAssemblerVariable_Object {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: TNode_Object) {
        CodeAssemblerVariable::Bind(this as *mut CodeAssemblerVariable, value.to_Node_ptr());
    }
}

impl TypedCodeAssemblerVariable_RawPtrT {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: TNode_RawPtrT) {
        CodeAssemblerVariable::Bind(this as *mut CodeAssemblerVariable, value.to_Node_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerLabel {
    pub bound_: bool,
    pub merge_count_: usize,
    pub state_: *mut CodeAssemblerState,
    pub label_: *mut RawMachineLabel,
    // Map of variables that need to be merged to their phi nodes (or placeholders
    // for those phis).
    pub variable_phis_: map_Impl_ptr_Node_ptr_ImplComparator,
    // Map of variables to the list of value nodes that have been added from each
    // merge path in their order of merging.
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
        merged_variables: *const ZoneVector_CodeAssemblerVariable_ptr,
        type_: CodeAssemblerLabel_Type,
    ) {
        Self::ctor_usize(
            this,
            assembler,
            ZoneVector_CodeAssemblerVariable_ptr::size(merged_variables),
            ZoneVector_CodeAssemblerVariable_ptr::op_index(merged_variables, 0),
            type_,
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ctor_initializer_list_CodeAssemblerVariable_ptr(
        this: *mut Self,
        assembler: *mut CodeAssembler,
        vars: initializer_list_CodeAssemblerVariable_ptr,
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
        __Cr_vector_Node_ptr_6063a::dtor(&raw mut (*this).phi_nodes_);
        vector_vector_Node_ptr::dtor(&raw mut (*this).phi_inputs_);
    }

    #[inline]
    pub unsafe fn is_used(this: *const Self) -> bool { CodeAssemblerLabel::is_used(&raw const (*this).plain_label_) }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, assembler: *mut CodeAssembler, arity: usize, type_: CodeAssemblerLabel_Type) {
        (*this).state_ = CodeAssembler::state(assembler);
        vector_vector_Node_ptr::ctor(&raw mut (*this).phi_inputs_, arity);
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
    pub unsafe fn AddInputs(this: *mut Self, inputs: TNode_JSAny) {
        {
            let mut t_2 = rt::room!([*mut Node; 1]);
            rt::temp!(t_1, __Cr_vector_Node_ptr_6063a);
            __Cr_vector_Node_ptr_6063a::ctor_initializer_list_Node_ptr(
                t_1.p(),
                initializer_list_Node_ptr {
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
    pub unsafe fn CreatePhis(this: *mut Self, results: *mut TNode_JSAny) {
        let phi_nodes: *const __Cr_vector_Node_ptr_6063a = {
            let mut t_2 = rt::room!([MachineRepresentation; 1]);
            rt::temp!(t_1, vector_MachineRepresentation);
            vector_MachineRepresentation::ctor(
                t_1.p(),
                initializer_list_MachineRepresentation {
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
            *__Cr___wrap_iter_const_Node_ptr_ptr_0b575::op_post_inc(&raw mut it, 0).op_deref(),
        );
    }

    #[inline]
    pub unsafe fn AssignPhi_JSAny(result: *mut TNode_JSAny, phi: *mut Node) {
        if !phi.is_null() {
            *result = TNode_JSAny::UncheckedCast(phi);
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
    // Only used by CodeStubAssembler builtins.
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
    pub label_: unique_ptr_8f9f,
    pub exception_: *mut TypedCodeAssemblerVariable_Object,
}

impl rt::Destroy for ScopedExceptionHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedExceptionHandler) { ScopedExceptionHandler::dtor(this) }
}
