// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/source_location

#[repr(C)]
#[derive(Clone, Copy)]
pub struct source_location {
    pub __ptr_: *const source_location___impl,
}

/// The names source_location::__impl, _M_file_name, _M_function_name, _M_line, and _M_column
/// are hard-coded in the compiler and must not be changed here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct source_location___impl {
    pub _M_file_name: *const i8,
    pub _M_function_name: *const i8,
    pub _M_line: u32,
    pub _M_column: u32,
}

pub static __Cr_source_location___impl_value_1b412: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../include/cppgc/default-platform.h".as_ptr(), _M_function_name: c"virtual std::unique_ptr<cppgc::JobHandle> cppgc::DefaultPlatform::PostJob(cppgc::TaskPriority, std::unique_ptr<cppgc::JobTask>)".as_ptr(), _M_line: 51, _M_column: 26 });

pub static __Cr_source_location___impl_value_ddb70: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../include/cppgc/internal/persistent-node.h".as_ptr(),
        _M_function_name: c"PersistentNode *cppgc::internal::PersistentRegion::AllocateNode(void *, TraceRootCallback)"
            .as_ptr(),
        _M_line: 157,
        _M_column: 35,
    });

pub static __Cr_source_location___impl_value_564b1: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/baseline/baseline-assembler-inl.h".as_ptr(),
        _M_function_name: c"void v8::internal::baseline::BaselineAssembler::RecordComment(const char *)".as_ptr(),
        _M_line: 56,
        _M_column: 6,
    });

pub static __Cr_source_location___impl_value_58c53: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/baseline/baseline-batch-compiler.cc".as_ptr(),
        _M_function_name: c"v8::internal::baseline::ConcurrentBaselineCompiler::ConcurrentBaselineCompiler(Isolate *)"
            .as_ptr(),
        _M_line: 196,
        _M_column: 47,
    });

pub static __Cr_source_location___impl_value_141d6: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/codegen/handler-table.cc".as_ptr(),
        _M_function_name: c"static int v8::internal::HandlerTable::EmitReturnTableStart(Assembler *)".as_ptr(),
        _M_line: 167,
        _M_column: 9,
    });

pub static __Cr_source_location___impl_value_358f3: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/codegen/maglev-safepoint-table.cc".as_ptr(),
        _M_function_name: c"void v8::internal::MaglevSafepointTableBuilder::Emit(Assembler *, int)".as_ptr(),
        _M_line: 178,
        _M_column: 14,
    });

pub static __Cr_source_location___impl_value_e91f5: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/codegen/safepoint-table.cc".as_ptr(),
        _M_function_name: c"void v8::internal::SafepointTableBuilder::Emit(Assembler *, int)".as_ptr(),
        _M_line: 489,
        _M_column: 14,
    });

pub static __Cr_source_location___impl_value_4038d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/codegen/x64/macro-assembler-x64.cc".as_ptr(), _M_function_name: c"void v8::internal::CallApiFunctionAndReturn(MacroAssembler *, bool, Register, ExternalReference, Register, int, MemOperand *, MemOperand, bool)".as_ptr(), _M_line: 5407, _M_column: 8 });

pub static __Cr_source_location___impl_value_36083: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/codegen/x64/macro-assembler-x64.cc".as_ptr(), _M_function_name: c"void v8::internal::CallApiFunctionAndReturn(MacroAssembler *, bool, Register, ExternalReference, Register, int, MemOperand *, MemOperand, bool)".as_ptr(), _M_line: 5419, _M_column: 6 });

pub static __Cr_source_location___impl_value_7d985: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/codegen/x64/macro-assembler-x64.cc".as_ptr(), _M_function_name: c"void v8::internal::CallApiFunctionAndReturn(MacroAssembler *, bool, Register, ExternalReference, Register, int, MemOperand *, MemOperand, bool)".as_ptr(), _M_line: 5435, _M_column: 6 });

pub static __Cr_source_location___impl_value_d5cbf: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/codegen/x64/macro-assembler-x64.cc".as_ptr(), _M_function_name: c"void v8::internal::CallApiFunctionAndReturn(MacroAssembler *, bool, Register, ExternalReference, Register, int, MemOperand *, MemOperand, bool)".as_ptr(), _M_line: 5451, _M_column: 6 });

pub static __Cr_source_location___impl_value_1c1a8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/codegen/x64/macro-assembler-x64.cc".as_ptr(), _M_function_name: c"void v8::internal::CallApiFunctionAndReturn(MacroAssembler *, bool, Register, ExternalReference, Register, int, MemOperand *, MemOperand, bool)".as_ptr(), _M_line: 5523, _M_column: 6 });

pub static __Cr_source_location___impl_value_32fb1: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/compiler-dispatcher/lazy-compile-dispatcher.cc".as_ptr(),
        _M_function_name: c"v8::internal::LazyCompileDispatcher::LazyCompileDispatcher(Isolate *, Platform *, size_t)"
            .as_ptr(),
        _M_line: 152,
        _M_column: 28,
    });

pub static __Cr_source_location___impl_value_c243b: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/compiler-dispatcher/lazy-compile-dispatcher.cc".as_ptr(),
        _M_function_name:
            c"void v8::internal::LazyCompileDispatcher::ScheduleIdleTaskFromAnyThread(const base::MutexGuard &)"
                .as_ptr(),
        _M_line: 417,
        _M_column: 16,
    });

pub static __Cr_source_location___impl_value_fbb30: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/compiler-dispatcher/optimizing-compile-dispatcher.cc".as_ptr(),
        _M_function_name: c"void v8::internal::OptimizingCompileTaskExecutor::EnsureStarted()".as_ptr(),
        _M_line: 115,
        _M_column: 45,
    });

pub static __Cr_source_location___impl_value_262c4: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/compiler/backend/code-generator.cc".as_ptr(),
        _M_function_name: c"void v8::internal::compiler::CodeGenerator::AssembleCode()".as_ptr(),
        _M_line: 258,
        _M_column: 13,
    });

pub static __Cr_source_location___impl_value_a8985: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/compiler/backend/code-generator.cc".as_ptr(),
        _M_function_name: c"void v8::internal::compiler::CodeGenerator::AssembleCode()".as_ptr(),
        _M_line: 264,
        _M_column: 13,
    });

pub static __Cr_source_location___impl_value_0a3dd: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/compiler/backend/code-generator.cc".as_ptr(),
        _M_function_name: c"void v8::internal::compiler::CodeGenerator::AssembleCode()".as_ptr(),
        _M_line: 273,
        _M_column: 13,
    });

pub static __Cr_source_location___impl_value_13e23: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/compiler/backend/code-generator.cc".as_ptr(),
        _M_function_name: c"void v8::internal::compiler::CodeGenerator::AssembleCode()".as_ptr(),
        _M_line: 368,
        _M_column: 13,
    });

pub static __Cr_source_location___impl_value_b7a93: rt::Const<source_location___impl> = rt::Const::new(
    source_location___impl {
        _M_file_name: c"../../src/compiler/backend/x64/code-generator-x64.cc".as_ptr(),
        _M_function_name:
            c"void v8::internal::compiler::CodeGenerator::AssembleArchDeoptBranch(Instruction *, BranchInfo *)".as_ptr(),
        _M_line: 8142,
        _M_column: 8,
    },
);

pub static __Cr_source_location___impl_value_fb744: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/compiler/backend/x64/code-generator-x64.cc".as_ptr(),
        _M_function_name: c"void v8::internal::compiler::CodeGenerator::AssembleConstructFrame()".as_ptr(),
        _M_line: 8613,
        _M_column: 8,
    });

pub static __Cr_source_location___impl_value_00299: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/compiler/code-assembler.cc".as_ptr(),
        _M_function_name: c"TNode<Context> v8::internal::compiler::CodeAssembler::GetJSContextParameter()".as_ptr(),
        _M_line: 519,
        _M_column: 10,
    });

pub static __Cr_source_location___impl_value_ec491: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/compiler/turboshaft/machine-lowering-reducer-inl.h".as_ptr(), _M_function_name: c"Uninitialized<SeqTwoByteString> v8::internal::compiler::turboshaft::MachineLoweringReducer<v8::internal::compiler::turboshaft::FastApiCallLoweringReducer<v8::internal::compiler::turboshaft::VariableReducer<v8::internal::compiler::turboshaft::SelectLoweringReducer<v8::internal::compiler::turboshaft::MachineOptimizationReducer<v8::internal::compiler::turboshaft::EmitProjectionReducer<v8::internal::compiler::turboshaft::ValueNumberingReducer<v8::internal::compiler::turboshaft::AssemblerOpInterface<v8::internal::compiler::turboshaft::ReducerBase<v8::internal::compiler::turboshaft::GraphEmitter<v8::internal::compiler::turboshaft::StackBottom<v8::internal::compiler::turboshaft::Assembler<v8::internal::compiler::turboshaft::GraphVisitor, v8::internal::compiler::turboshaft::WasmLoweringReducer, v8::internal::compiler::turboshaft::StringEscapeAnalysisReducer, v8::internal::compiler::turboshaft::JSGenericLoweringReducer, v8::internal::compiler::turboshaft::DataViewLoweringReducer, v8::internal::compiler::turboshaft::MachineLoweringReducer, v8::internal::compiler::turboshaft::FastApiCallLoweringReducer, v8::internal::compiler::turboshaft::VariableReducer, v8::internal::compiler::turboshaft::SelectLoweringReducer, v8::internal::compiler::turboshaft::MachineOptimizationReducer, v8::internal::compiler::turboshaft::ValueNumberingReducer>, v8::base::tmp::list1<v8::internal::compiler::turboshaft::GraphVisitor, v8::internal::compiler::turboshaft::WasmLoweringReducer, v8::internal::compiler::turboshaft::StringEscapeAnalysisReducer, v8::internal::compiler::turboshaft::JSGenericLoweringReducer, v8::internal::compiler::turboshaft::DataViewLoweringReducer, v8::internal::compiler::turboshaft::MachineLoweringReducer, v8::internal::compiler::turboshaft::FastApiCallLoweringReducer, v8::internal::compiler::turboshaft::VariableReducer, v8::internal::compiler::turboshaft::SelectLoweringReducer, v8::internal::compiler::turboshaft::MachineOptimizationReducer, v8::internal::compiler::turboshaft::EmitProjectionReducer, v8::internal::compiler::turboshaft::ValueNumberingReducer, v8::internal::compiler::turboshaft::AssemblerOpInterface, v8::internal::compiler::turboshaft::ReducerBase, v8::internal::compiler::turboshaft::GraphEmitter>>>>>>>>>>>>::AllocateSeqTwoByteString(uint32_t, AllocationType) [Next = v8::internal::compiler::turboshaft::FastApiCallLoweringReducer<v8::internal::compiler::turboshaft::VariableReducer<v8::internal::compiler::turboshaft::SelectLoweringReducer<v8::internal::compiler::turboshaft::MachineOptimizationReducer<v8::internal::compiler::turboshaft::EmitProjectionReducer<v8::internal::compiler::turboshaft::ValueNumberingReducer<v8::internal::compiler::turboshaft::AssemblerOpInterface<v8::internal::compiler::turboshaft::ReducerBase<v8::internal::compiler::turboshaft::GraphEmitter<v8::internal::compiler::turboshaft::StackBottom<v8::internal::compiler::turboshaft::Assembler<v8::internal::compiler::turboshaft::GraphVisitor, v8::internal::compiler::turboshaft::WasmLoweringReducer, v8::internal::compiler::turboshaft::StringEscapeAnalysisReducer, v8::internal::compiler::turboshaft::JSGenericLoweringReducer, v8::internal::compiler::turboshaft::DataViewLoweringReducer, v8::internal::compiler::turboshaft::MachineLoweringReducer, v8::internal::compiler::turboshaft::FastApiCallLoweringReducer, v8::internal::compiler::turboshaft::VariableReducer, v8::internal::compiler::turboshaft::SelectLoweringReducer, v8::internal::compiler::turboshaft::MachineOptimizationReducer, v8::internal::compiler::turboshaft::ValueNumberingReducer>, v8::base::tmp::list1<v8::internal::compiler::turboshaft::GraphVisitor, v8::internal::compiler::turboshaft::WasmLoweringReducer, v8::internal::compiler::turboshaft::StringEscapeAnalysisReducer, v8::internal::compiler::turboshaft::JSGenericLoweringReducer, v8::internal::compiler::turboshaft::DataViewLoweringReducer, v8::internal::compiler::turboshaft::MachineLoweringReducer, v8::internal::compiler::turboshaft::FastApiCallLoweringReducer, v8::internal::compiler::turboshaft::VariableReducer, v8::internal::compiler::turboshaft::SelectLoweringReducer, v8::internal::compiler::turboshaft::MachineOptimizationReducer, v8::internal::compiler::turboshaft::EmitProjectionReducer, v8::internal::compiler::turboshaft::ValueNumberingReducer, v8::internal::compiler::turboshaft::AssemblerOpInterface, v8::internal::compiler::turboshaft::ReducerBase, v8::internal::compiler::turboshaft::GraphEmitter>>>>>>>>>>>]".as_ptr(), _M_line: 4523, _M_column: 20 });

pub static __Cr_source_location___impl_value_2a6d7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/execution/futex-emulation.cc".as_ptr(), _M_function_name: c"static Tagged<Object> v8::internal::FutexEmulation::WaitAsync(Isolate *, DirectHandle<JSArrayBuffer>, size_t, T, bool, int64_t, CallType) [T = int]".as_ptr(), _M_line: 641, _M_column: 42 });

pub static __Cr_source_location___impl_value_a912e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/execution/futex-emulation.cc".as_ptr(), _M_function_name: c"static Tagged<Object> v8::internal::FutexEmulation::WaitAsync(Isolate *, DirectHandle<JSArrayBuffer>, size_t, T, bool, int64_t, CallType) [T = long]".as_ptr(), _M_line: 641, _M_column: 42 });

pub static __Cr_source_location___impl_value_05b6f: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/execution/futex-emulation.cc".as_ptr(),
        _M_function_name: c"static void v8::internal::FutexEmulation::NotifyAsyncWaiter(FutexWaitListNode *)".as_ptr(),
        _M_line: 210,
        _M_column: 38,
    });

pub static __Cr_source_location___impl_value_8046c: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/execution/isolate.cc".as_ptr(),
        _M_function_name: c"v8::internal::Isolate::Isolate(IsolateGroup *)".as_ptr(),
        _M_line: 4855,
        _M_column: 10,
    });

pub static __Cr_source_location___impl_value_056df: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/execution/isolate.cc".as_ptr(),
        _M_function_name: c"void v8::internal::Isolate::RegisterMicrotaskQueue(MicrotaskQueue *)".as_ptr(),
        _M_line: 5118,
        _M_column: 31,
    });

pub static __Cr_source_location___impl_value_ad48a: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/extensions/gc-extension.cc".as_ptr(),
        _M_function_name: c"static void v8::internal::GCExtension::GC(const v8::FunctionCallbackInfo<v8::Value> &)"
            .as_ptr(),
        _M_line: 314,
        _M_column: 20,
    });

pub static __Cr_source_location___impl_value_17471: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/handles/global-handles.cc".as_ptr(),
        _M_function_name: c"void v8::internal::GlobalHandles::PostGarbageCollectionProcessing(v8::GCCallbackFlags)"
            .as_ptr(),
        _M_line: 896,
        _M_column: 11,
    });

pub static __Cr_source_location___impl_value_873b4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/handles/traced-handles.cc".as_ptr(), _M_function_name: c"void v8::internal::(anonymous namespace)::ParallelWeakHandlesProcessor<v8::internal::(anonymous namespace)::ClearWeaknessProcessor>::Run() [Derived = v8::internal::(anonymous namespace)::ClearWeaknessProcessor]".as_ptr(), _M_line: 498, _M_column: 11 });

pub static __Cr_source_location___impl_value_2d9ed: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/handles/traced-handles.cc".as_ptr(), _M_function_name: c"void v8::internal::(anonymous namespace)::ParallelWeakHandlesProcessor<v8::internal::(anonymous namespace)::ComputeWeaknessProcessor>::Run() [Derived = v8::internal::(anonymous namespace)::ComputeWeaknessProcessor]".as_ptr(), _M_line: 498, _M_column: 11 });

pub static __Cr_source_location___impl_value_0019e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/heap/array-buffer-sweeper.cc".as_ptr(), _M_function_name: c"v8::internal::ArrayBufferSweeper::SweepingState::SweepingState(Heap *, ArrayBufferList, ArrayBufferList, ArrayBufferSweeper::SweepingType, ArrayBufferSweeper::TreatAllYoungAsPromoted, uint64_t)".as_ptr(), _M_line: 248, _M_column: 45 });

pub static __Cr_source_location___impl_value_24a88: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/collection-barrier.cc".as_ptr(),
        _M_function_name: c"bool v8::internal::CollectionBarrier::TryRequestGC(RequestedGCKind)".as_ptr(),
        _M_line: 118,
        _M_column: 30,
    });

pub static __Cr_source_location___impl_value_4f109: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/concurrent-marking.cc".as_ptr(),
        _M_function_name: c"void v8::internal::ConcurrentMarking::TryScheduleJob(GarbageCollector, TaskPriority)"
            .as_ptr(),
        _M_line: 683,
        _M_column: 45,
    });

pub static __Cr_source_location___impl_value_f3392: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/concurrent-marking.cc".as_ptr(),
        _M_function_name: c"void v8::internal::ConcurrentMarking::TryScheduleJob(GarbageCollector, TaskPriority)"
            .as_ptr(),
        _M_line: 694,
        _M_column: 45,
    });

pub static __Cr_source_location___impl_value_38a23: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/cppgc-internal/caged-heap.cc".as_ptr(),
        _M_function_name:
            c"static CagedHeap::Reservation cppgc::internal::CagedHeap::ReserveCagedHeap(PageAllocator &)".as_ptr(),
        _M_line: 150,
        _M_column: 24,
    });

pub static __Cr_source_location___impl_value_eeb33: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/cppgc-internal/caged-heap.cc".as_ptr(),
        _M_function_name: c"static void cppgc::internal::CagedHeap::CommitAgeTable(PageAllocator &)".as_ptr(),
        _M_line: 226,
        _M_column: 26,
    });

pub static __Cr_source_location___impl_value_40104: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/heap/cppgc-internal/gc-invoker.cc".as_ptr(), _M_function_name: c"static Handle cppgc::internal::GCInvoker::GCInvokerImpl::GCTask::Post(GarbageCollector *, cppgc::TaskRunner *, GCConfig)".as_ptr(), _M_line: 52, _M_column: 15 });

pub static __Cr_source_location___impl_value_636d1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/heap/cppgc-internal/marker.cc".as_ptr(), _M_function_name: c"static MarkerBase::IncrementalMarkingTask::Handle cppgc::internal::MarkerBase::IncrementalMarkingTask::Post(cppgc::TaskRunner *, MarkerBase *)".as_ptr(), _M_line: 132, _M_column: 13 });

pub static __Cr_source_location___impl_value_b5fd0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/heap/cppgc-internal/marker.cc".as_ptr(), _M_function_name: c"static MarkerBase::IncrementalMarkingTask::Handle cppgc::internal::MarkerBase::IncrementalMarkingTask::Post(cppgc::TaskRunner *, MarkerBase *)".as_ptr(), _M_line: 134, _M_column: 13 });

pub static __Cr_source_location___impl_value_7f1f7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/heap/cppgc-internal/object-allocator.cc".as_ptr(), _M_function_name: c"void *cppgc::internal::ObjectAllocator::OutOfLineAllocateImpl(NormalPageSpace &, size_t, AlignVal, GCInfoIndex, MayContainMixins)".as_ptr(), _M_line: 196, _M_column: 19 });

pub static __Cr_source_location___impl_value_f36a2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/heap/cppgc-internal/object-allocator.cc".as_ptr(), _M_function_name: c"void *cppgc::internal::ObjectAllocator::OutOfLineAllocateImpl(NormalPageSpace &, size_t, AlignVal, GCInfoIndex, MayContainMixins)".as_ptr(), _M_line: 230, _M_column: 17 });

pub static __Cr_source_location___impl_value_238e8: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/cppgc-internal/persistent-node.cc".as_ptr(),
        _M_function_name: c"void cppgc::internal::PersistentRegionBase::RefillFreeList()".as_ptr(),
        _M_line: 70,
        _M_column: 17,
    });

pub static __Cr_source_location___impl_value_dfca3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/heap/cppgc-internal/sweeper.cc".as_ptr(), _M_function_name: c"static Handle cppgc::internal::Sweeper::SweeperImpl::IncrementalSweepTask::Post(SweeperImpl &, const std::shared_ptr<cppgc::TaskRunner> &, cppgc::TaskPriority, std::optional<v8::base::TimeDelta>)".as_ptr(), _M_line: 1463, _M_column: 17 });

pub static __Cr_source_location___impl_value_bbc3b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/heap/cppgc-internal/sweeper.cc".as_ptr(), _M_function_name: c"static Handle cppgc::internal::Sweeper::SweeperImpl::IncrementalSweepTask::Post(SweeperImpl &, const std::shared_ptr<cppgc::TaskRunner> &, cppgc::TaskPriority, std::optional<v8::base::TimeDelta>)".as_ptr(), _M_line: 1466, _M_column: 17 });

pub static __Cr_source_location___impl_value_8dfcd: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/heap/cppgc-js/cpp-heap.cc".as_ptr(), _M_function_name: c"virtual std::unique_ptr<JobHandle> v8::internal::(anonymous namespace)::CppgcPlatformAdapter::PostJob(TaskPriority, std::unique_ptr<JobTask>)".as_ptr(), _M_line: 194, _M_column: 23 });

pub static __Cr_source_location___impl_value_0b170: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/cppgc-js/cpp-heap.cc".as_ptr(),
        _M_function_name:
            c"virtual void v8::internal::(anonymous namespace)::CollectCustomSpaceStatisticsAtLastGCTask::Run()"
                .as_ptr(),
        _M_line: 1307,
        _M_column: 52,
    });

pub static __Cr_source_location___impl_value_49c40: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/heap/cppgc-js/cpp-heap.cc".as_ptr(), _M_function_name: c"void v8::internal::CppHeap::CollectCustomSpaceStatisticsAtLastGC(std::vector<cppgc::CustomSpaceIndex>, std::unique_ptr<CustomSpaceStatisticsReceiver>)".as_ptr(), _M_line: 1334, _M_column: 44 });

pub static __Cr_source_location___impl_value_9cd80: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/heap.cc".as_ptr(),
        _M_function_name: c"static void v8::internal::StressConcurrentAllocationTask::Schedule(Isolate *)".as_ptr(),
        _M_line: 5879,
        _M_column: 31,
    });

pub static __Cr_source_location___impl_value_210a0: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/heap.cc".as_ptr(),
        _M_function_name: c"static void v8::internal::TaskOnContextDispose::TryPostJob(Heap *, size_t, GCEpoch)"
            .as_ptr(),
        _M_line: 1691,
        _M_column: 20,
    });

pub static __Cr_source_location___impl_value_30363: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/heap.cc".as_ptr(),
        _M_function_name: c"static void v8::internal::TaskOnContextDispose::TryPostJob(Heap *, size_t, GCEpoch)"
            .as_ptr(),
        _M_line: 1693,
        _M_column: 20,
    });

pub static __Cr_source_location___impl_value_6ae14: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/heap.cc".as_ptr(),
        _M_function_name: c"void v8::internal::Heap::ActivateMemoryReducerIfNeeded()".as_ptr(),
        _M_line: 3572,
        _M_column: 17,
    });

pub static __Cr_source_location___impl_value_1e7c4: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/heap.cc".as_ptr(),
        _M_function_name: c"void v8::internal::Heap::MemoryPressureNotification(MemoryPressureLevel, bool)".as_ptr(),
        _M_line: 4010,
        _M_column: 21,
    });

pub static __Cr_source_location___impl_value_ac807: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/heap.cc".as_ptr(),
        _M_function_name: c"void v8::internal::Heap::PostFinalizationRegistryCleanupTaskIfNeeded()".as_ptr(),
        _M_line: 7073,
        _M_column: 17,
    });

pub static __Cr_source_location___impl_value_c8b06: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/incremental-marking-job.cc".as_ptr(),
        _M_function_name: c"void v8::internal::IncrementalMarkingJob::ScheduleTask()".as_ptr(),
        _M_line: 67,
        _M_column: 32,
    });

pub static __Cr_source_location___impl_value_9087a: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/incremental-marking-job.cc".as_ptr(),
        _M_function_name: c"void v8::internal::IncrementalMarkingJob::ScheduleTask()".as_ptr(),
        _M_line: 69,
        _M_column: 32,
    });

pub static __Cr_source_location___impl_value_1184b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/heap/mark-compact.cc".as_ptr(), _M_function_name: c"size_t v8::internal::(anonymous namespace)::CreateAndExecuteEvacuationTasks(Heap *, MarkCompactCollector *, std::vector<std::pair<ParallelWorkItem, MutablePage *>>)".as_ptr(), _M_line: 4760, _M_column: 9 });

pub static __Cr_source_location___impl_value_7c60e: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/mark-compact.cc".as_ptr(),
        _M_function_name: c"void v8::internal::MarkCompactCollector::ClearNonLiveReferences()".as_ptr(),
        _M_line: 3156,
        _M_column: 42,
    });

pub static __Cr_source_location___impl_value_17b7d: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/mark-compact.cc".as_ptr(),
        _M_function_name: c"void v8::internal::MarkCompactCollector::UpdatePointersAfterEvacuation()".as_ptr(),
        _M_line: 5574,
        _M_column: 11,
    });

pub static __Cr_source_location___impl_value_29f8a: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/memory-balancer.cc".as_ptr(),
        _M_function_name: c"void v8::internal::MemoryBalancer::PostHeartbeatTask()".as_ptr(),
        _M_line: 105,
        _M_column: 37,
    });

pub static __Cr_source_location___impl_value_a7434: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/memory-measurement.cc".as_ptr(),
        _M_function_name: c"void v8::internal::MemoryMeasurement::ScheduleGCTask(v8::MeasureMemoryExecution)".as_ptr(),
        _M_line: 330,
        _M_column: 19,
    });

pub static __Cr_source_location___impl_value_8f075: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/memory-measurement.cc".as_ptr(),
        _M_function_name: c"void v8::internal::MemoryMeasurement::ScheduleGCTask(v8::MeasureMemoryExecution)".as_ptr(),
        _M_line: 332,
        _M_column: 19,
    });

pub static __Cr_source_location___impl_value_4acbc: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/memory-measurement.cc".as_ptr(),
        _M_function_name: c"void v8::internal::MemoryMeasurement::ScheduleReportingTask()".as_ptr(),
        _M_line: 272,
        _M_column: 17,
    });

pub static __Cr_source_location___impl_value_1a1f4: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/memory-pool.cc".as_ptr(),
        _M_function_name: c"void v8::internal::MemoryPool::PostDelayedReleaseTask(Isolate *, base::TimeDelta)".as_ptr(),
        _M_line: 504,
        _M_column: 29,
    });

pub static __Cr_source_location___impl_value_4c0ee: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/memory-pool.cc".as_ptr(),
        _M_function_name: c"void v8::internal::MemoryPool::PostDelayedReleaseTask(Isolate *, base::TimeDelta)".as_ptr(),
        _M_line: 509,
        _M_column: 31,
    });

pub static __Cr_source_location___impl_value_4c1cf: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/memory-reducer.cc".as_ptr(),
        _M_function_name: c"void v8::internal::LimitBasedMemoryReducer::ScheduleTimer(base::TimeDelta)".as_ptr(),
        _M_line: 282,
        _M_column: 19,
    });

pub static __Cr_source_location___impl_value_39b01: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/memory-reducer.cc".as_ptr(),
        _M_function_name: c"void v8::internal::MemoryReducer::ScheduleTimer(double)".as_ptr(),
        _M_line: 248,
        _M_column: 17,
    });

pub static __Cr_source_location___impl_value_35a79: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/minor-gc-job.cc".as_ptr(),
        _M_function_name: c"void v8::internal::MinorGCJob::TryScheduleTask()".as_ptr(),
        _M_line: 149,
        _M_column: 17,
    });

pub static __Cr_source_location___impl_value_04a7c: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/safepoint.cc".as_ptr(),
        _M_function_name:
            c"void v8::internal::IsolateSafepoint::InitiateGlobalSafepointScope(Isolate *, PerClientSafepointData *)"
                .as_ptr(),
        _M_line: 107,
        _M_column: 51,
    });

pub static __Cr_source_location___impl_value_d88da: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/scavenger.cc".as_ptr(),
        _M_function_name: c"void v8::internal::ScavengerCollector::CollectGarbage()".as_ptr(),
        _M_line: 1769,
        _M_column: 71,
    });

pub static __Cr_source_location___impl_value_ca912: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/heap/scavenger.cc".as_ptr(),
        _M_function_name:
            c"void v8::internal::ScavengerCollector::QuarantinedPageSweeper::StartSweeping(const PinnedObjects &&)"
                .as_ptr(),
        _M_line: 1453,
        _M_column: 43,
    });

pub static __Cr_source_location___impl_value_fab3c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/heap/sweeper.cc".as_ptr(), _M_function_name: c"void v8::internal::Sweeper::SweepingState<v8::internal::Sweeper::SweepingScope::kMajor>::Resume() [scope = v8::internal::Sweeper::SweepingScope::kMajor]".as_ptr(), _M_line: 389, _M_column: 43 });

pub static __Cr_source_location___impl_value_84b26: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/heap/sweeper.cc".as_ptr(), _M_function_name: c"void v8::internal::Sweeper::SweepingState<v8::internal::Sweeper::SweepingScope::kMajor>::StartConcurrentSweeping() [scope = v8::internal::Sweeper::SweepingScope::kMajor]".as_ptr(), _M_line: 356, _M_column: 45 });

pub static __Cr_source_location___impl_value_b6b81: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/heap/sweeper.cc".as_ptr(), _M_function_name: c"void v8::internal::Sweeper::SweepingState<v8::internal::Sweeper::SweepingScope::kMinor>::StartConcurrentSweeping() [scope = v8::internal::Sweeper::SweepingScope::kMinor]".as_ptr(), _M_line: 356, _M_column: 45 });

pub static __Cr_source_location___impl_value_bcdab: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/inspector/inspected-context.cc".as_ptr(), _M_function_name: c"static void v8_inspector::InspectedContext::WeakCallbackData::resetContext(const v8::WeakCallbackInfo<WeakCallbackData> &)".as_ptr(), _M_line: 45, _M_column: 11 });

pub static __Cr_source_location___impl_value_f4547: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/inspector/v8-console.cc".as_ptr(), _M_function_name: c"v8_inspector::V8Console::CommandLineAPIScope::CommandLineAPIScope(v8::Local<v8::Context>, v8::Local<v8::Object>, v8::Local<v8::Object>)".as_ptr(), _M_line: 1125, _M_column: 7 });

pub static __Cr_source_location___impl_value_e822c: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/inspector/v8-debugger.cc".as_ptr(),
        _M_function_name: c"v8_inspector::V8Debugger::V8Debugger(v8::Isolate *, V8InspectorImpl *)".as_ptr(),
        _M_line: 79,
        _M_column: 13,
    });

pub static __Cr_source_location___impl_value_32ff1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/inspector/v8-heap-profiler-agent-impl.cc".as_ptr(), _M_function_name: c"virtual void v8_inspector::V8HeapProfilerAgentImpl::collectGarbage(std::unique_ptr<CollectGarbageCallback>)".as_ptr(), _M_line: 302, _M_column: 9 });

pub static __Cr_source_location___impl_value_11aa1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/inspector/v8-heap-profiler-agent-impl.cc".as_ptr(), _M_function_name: c"virtual void v8_inspector::V8HeapProfilerAgentImpl::takeHeapSnapshot(std::optional<bool>, std::optional<bool>, std::optional<bool>, std::optional<bool>, std::unique_ptr<TakeHeapSnapshotCallback>)".as_ptr(), _M_line: 381, _M_column: 16 });

pub static __Cr_source_location___impl_value_2daee: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/inspector/v8-inspector-impl.cc".as_ptr(),
        _M_function_name: c"protocol::Response v8_inspector::V8InspectorImpl::EvaluateScope::setTimeout(double)"
            .as_ptr(),
        _M_line: 585,
        _M_column: 36,
    });

pub static __Cr_source_location___impl_value_60f21: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/inspector/v8-inspector-impl.cc".as_ptr(),
        _M_function_name: c"v8_inspector::V8InspectorImpl::V8InspectorImpl(v8::Isolate *, V8InspectorClient *)"
            .as_ptr(),
        _M_line: 65,
        _M_column: 18,
    });

pub static __Cr_source_location___impl_value_c0f8d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/inspector/v8-inspector-session-impl.cc".as_ptr(), _M_function_name: c"v8_inspector::V8InspectorSessionImpl::V8InspectorSessionImpl(V8InspectorImpl *, int, int, V8Inspector::ManagedChannel *, StringView, V8Inspector::ClientTrustLevel, std::shared_ptr<V8DebuggerBarrier>, V8EmbedderState)".as_ptr(), _M_line: 114, _M_column: 7 });

pub static __Cr_source_location___impl_value_062d4: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/libplatform/default-job.cc".as_ptr(),
        _M_function_name:
            c"void v8::platform::DefaultJobState::CallOnWorkerThread(TaskPriority, std::unique_ptr<Task>)".as_ptr(),
        _M_line: 217,
        _M_column: 14,
    });

pub static __Cr_source_location___impl_value_2bb6f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/libplatform/default-platform.cc".as_ptr(), _M_function_name: c"virtual void v8::platform::DefaultPlatform::PostDelayedTaskOnWorkerThreadImpl(TaskPriority, std::unique_ptr<Task>, double, const SourceLocation &)".as_ptr(), _M_line: 241, _M_column: 40 });

pub static __Cr_source_location___impl_value_eec5f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/libplatform/default-platform.cc".as_ptr(), _M_function_name: c"virtual void v8::platform::DefaultPlatform::PostTaskOnWorkerThreadImpl(TaskPriority, std::unique_ptr<Task>, const SourceLocation &)".as_ptr(), _M_line: 228, _M_column: 40 });

pub static __Cr_source_location___impl_value_263b4: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/logging/metrics.cc".as_ptr(),
        _M_function_name:
            c"void v8::internal::metrics::Recorder::Delay(std::unique_ptr<Recorder::DelayedEventBase> &&)".as_ptr(),
        _M_line: 56,
        _M_column: 30,
    });

pub static __Cr_source_location___impl_value_db72f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-assembler.cc:150:7), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::RegisterSnapshot &>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_9bb6f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:1446:9), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::maglev::FunctionEntryStackCheck *, v8::internal::Builtin &, const int &>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_dbd00: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:3398:7), Args = <v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::LoadContextSlot *, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_bd2a9: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:4542:7), Args = <v8::internal::Register &, v8::internal::Register &, v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::StoreContextSlotWithWriteBarrier *, v8::internal::maglev::ZoneLabelRef &, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_e6fbd: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:5152:9), Args = <const v8::internal::maglev::RegisterSnapshot &, v8::internal::Register &, v8::internal::Register &, v8::internal::Register &, v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::HasInPrototypeChain *, v8::internal::maglev::ZoneLabelRef &, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_3aa59: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:6795:7), Args = <v8::internal::Object::Conversion, v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::ToNumberOrNumeric *, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_d696f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:6930:7), Args = <v8::internal::maglev::ThrowReferenceErrorIfTdzHole *>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_e907a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:6960:7), Args = <v8::internal::maglev::ThrowSuperNotCalledIfTdzHole *>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_eb833: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:6990:7), Args = <v8::internal::maglev::ThrowSuperAlreadyCalledIfNotTdzHole *>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_d1687: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/x64/maglev-assembler-x64.cc:124:7), Args = <v8::internal::maglev::RegisterSnapshot &, v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &, v8::internal::Register &, v8::internal::Register &>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_4bdd1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/x64/maglev-assembler-x64.cc:420:7), Args = <v8::internal::XMMRegister &, v8::internal::Register &, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_3f48c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/x64/maglev-ir-x64.cc:315:7), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_3d123: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/x64/maglev-ir-x64.cc:495:7), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &, v8::internal::maglev::Int32ModulusWithOverflow *>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_92299: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/x64/maglev-ir-x64.cc:507:7), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::Int32ModulusWithOverflow *>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_bca9d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/x64/maglev-ir-x64.cc:575:7), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &, v8::internal::maglev::Int32DivideWithOverflow *>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_164ae: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = void (&)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::RegisterSnapshot, v8::internal::Register, v8::internal::Builtin, int, v8::internal::maglev::ZoneLabelRef), Args = <v8::internal::maglev::RegisterSnapshot &, v8::internal::Register &, v8::internal::Builtin, int &, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_8784c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = void (&)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::RegisterSnapshot, v8::internal::Register, v8::internal::Builtin, v8::internal::Register, v8::internal::maglev::ZoneLabelRef), Args = <v8::internal::maglev::RegisterSnapshot &, v8::internal::Register &, v8::internal::Builtin, v8::internal::Register &, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_059e9: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = void (&)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::ZoneLabelRef, v8::internal::maglev::Node *, v8::internal::maglev::(anonymous namespace)::ReduceInterruptBudgetType), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::maglev::Node *&, v8::internal::maglev::(anonymous namespace)::ReduceInterruptBudgetType &>]".as_ptr(), _M_line: 261, _M_column: 5 });

pub static __Cr_source_location___impl_value_3a41c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::ToBoolean(Register, CheckType, ZoneLabelRef, ZoneLabelRef, bool)".as_ptr(), _M_line: 175, _M_column: 7 });

pub static __Cr_source_location___impl_value_a5d84: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckValueEqualsString]".as_ptr(), _M_line: 1149, _M_column: 3 });

pub static __Cr_source_location___impl_value_5b87c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::Deopt]".as_ptr(), _M_line: 1149, _M_column: 3 });

pub static __Cr_source_location___impl_value_a4afe: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::Int32DivideWithOverflow]".as_ptr(), _M_line: 1149, _M_column: 3 });

pub static __Cr_source_location___impl_value_d46f6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::Int32ModulusWithOverflow]".as_ptr(), _M_line: 1149, _M_column: 3 });

pub static __Cr_source_location___impl_value_9890d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::ReduceInterruptBudgetForLoop]".as_ptr(), _M_line: 1149, _M_column: 3 });

pub static __Cr_source_location___impl_value_80cc6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::TransitionElementsKindOrCheckMap]".as_ptr(), _M_line: 1149, _M_column: 3 });

pub static __Cr_source_location___impl_value_3d2c5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckJSDataViewBounds]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_e52dd: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckNotHole]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_acdac: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckNotUndefined]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_27ad8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckNumber]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_15980: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckTypedArrayValid]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_89ca9: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckUint32IsSmi]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_9be98: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckValueEqualsString]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_401b0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckedIntPtrToInt32]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_0df48: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32AbsWithOverflow]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_9ab7d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32AddWithOverflow]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_4a412: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32DecrementWithOverflow]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_4442a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32DivideWithOverflow]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_d873a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32IncrementWithOverflow]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_30320: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32ModulusWithOverflow]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_52dc8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32MultiplyWithOverflow]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_f08aa: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32NegateWithOverflow]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_4f6e3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32SubtractWithOverflow]".as_ptr(), _M_line: 1157, _M_column: 3 });

pub static __Cr_source_location___impl_value_976a7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfNotSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckSmi]".as_ptr(), _M_line: 1171, _M_column: 3 });

pub static __Cr_source_location___impl_value_23f1c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfNotSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckedSmiUntag]".as_ptr(), _M_line: 1171, _M_column: 3 });

pub static __Cr_source_location___impl_value_c2039: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckHeapObject]".as_ptr(), _M_line: 1164, _M_column: 3 });

pub static __Cr_source_location___impl_value_3e732: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckInstanceType]".as_ptr(), _M_line: 1164, _M_column: 3 });

pub static __Cr_source_location___impl_value_35b9c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckJSReceiverOrNullOrUndefined]".as_ptr(), _M_line: 1164, _M_column: 3 });

pub static __Cr_source_location___impl_value_99f61: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckMapsWithMigrationAndDeopt]".as_ptr(), _M_line: 1164, _M_column: 3 });

pub static __Cr_source_location___impl_value_fd1e6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckMapsWithMigration]".as_ptr(), _M_line: 1164, _M_column: 3 });

pub static __Cr_source_location___impl_value_f9546: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckMaps]".as_ptr(), _M_line: 1164, _M_column: 3 });

pub static __Cr_source_location___impl_value_6eac5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckStringOrOddball]".as_ptr(), _M_line: 1164, _M_column: 3 });

pub static __Cr_source_location___impl_value_2c691: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckStringOrStringWrapper]".as_ptr(), _M_line: 1164, _M_column: 3 });

pub static __Cr_source_location___impl_value_41a21: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckString]".as_ptr(), _M_line: 1164, _M_column: 3 });

pub static __Cr_source_location___impl_value_8dc0a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckSymbol]".as_ptr(), _M_line: 1164, _M_column: 3 });

pub static __Cr_source_location___impl_value_f1c29: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckValueEqualsString]".as_ptr(), _M_line: 1164, _M_column: 3 });

pub static __Cr_source_location___impl_value_6ff90: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckedInternalizedString]".as_ptr(), _M_line: 1164, _M_column: 3 });

pub static __Cr_source_location___impl_value_dc416: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::MaybeGrowFastElements]".as_ptr(), _M_line: 1164, _M_column: 3 });

pub static __Cr_source_location___impl_value_2c097: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"BlockProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::PreProcessBasicBlock(BasicBlock *)".as_ptr(), _M_line: 829, _M_column: 10 });

pub static __Cr_source_location___impl_value_e9aa6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Abort]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_e1e44: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AllocateElementsArray]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0500d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AllocateElementsArray]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_93580: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AllocationBlock]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_3092e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AllocationBlock]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_dd72c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ArgumentsElements]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c2582: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ArgumentsElements]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_07555: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ArgumentsLength]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0fa86: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ArgumentsLength]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_0ea5bb771ec593f0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssertEscapeAnalysisElided]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ebd2a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssertInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_43857: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssertPeeled]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_e6f66: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssertRangeFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_25bf1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssertRangeInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_9b7da: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssumeMap]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_4bdca: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssumeType]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ce25b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntBinaryOperation]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_57c96: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntBinaryOperation]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_c06c7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntCompare]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_8fb11: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntCompare]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_391f0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntNegate]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_65407: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntNegate]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_90121: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfFloat64Compare]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_056bb: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfFloat64IsHole]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_5d01a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfFloat64IsUndefinedOrHole]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f259d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfFloat64ToBooleanTrue]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_fc8b1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfHoleyFloat64ToBooleanTrue]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_852c1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfInt32BitwiseAndNonZero]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_69c08: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfInt32Compare]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_8e6b8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfInt32ToBooleanTrue]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0cb4e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfIntPtrToBooleanTrue]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_d5716: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfJSReceiver]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a25fa: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfReferenceEqual]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c888a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfRootConstant]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_9baa7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfSmi]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_1a6f5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfToBooleanTrue]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_6df09: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfTypedArrayBounds]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a5d64: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfUint32Compare]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_9e0e2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfUndefinedOrNull]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_7d2af: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfUndetectable]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ec97b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BuiltinStringFromCharCode]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_39ef6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BuiltinStringFromCharCode]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_9d4b8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BuiltinStringPrototypeCharCodeOrCodePointAt]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_d7c81: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BuiltinStringPrototypeCharCodeOrCodePointAt]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_cccc3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallBuiltin]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c4858: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallBuiltin]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_5c53d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallForwardVarargs]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_120f2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallForwardVarargs]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_a964c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownApiFunction]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_679b5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownApiFunction]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_83b31: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownBuiltin]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ec7e4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownBuiltin]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_0e55b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownJSFunction]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c6d5a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownJSFunction]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_5aa6a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallRuntime]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_13495: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallRuntime]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_01349: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallSelf]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_51b9b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallSelf]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_bed7a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallWithArrayLike]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_1a35a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallWithArrayLike]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_ab9af: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallWithSpread]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_d33df: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallWithSpread]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_52507: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Call]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ddd6d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Call]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_3dc69: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeFloat64ToHoleyFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_9f7db: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeFloat64ToHoleyFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_94dcf: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeInt32ToFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f5002: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeInt32ToFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_3069f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeInt32ToHoleyFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0192b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeInt32ToHoleyFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_b5400: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeIntPtrToFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_4cee8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeIntPtrToFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_7d78e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeUint32ToFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_52c7d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeUint32ToFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_f2c32: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeUint32ToHoleyFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_13fc2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeUint32ToHoleyFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_0ce8d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckCacheIndicesNotCleared]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_33771: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckConstructResult]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_5a4ca: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckConstructResult]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_d03c8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckDerivedConstructResult]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_8135e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckDerivedConstructResult]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_252d1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckDetectableCallable]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f1433: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckDynamicValue]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_346ca: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckFloat64IsSmi]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_1932b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckFloat64SameValue]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_8c8da: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckHeapObject]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f8014: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckHoleyFloat64IsSmi]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_5626b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckHoleyFloat64NotHoleOrUndefined]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_af5e7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckHomomorphicMap]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_88e6f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckInstanceType]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_eb43a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckInt32Condition]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_9adab: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckInt32IsSmi]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_23d99: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckIntPtrIsSmi]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_69f99: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckJSDataViewBounds]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_62c67: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckJSReceiverOrNullOrUndefined]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_83c9a2543a7593f0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckMaglevType]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_63d9a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckMapsWithAlreadyLoadedMap]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c2703: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckMapsWithMigrationAndDeopt]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_31f8a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckMapsWithMigration]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_7b389: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckMaps]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_3014f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckNotHole]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_623f5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckNotUndefined]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_51fce: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckNumber]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_b2ea0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckSmi]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_aa108: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckStringOrOddball]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_7a644: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckStringOrStringWrapper]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ed864: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckString]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_6d136: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckSymbol]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a6eef: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckTypedArrayBounds]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_00abd: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckTypedArrayValid]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_9d789: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckUint32IsSmi]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_6dc94: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckValueEqualsInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_d8ed3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckValueEqualsString]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_bc128: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckValue]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_180ca: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_b66cb: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_e7b3a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToSmiSizedInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_b99ab: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToSmiSizedInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_b3114: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToUint32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_18bdf: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToUint32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_66e06: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_de600: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_361ef: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_da329: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_d7e1e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToSmiSizedInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ccf99: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToSmiSizedInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_c57f5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToUint32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f2708: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToUint32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_f37c2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedInt32ToUint32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_88a93: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedInt32ToUint32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_9d435: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedIntPtrToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_1523f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedIntPtrToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_10eb3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedIntPtrToUint32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0854e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedIntPtrToUint32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_bd51e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedInternalizedString]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_3983f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedInternalizedString]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_ded6d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c774e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_dd426: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToHoleyFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0aac4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToHoleyFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_8beb4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToUint8Clamped]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_d4c40: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToUint8Clamped]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_ae79b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberToFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_92598: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberToFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_9218c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_7d50a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_bc492: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedObjectToIndex]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_08633: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedObjectToIndex]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_550e4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiDecrement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ecdcb: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiDecrement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_03137: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiIncrement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_08413: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiIncrement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_c9eea: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiSizedInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f9d72: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiSizedInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_5510d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ee366: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_02912: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagHoleyFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a5655: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagHoleyFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_6a371: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_186b6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_cf942: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagIntPtr]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_30de2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagIntPtr]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_79e43: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagUint32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_253d2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagUint32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_fd210: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiUntag]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_42e9b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiUntag]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_36409: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedUint32ToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_83846: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedUint32ToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_57681: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckpointedJump]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_45960: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConsStringMap]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a97c4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConsStringMap]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_1eb1d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConstantGapMove]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_26a1c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConstructForwardVarargs]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_cdff5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConstructForwardVarargs]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_a475e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConstructWithSpread]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_aab48: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConstructWithSpread]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_de81b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Construct]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_3b582: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Construct]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_f7bcd: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConvertHoleToUndefined]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ef322: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConvertHoleToUndefined]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_8f2ce: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConvertReceiver]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_8a620: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConvertReceiver]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_fddb4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateArrayLiteral]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_cd073: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateArrayLiteral]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_2cc8c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateClosure]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_38f7b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateClosure]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_b4368: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateFastArrayElements]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_12a20: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateFastArrayElements]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_fd9f8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateFunctionContext]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_d9f9c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateFunctionContext]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_29396: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateObjectLiteral]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_69f05: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateObjectLiteral]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_df82c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateRegExpLiteral]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c9b0c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateRegExpLiteral]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_d298b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateShallowArrayLiteral]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_827a3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateShallowArrayLiteral]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_6f9fd: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateShallowObjectLiteral]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a7d97: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateShallowObjectLiteral]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_f1294: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DeadValue]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_9480d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DeadValue]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_e0725: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Dead]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_299d6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DebugBreak]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_89870: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DefineKeyedOwnGeneric]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f0f1a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DefineKeyedOwnGeneric]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_f15f8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DefineNamedOwnGeneric]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_35081: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DefineNamedOwnGeneric]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_7e306: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DeleteProperty]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f6368: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DeleteProperty]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_8deb3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Deopt]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a2cdf: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::EnsureWritableFastElements]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f91e1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::EnsureWritableFastElements]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_85a65: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ExtendPropertiesBackingStore]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_09f30: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ExtendPropertiesBackingStore]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_4c920: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::FastCreateClosure]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f1d7b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::FastCreateClosure]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_7059d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Abs]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_bcf57: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Abs]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_8d2a0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Add]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_83526: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Add]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_2676b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Compare]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_6f646: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Compare]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_e0068: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Constant]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_83cbe: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Constant]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_0957d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64CountLeadingZeros]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_14b2a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64CountLeadingZeros]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_5f43c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Divide]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_25a25: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Divide]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_89bf2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Exponentiate]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_88019: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Exponentiate]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_cb4e1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Ieee754Binary]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_78dd6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Ieee754Binary]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_1660f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Ieee754Unary]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_782d2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Ieee754Unary]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_59814: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Max]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c8205: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Max]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_f0ab7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Min]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_5100b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Min]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_51af4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Modulus]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ae47d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Modulus]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_ed45d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Multiply]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f840d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Multiply]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_cbe1f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Negate]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_86aef: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Negate]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_e4e96: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64RoundToFloat32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_3df00: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64RoundToFloat32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_8d711: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Round]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_d4554: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Round]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_640ce: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64SameValue]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_4b208: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64SameValue]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_23f78: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64SpeculateSafeAdd]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_30032: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64SpeculateSafeAdd]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_29962: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Sqrt]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_278a1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Sqrt]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_b3bb6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Subtract]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_7f26d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Subtract]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_07a19: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToBoolean]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_86135: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToBoolean]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_17db8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToSilencedFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_1ee2b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToSilencedFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_f5d06: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToString]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c5795: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToString]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_94d27: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToTagged]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c6154: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToTagged]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_09642: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToUint8Clamped]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_7695c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToUint8Clamped]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_a6c5d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ForInNext]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_33139: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ForInNext]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_e63fc: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ForInPrepare]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0504e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ForInPrepare]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_71855: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::FulfillPromise]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_2bdad: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::FunctionEntryStackCheck]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ca2fe: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GapMove]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_4c55e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GeneratorRestoreRegister]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_1ba8d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GeneratorRestoreRegister]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_2beee: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GeneratorStore]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_b0851: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericAdd]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_48be5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericAdd]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_2a86f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseAnd]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_da90e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseAnd]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_468f5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseNot]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_8e115: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseNot]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_0b4dd: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseOr]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_985b6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseOr]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_6f443: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseXor]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_9af5f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseXor]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_2fd2c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericDecrement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_d6b5d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericDecrement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_93e96: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericDivide]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_9338c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericDivide]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_032f0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericEqual]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_e4910: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericEqual]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_ffad3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericExponentiate]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_8af0a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericExponentiate]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_e49e0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericGreaterThanOrEqual]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a9857: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericGreaterThanOrEqual]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_ff715: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericGreaterThan]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_93ea7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericGreaterThan]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_37ab7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericIncrement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0eccd: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericIncrement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_fe83c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericLessThanOrEqual]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_86e21: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericLessThanOrEqual]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_886c8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericLessThan]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_e15c0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericLessThan]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_6f23b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericModulus]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ce9c3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericModulus]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_be108: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericMultiply]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0930d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericMultiply]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_5843c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericNegate]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_d692e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericNegate]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_0f4b7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftLeft]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_7190b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftLeft]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_08226: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftRightLogical]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_2f98c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftRightLogical]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_12d23: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftRight]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_356dc: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftRight]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_058a6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericStrictEqual]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_84a9b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericStrictEqual]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_068f2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericSubtract]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c06fd: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericSubtract]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_ad133: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetContinuationPreservedEmbedderData]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_27189: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetContinuationPreservedEmbedderData]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_d9929: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetIterator]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f0ef3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetIterator]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_9bfc0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetKeyedGeneric]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_1b699: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetKeyedGeneric]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_cfa14: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetSecondReturnedValue]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_9ef69: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetSecondReturnedValue]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_eb3d6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetTemplateObject]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_88b6c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetTemplateObject]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_10366: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HandleNoHeapWritesInterrupt]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_056c9: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HasInPrototypeChain]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_61cd5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HasInPrototypeChain]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_c3a41: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HeapConstant]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_2c36e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HeapConstant]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_3ee65: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64Constant]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ecc2d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64Constant]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_5bb71: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64IsUndefinedOrHole]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_1f96f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64IsUndefinedOrHole]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_fdfa8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64ToTagged]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_be057: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64ToTagged]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_c59c0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Identity]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_2c811: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Identity]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_f3475: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::InitialValue]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_e362c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::InitialValue]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_60410: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::InlinedAllocation]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_55718: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::InlinedAllocation]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_4236c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32AbsWithOverflow]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_6711d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32AbsWithOverflow]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_16784: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32AddWithOverflow]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_8b225: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32AddWithOverflow]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_69c33: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Add]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_09c48: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Add]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_5fa2e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseAnd]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_be389: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseAnd]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_b84e8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseNot]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_eb077: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseNot]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_17fcf: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseOr]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0f671: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseOr]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_d82b9: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseXor]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_6c6d3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseXor]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_09f91: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Compare]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f1608: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Compare]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_ddce2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Constant]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_4f62e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Constant]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_93721: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32CountLeadingZeros]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_02c9f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32CountLeadingZeros]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_22c5f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32DecrementWithOverflow]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_5c3a1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32DecrementWithOverflow]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_35e08: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Decrement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_e632a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Decrement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_62e3a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32DivideWithOverflow]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c8f0f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32DivideWithOverflow]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_da1d3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Divide]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_742f6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Divide]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_4501b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32IncrementWithOverflow]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_bb444: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32IncrementWithOverflow]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_f4b76: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Increment]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_22ae7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Increment]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_ff414: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ModulusWithOverflow]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_7b31e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ModulusWithOverflow]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_348e3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32MultiplyOverflownBits]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_4b0ca: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32MultiplyOverflownBits]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_7dd5d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32MultiplyWithOverflow]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_890b9: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32MultiplyWithOverflow]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_6ac8b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Multiply]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_8783a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Multiply]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_c866e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32NegateWithOverflow]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_3396f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32NegateWithOverflow]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_d0284: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftLeft]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_d0760: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftLeft]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_49f64: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftRightLogical]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_5db80: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftRightLogical]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_764c6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftRight]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_6efa8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftRight]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_ebe64: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32SubtractWithOverflow]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_00071: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32SubtractWithOverflow]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_46a47: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Subtract]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_36262: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Subtract]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_1ca16: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToBoolean]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_5e014: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToBoolean]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_c5593: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToNumber]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_42d05: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToNumber]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_1e866: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToString]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_bf99a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToString]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_57f22: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToUint8Clamped]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c2107: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToUint8Clamped]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_96d31: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrConstant]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_b94b5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrConstant]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_dd539: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrToBoolean]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_2c033: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrToBoolean]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_a01a1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrToNumber]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_e3dcc: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrToNumber]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_a09e6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::JumpLoop]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_98e4a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Jump]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_59e09: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadContextSlotNoCells]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_99738: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadContextSlotNoCells]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_b784a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadContextSlot]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0cc7f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadContextSlot]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_639be: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDataViewByteLength]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a44f4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDataViewByteLength]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_fa07f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDataViewDataPointer]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_29707: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDataViewDataPointer]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_e4465: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDictionaryField]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_1738f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDictionaryField]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_7b921: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleConstantTypedArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_96016: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleConstantTypedArrayElement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_93c29: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleDataViewElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ba12c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleDataViewElement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_de828: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleTypedArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_97019: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleTypedArrayElement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_9dfe8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadEnumCacheLength]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_7642d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadEnumCacheLength]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_ec589: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFixedArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_b8a00: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFixedArrayElement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_7a5ba: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFixedDoubleArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0b8dc: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFixedDoubleArrayElement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_e4263: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_93be8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_5ec62: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadGlobal]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_171a9: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadGlobal]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_f31cc: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadHoleyFixedDoubleArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_154d7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadHoleyFixedDoubleArrayElement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_6d6ea: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadInt32DataViewElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_31b21: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadInt32DataViewElement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_c8d59: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_6d119: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_b6f7d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadNamedFromSuperGeneric]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_4d69b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadNamedFromSuperGeneric]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_34a3b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadNamedGeneric]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_29278: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadNamedGeneric]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_cecfe: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadSignedIntConstantTypedArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0269e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadSignedIntConstantTypedArrayElement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_25739: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadSignedIntTypedArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c4059: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadSignedIntTypedArrayElement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_518d0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTaggedFieldByFieldIndex]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ceab0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTaggedFieldByFieldIndex]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_99777: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTaggedField]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_7cede: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTaggedField]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_9fcc4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTypedArrayLength]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f80e0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTypedArrayLength]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_336e1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUint32DataViewElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_179e3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUint32DataViewElement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_65f1b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUnsignedIntConstantTypedArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_5667f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUnsignedIntConstantTypedArrayElement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_93d9f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUnsignedIntTypedArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_15791: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUnsignedIntTypedArrayElement]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_075ef: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LogicalNot]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_11b9e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LogicalNot]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_4ea7b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MajorGCForCompilerTesting]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_8aeab: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MapPrototypeGetInt32Key]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_52cdc: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MapPrototypeGetInt32Key]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_00c3e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MapPrototypeGet]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_cb415: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MapPrototypeGet]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_0369b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MaybeGrowFastElements]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_9e828: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MaybeGrowFastElements]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_0b76c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MigrateMapIfNeeded]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_1cd1c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MigrateMapIfNeeded]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_b7afd: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::NewConsString]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_e39f1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::NewConsString]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_21c3f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::NumberToString]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f602f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::NumberToString]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_3dc76: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ObjectIsArray]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_e8c44: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ObjectIsArray]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_c827a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Phi]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c0baf: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Phi]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_0a9dd: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ProcessWasmArgument]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a8fdf: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ProcessWasmArgument]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_3eb18: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ReduceInterruptBudgetForLoop]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_91a5b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ReduceInterruptBudgetForReturn]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_4bc4c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RegisterInput]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f1fa7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RegisterInput]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_e49fa: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RestLength]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_3dd6d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RestLength]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_7feda: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Retain]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_73327: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Return]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_85a0e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ReturnedValue]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_7402c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ReturnedValue]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_a9d57: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RootConstant]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_7622f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RootConstant]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_49e48: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetContinuationPreservedEmbedderData]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a09b2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetKeyedGeneric]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f4615: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetKeyedGeneric]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_23a43: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetNamedGeneric]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_2c63c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetNamedGeneric]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_6e059: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetPendingMessage]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_459de: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetPendingMessage]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_6fed7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetPrototypeHas]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_f74aa: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetPrototypeHas]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_2117e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SmiConstant]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0b1d4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SmiConstant]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_2ed84: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SmiToString]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_b0fbf: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SmiToString]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_cb9c5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreContextSlotWithWriteBarrier]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_40ef5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreDoubleConstantTypedArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_d063d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreDoubleDataViewElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_394d3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreDoubleTypedArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_5e3dc: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFixedArrayElementNoWriteBarrier]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_b3328: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFixedArrayElementWithWriteBarrier]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_6d45a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFixedDoubleArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_8fb79: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFixedDoubleArrayHole]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_08955: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFixedHoleyDoubleArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_9021c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFloat64ContextCell]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_2d17c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_7c92d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreGlobal]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_82213: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreGlobal]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_0bd51: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreInArrayLiteralGeneric]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ef148: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreInArrayLiteralGeneric]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_e705d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreInt32ContextCell]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_18932: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreInt32DataViewElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_71aca: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_eaa99: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreIntConstantTypedArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_b3076: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreIntTypedArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_98b27: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreMap]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_50c52: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreSmiContextCell]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_8bd1d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreTaggedFieldNoWriteBarrier]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_65590: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreTaggedFieldWithWriteBarrier]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a81ff: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreTrustedPointerFieldWithWriteBarrier]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a3191: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringAt]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_009a7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringAt]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_ae2cf: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringConcat]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_19dce: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringConcat]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_f5e1a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringEqual]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_fa069: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringEqual]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_44012: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringIndexOf]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c5910: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringIndexOf]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_6b769: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringLength]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_276ab: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringLength]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_17b43: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringLocaleCompareIntl]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_2ae57: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringLocaleCompareIntl]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_59837: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringSlice]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_3d1fb: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringSlice]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_f382b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringSubstring]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_9d3a9: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringSubstring]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_f1453: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Switch]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_7b540: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedCountLeadingZeros]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_6b073: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedCountLeadingZeros]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_26d7b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedEqual]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0c982: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedEqual]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_a5451: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedIndexConstant]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_83ab8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedIndexConstant]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_a2caf: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedNotEqual]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_598a6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedNotEqual]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_bcc48: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestInstanceOf]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_2864c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestInstanceOf]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_3e7ec: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestTypeOf]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a6214: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestTypeOf]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_670d0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestUndetectable]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_85a93: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestUndetectable]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_4b033: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ThrowIfNotCallable]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a0314: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ThrowIfNotSuperConstructor]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_3b2b5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ThrowReferenceErrorIfTdzHole]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_b7339: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ThrowSuperAlreadyCalledIfNotTdzHole]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_335e7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ThrowSuperNotCalledIfTdzHole]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_d1b4a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Throw]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_81b80: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToBooleanLogicalNot]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_288e4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToBooleanLogicalNot]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_1a810: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToBoolean]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_55fe1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToBoolean]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_933e6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToName]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_670a7: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToName]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_ecae2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToNumberOrNumeric]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a518b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToNumberOrNumeric]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_4fa21: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToObject]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_68a37: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToObject]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_a90df: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToString]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_66615: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToString]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_50d27: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TransitionAndStoreArrayElement]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_383f9: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TransitionElementsKindOrCheckMap]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_2a9bf: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TransitionElementsKind]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ec9ca: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TransitionElementsKind]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_63d02: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Trap]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_17030: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateCheckedNumberAsSafeIntToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_30340: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateCheckedNumberAsSafeIntToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_0024c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateCheckedNumberOrOddballToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_5424c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateCheckedNumberOrOddballToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_818a8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateFloat64AsSafeIntToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c5de6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateFloat64AsSafeIntToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_20eee: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateFloat64ToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_e8768: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateFloat64ToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_f2dce: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateHoleyFloat64AsSafeIntToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_8e919: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateHoleyFloat64AsSafeIntToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_70202: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateHoleyFloat64ToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_435ec: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateHoleyFloat64ToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_12a40: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUint32ToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_cc441: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUint32ToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_6d835: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUnsafeNumberAsSafeIntToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_8c37f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUnsafeNumberAsSafeIntToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_1cd01: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUnsafeNumberOrOddballToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_4d420: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUnsafeNumberOrOddballToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_3d29a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TrustedConstant]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_fb90f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TrustedConstant]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_739d0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TurbofanStaticAssert]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_59402: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32Constant]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_cdebe: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32Constant]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_75d3d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32ToNumber]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_6c7e4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32ToNumber]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_d7501: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32ToUint8Clamped]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_5c47e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32ToUint8Clamped]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_90437: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeFloat64ToHoleyFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_89d9d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeFloat64ToHoleyFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_08332: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeFloat64ToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_08531: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeFloat64ToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_3dab8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeHoleyFloat64ToFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_e45a2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeHoleyFloat64ToFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_5280d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeHoleyFloat64ToInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_8f332: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeHoleyFloat64ToInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_f39be: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeInt32ToUint32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_27fc4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeInt32ToUint32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_720b9: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberOrOddballToFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_c6771: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberOrOddballToFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_4ae8d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberOrOddballToHoleyFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_fabc4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberOrOddballToHoleyFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_c5da8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberToFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_5790e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberToFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_33a71: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_6c3cc: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_9d547: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagHoleyFloat64]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_a2f29: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagHoleyFloat64]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_823d5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagInt32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_e3bb5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagInt32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_ff96e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagIntPtr]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_5167b: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagIntPtr]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_de0b4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagUint32]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_409b8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagUint32]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_aac40: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiUntag]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_931f0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiUntag]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_6cebc: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnwrapStringWrapper]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_564e1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnwrapStringWrapper]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_9b6d6: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UpdateJSArrayLength]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_ec3db: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UpdateJSArrayLength]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_ebae2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::VirtualObject]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_0b9e5: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::VirtualObject]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_c9a42: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::WeakMapPrototypeGet]".as_ptr(), _M_line: 847, _M_column: 10 });

pub static __Cr_source_location___impl_value_3c79a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::WeakMapPrototypeGet]".as_ptr(), _M_line: 945, _M_column: 42 });

pub static __Cr_source_location___impl_value_0279c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"auto v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)::(lambda)::operator()(DoubleRegister, RegisterState &) const".as_ptr(), _M_line: 1084, _M_column: 18 });

pub static __Cr_source_location___impl_value_3276a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"auto v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)::(lambda)::operator()(Register, RegisterState &) const".as_ptr(), _M_line: 1060, _M_column: 18 });

pub static __Cr_source_location___impl_value_04105: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = int, SourceT = int]".as_ptr(), _M_line: 405, _M_column: 12 });

pub static __Cr_source_location___impl_value_ca9c8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = int, SourceT = int]".as_ptr(), _M_line: 419, _M_column: 10 });

pub static __Cr_source_location___impl_value_49c2f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = int, SourceT = v8::internal::Register]".as_ptr(), _M_line: 419, _M_column: 10 });

pub static __Cr_source_location___impl_value_fd69d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = v8::internal::Register, SourceT = int]".as_ptr(), _M_line: 419, _M_column: 10 });

pub static __Cr_source_location___impl_value_6aaed: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = v8::internal::Register, SourceT = v8::internal::Register]".as_ptr(), _M_line: 405, _M_column: 12 });

pub static __Cr_source_location___impl_value_25b01: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = v8::internal::Register, SourceT = v8::internal::Register]".as_ptr(), _M_line: 419, _M_column: 10 });

pub static __Cr_source_location___impl_value_d936e: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = int, SourceT = int]".as_ptr(), _M_line: 405, _M_column: 12 });

pub static __Cr_source_location___impl_value_dde3d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = int, SourceT = int]".as_ptr(), _M_line: 419, _M_column: 10 });

pub static __Cr_source_location___impl_value_49fa0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = int, SourceT = v8::internal::Register]".as_ptr(), _M_line: 419, _M_column: 10 });

pub static __Cr_source_location___impl_value_bbd66: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = v8::internal::Register, SourceT = int]".as_ptr(), _M_line: 419, _M_column: 10 });

pub static __Cr_source_location___impl_value_03087: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = v8::internal::Register, SourceT = v8::internal::Register]".as_ptr(), _M_line: 405, _M_column: 12 });

pub static __Cr_source_location___impl_value_ff741: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = v8::internal::Register, SourceT = v8::internal::Register]".as_ptr(), _M_line: 419, _M_column: 10 });

pub static __Cr_source_location___impl_value_9f97f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = int, SourceT = int]".as_ptr(), _M_line: 405, _M_column: 12 });

pub static __Cr_source_location___impl_value_a5ad3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = int, SourceT = int]".as_ptr(), _M_line: 419, _M_column: 10 });

pub static __Cr_source_location___impl_value_1790f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = int, SourceT = v8::internal::XMMRegister]".as_ptr(), _M_line: 419, _M_column: 10 });

pub static __Cr_source_location___impl_value_ec206: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = v8::internal::XMMRegister, SourceT = int]".as_ptr(), _M_line: 419, _M_column: 10 });

pub static __Cr_source_location___impl_value_0c89d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = v8::internal::XMMRegister, SourceT = v8::internal::XMMRegister]".as_ptr(), _M_line: 405, _M_column: 12 });

pub static __Cr_source_location___impl_value_b1c8f: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = v8::internal::XMMRegister, SourceT = v8::internal::XMMRegister]".as_ptr(), _M_line: 419, _M_column: 10 });

pub static __Cr_source_location___impl_value_8752e: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(),
        _M_function_name: c"bool v8::internal::maglev::MaglevCodeGenerator::EmitCode()".as_ptr(),
        _M_line: 1860,
        _M_column: 11,
    });

pub static __Cr_source_location___impl_value_c1811: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(),
        _M_function_name: c"bool v8::internal::maglev::MaglevCodeGenerator::EmitDeopts()".as_ptr(),
        _M_line: 1939,
        _M_column: 6,
    });

pub static __Cr_source_location___impl_value_e8e48: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(),
        _M_function_name: c"bool v8::internal::maglev::MaglevCodeGenerator::EmitDeopts()".as_ptr(),
        _M_line: 1964,
        _M_column: 6,
    });

pub static __Cr_source_location___impl_value_e7d12: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ExceptionHandlerTrampolineBuilder::EmitMaterialisationsAndPushResults(const MoveVector &, bool) const".as_ptr(), _M_line: 689, _M_column: 8 });

pub static __Cr_source_location___impl_value_c4c24: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ExceptionHandlerTrampolineBuilder::EmitPopMaterialisedResults(const MoveVector &, bool, Register) const".as_ptr(), _M_line: 713, _M_column: 8 });

pub static __Cr_source_location___impl_value_50892: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ExceptionHandlerTrampolineBuilder::EmitTrampolineFor(NodeBase *)".as_ptr(), _M_line: 598, _M_column: 8 });

pub static __Cr_source_location___impl_value_ee810: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ExceptionHandlerTrampolineBuilder::EmitTrampolineFor(NodeBase *)".as_ptr(), _M_line: 601, _M_column: 8 });

pub static __Cr_source_location___impl_value_ac616: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ExceptionHandlerTrampolineBuilder::EmitTrampolineFor(NodeBase *)".as_ptr(), _M_line: 607, _M_column: 8 });

pub static __Cr_source_location___impl_value_92e61: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)".as_ptr(), _M_line: 1013, _M_column: 16 });

pub static __Cr_source_location___impl_value_424b2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)".as_ptr(), _M_line: 1026, _M_column: 14 });

pub static __Cr_source_location___impl_value_1c786: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)".as_ptr(), _M_line: 1069, _M_column: 8 });

pub static __Cr_source_location___impl_value_9a1c1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)".as_ptr(), _M_line: 978, _M_column: 10 });

pub static __Cr_source_location___impl_value_94549: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)".as_ptr(), _M_line: 998, _M_column: 8 });

pub static __Cr_source_location___impl_value_a04cb: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, SourceT = int]".as_ptr(), _M_line: 392, _M_column: 10 });

pub static __Cr_source_location___impl_value_f3e3a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, SourceT = int]".as_ptr(), _M_line: 395, _M_column: 10 });

pub static __Cr_source_location___impl_value_57448: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, SourceT = v8::internal::Register]".as_ptr(), _M_line: 392, _M_column: 10 });

pub static __Cr_source_location___impl_value_d797d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, SourceT = v8::internal::Register]".as_ptr(), _M_line: 395, _M_column: 10 });

pub static __Cr_source_location___impl_value_9d6d1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, SourceT = int]".as_ptr(), _M_line: 392, _M_column: 10 });

pub static __Cr_source_location___impl_value_3d633: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, SourceT = int]".as_ptr(), _M_line: 395, _M_column: 10 });

pub static __Cr_source_location___impl_value_72707: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, SourceT = v8::internal::Register]".as_ptr(), _M_line: 392, _M_column: 10 });

pub static __Cr_source_location___impl_value_2e836: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, SourceT = v8::internal::Register]".as_ptr(), _M_line: 395, _M_column: 10 });

pub static __Cr_source_location___impl_value_89f0d: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, SourceT = int]".as_ptr(), _M_line: 392, _M_column: 10 });

pub static __Cr_source_location___impl_value_409c4: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, SourceT = int]".as_ptr(), _M_line: 395, _M_column: 10 });

pub static __Cr_source_location___impl_value_1347c: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, SourceT = v8::internal::XMMRegister]".as_ptr(), _M_line: 392, _M_column: 10 });

pub static __Cr_source_location___impl_value_a6529: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, SourceT = v8::internal::XMMRegister]".as_ptr(), _M_line: 395, _M_column: 10 });

pub static __Cr_source_location___impl_value_303ec: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(),
        _M_function_name: c"void v8::internal::maglev::MaglevCodeGenerator::EmitDeferredCode()".as_ptr(),
        _M_line: 1901,
        _M_column: 10,
    });

pub static __Cr_source_location___impl_value_79282: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(),
        _M_function_name: c"void v8::internal::maglev::MaglevCodeGenerator::EmitExceptionHandlerTrampolines()".as_ptr(),
        _M_line: 2000,
        _M_column: 6,
    });

pub static __Cr_source_location___impl_value_e09ec: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(),
        _M_function_name: c"void v8::internal::maglev::MaglevCodeGenerator::EmitRetainedObjects()".as_ptr(),
        _M_line: 2026,
        _M_column: 6,
    });

pub static __Cr_source_location___impl_value_b9e5e: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/maglev/maglev-concurrent-dispatcher.cc".as_ptr(),
        _M_function_name: c"v8::internal::maglev::MaglevConcurrentDispatcher::MaglevConcurrentDispatcher(Isolate *)"
            .as_ptr(),
        _M_line: 368,
        _M_column: 45,
    });

pub static __Cr_source_location___impl_value_a99ed: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/maglev/maglev-concurrent-dispatcher.cc".as_ptr(),
        _M_function_name: c"void v8::internal::maglev::MaglevConcurrentDispatcher::AwaitCompileJobs()".as_ptr(),
        _M_line: 427,
        _M_column: 43,
    });

pub static __Cr_source_location___impl_value_19a38: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _M_function_name: c"auto v8::internal::maglev::CheckedInternalizedString::GenerateCode(MaglevAssembler *, const ProcessingState &)::(lambda)::operator()(MaglevAssembler *, ZoneLabelRef, CheckedInternalizedString *, Register, Register) const".as_ptr(), _M_line: 7324, _M_column: 16 });

pub static __Cr_source_location___impl_value_b5a09: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _M_function_name: c"auto v8::internal::maglev::CheckedInternalizedString::GenerateCode(MaglevAssembler *, const ProcessingState &)::(lambda)::operator()(MaglevAssembler *, ZoneLabelRef, CheckedInternalizedString *, Register, Register) const".as_ptr(), _M_line: 7337, _M_column: 18 });

pub static __Cr_source_location___impl_value_51a59: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::CallKnownApiFunction::GenerateCallApiCallbackOptimizedInline(MaglevAssembler *, const ProcessingState &)".as_ptr(), _M_line: 7808, _M_column: 6 });

pub static __Cr_source_location___impl_value_61327: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::CallKnownApiFunction::GenerateCallApiCallbackOptimizedInline(MaglevAssembler *, const ProcessingState &)".as_ptr(), _M_line: 7827, _M_column: 6 });

pub static __Cr_source_location___impl_value_5d33a: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::CheckedInternalizedString::GenerateCode(MaglevAssembler *, const ProcessingState &)".as_ptr(), _M_line: 7314, _M_column: 6 });

pub static __Cr_source_location___impl_value_3abc0: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _M_function_name: c"void v8::internal::maglev::StoreContextSlotWithWriteBarrier::GenerateCode(MaglevAssembler *, const ProcessingState &)".as_ptr(), _M_line: 4526, _M_column: 6 });

pub static __Cr_source_location___impl_value_47706: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/maglev/x64/maglev-assembler-x64-inl.h".as_ptr(),
        _M_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptStress(Label *)".as_ptr(),
        _M_line: 1105,
        _M_column: 3,
    });

pub static __Cr_source_location___impl_value_f59e3: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/profiler/profile-generator.cc".as_ptr(), _M_function_name: c"void v8::internal::CpuProfile::AddPath(base::TimeTicks, const ProfileStackTrace &, LineAndColumn, bool, base::TimeDelta, StateTag, EmbedderStateTag, const std::optional<uint64_t>, void *)".as_ptr(), _M_line: 679, _M_column: 18 });

pub static __Cr_source_location___impl_value_f7aab: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/profiler/tracing-cpu-profiler.cc".as_ptr(),
        _M_function_name: c"virtual void v8::internal::TracingCpuProfilerImpl::OnTraceDisabled()".as_ptr(),
        _M_line: 84,
        _M_column: 9,
    });

pub static __Cr_source_location___impl_value_80493: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/regexp/x64/regexp-macro-assembler-x64.h".as_ptr(),
        _M_function_name:
            c"virtual void v8::internal::regexp::RegExpMacroAssemblerX64::RecordComment(std::string_view)".as_ptr(),
        _M_line: 123,
        _M_column: 11,
    });

pub static __Cr_source_location___impl_value_21e07: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/wasm/baseline/x64/liftoff-assembler-x64-inl.h".as_ptr(), _M_function_name: c"void v8::internal::wasm::LiftoffAssembler::PatchPrepareStackFrame(int, SafepointTableBuilder *, bool, size_t, size_t)".as_ptr(), _M_line: 303, _M_column: 3 });

pub static __Cr_source_location___impl_value_aa9c8: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(), _M_function_name: c"virtual bool v8::internal::wasm::AsyncStreamingProcessor::ProcessFunctionBody(base::Vector<const uint8_t>, uint32_t)".as_ptr(), _M_line: 3209, _M_column: 66 });

pub static __Cr_source_location___impl_value_3c4e2: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
        _M_function_name: c"void v8::internal::wasm::(anonymous namespace)::CompilationStateImpl::InitCompileJob()"
            .as_ptr(),
        _M_line: 3480,
        _M_column: 61,
    });

pub static __Cr_source_location___impl_value_94032: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
        _M_function_name: c"void v8::internal::wasm::(anonymous namespace)::CompilationStateImpl::InitCompileJob()"
            .as_ptr(),
        _M_line: 3485,
        _M_column: 56,
    });

pub static __Cr_source_location___impl_value_31075: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
        _M_function_name:
            c"void v8::internal::wasm::(anonymous namespace)::CompilationStateImpl::TriggerCachingAfterTimeout()"
                .as_ptr(),
        _M_line: 4140,
        _M_column: 31,
    });

pub static __Cr_source_location___impl_value_8bd06: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
        _M_function_name:
            c"void v8::internal::wasm::(anonymous namespace)::CompilationStateImpl::TriggerOutstandingCallbacks()"
                .as_ptr(),
        _M_line: 4061,
        _M_column: 33,
    });

pub static __Cr_source_location___impl_value_afcf8: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
        _M_function_name: c"void v8::internal::wasm::AsyncCompileJob::StartBackgroundTask()".as_ptr(),
        _M_line: 2848,
        _M_column: 31,
    });

pub static __Cr_source_location___impl_value_41fb4: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
        _M_function_name: c"void v8::internal::wasm::AsyncCompileJob::StartBackgroundTask()".as_ptr(),
        _M_line: 2851,
        _M_column: 53,
    });

pub static __Cr_source_location___impl_value_fa411: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
        _M_function_name: c"void v8::internal::wasm::AsyncCompileJob::StartForegroundTask()".as_ptr(),
        _M_line: 2832,
        _M_column: 51,
    });

pub static __Cr_source_location___impl_value_5fed2: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/wasm/module-decoder.cc".as_ptr(), _M_function_name: c"WasmError v8::internal::wasm::ValidateFunctions(const WasmModule *, WasmEnabledFeatures, base::Vector<const uint8_t>, WasmDetectedFeatures *)".as_ptr(), _M_line: 584, _M_column: 71 });

pub static __Cr_source_location___impl_value_794e1: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../src/wasm/module-instantiate.cc".as_ptr(), _M_function_name: c"static void v8::internal::wasm::(anonymous namespace)::WriteOutPGOTask::Schedule(std::weak_ptr<NativeModule>)".as_ptr(), _M_line: 1024, _M_column: 31 });

pub static __Cr_source_location___impl_value_c8f89: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/wasm/wasm-engine.cc".as_ptr(),
        _M_function_name: c"bool v8::internal::wasm::WasmEngine::LogWrapperCode(WasmCode *)".as_ptr(),
        _M_line: 1466,
        _M_column: 13,
    });

pub static __Cr_source_location___impl_value_2e6ef: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/wasm/wasm-engine.cc".as_ptr(),
        _M_function_name:
            c"void v8::internal::wasm::WasmEngine::ClearWeakScriptHandle(Isolate *, std::unique_ptr<Address *>)"
                .as_ptr(),
        _M_line: 572,
        _M_column: 11,
    });

pub static __Cr_source_location___impl_value_88e31: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/wasm/wasm-engine.cc".as_ptr(),
        _M_function_name: c"void v8::internal::wasm::WasmEngine::LogCode(base::Vector<WasmCode *>)".as_ptr(),
        _M_line: 1421,
        _M_column: 13,
    });

pub static __Cr_source_location___impl_value_2dd05: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/wasm/wasm-engine.cc".as_ptr(),
        _M_function_name: c"void v8::internal::wasm::WasmEngine::TriggerGC(int8_t)".as_ptr(),
        _M_line: 1971,
        _M_column: 51,
    });

pub static __Cr_source_location___impl_value_925b7: rt::Const<source_location___impl> =
    rt::Const::new(source_location___impl {
        _M_file_name: c"../../src/wasm/wasm-serialization.cc".as_ptr(),
        _M_function_name: c"void v8::internal::wasm::NativeModuleDeserializer::Read(Reader *)".as_ptr(),
        _M_line: 924,
        _M_column: 69,
    });

pub static __Cr_source_location___impl_value_48dbe: rt::Const<source_location___impl> = rt::Const::new(source_location___impl { _M_file_name: c"../../third_party/libc++/src/include/__memory/construct_at.h".as_ptr(), _M_function_name: c"_Tp *std::construct_at(_Tp * _Nonnull, _Args &&...) [_Tp = cppgc::internal::BasicPersistent<v8::internal::MicrotaskQueue, cppgc::internal::WeakPersistentPolicy>, _Args = <cppgc::internal::BasicPersistent<v8::internal::MicrotaskQueue, cppgc::internal::WeakPersistentPolicy>>]".as_ptr(), _M_line: 37, _M_column: 49 });

impl source_location {
    #[inline]
    pub unsafe fn new() -> Self { Self { __ptr_: std::ptr::null::<source_location___impl>() } }

    #[inline]
    pub unsafe fn line(self) -> u32 { if !self.__ptr_.is_null() { (*self.__ptr_)._M_line } else { 0 } }

    #[inline]
    pub unsafe fn file_name(self) -> *const i8 {
        if !self.__ptr_.is_null() { (*self.__ptr_)._M_file_name } else { rt::EMPTY.as_ptr() }
    }

    #[inline]
    pub unsafe fn function_name(self) -> *const i8 {
        if !self.__ptr_.is_null() { (*self.__ptr_)._M_function_name } else { rt::EMPTY.as_ptr() }
    }
}
