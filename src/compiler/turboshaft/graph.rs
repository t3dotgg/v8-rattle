// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/graph.cc, src/compiler/turboshaft/graph.h

use crate::include::v8_internal::{CppHeapPointerTagRange, ExternalPointerTag};
use crate::lib::algorithm::{copy, reverse, upper_bound};
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::iterator::prev;
use crate::lib::memory::allocator;
use crate::lib::new::launder;
use crate::lib::optional::optional_2;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::utility::{swap_mut, swap_mut_zone_vector};
use crate::lib::vector::vector;
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::iterator::{DerefPtrIterator, iterator_range};
use crate::src::base::logging::check_lt;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::vector::{Vector, vector_of_initializer_list};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint, CreateArgumentsType};
use crate::src::compiler::common_operator::TrapId;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{MapRef, NameRef};
use crate::src::compiler::simplified_operator::ElementsTransition;
use crate::src::compiler::turboshaft::{index, operations};
use crate::src::compiler::turboshaft::assembler::{
    Add, AddArgumentsLengthOpKind, AddWith2Args, AddWith3Args, AddWith4Args, AddWith5Args, AddWith6Args, AddWith7Args,
    AddWith8Args, AddWith9Args,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::index::{
    Any, BlockIndex, CallTarget, EagerFrameState, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV, SLOTS_PER_ID,
    ShadowyOpIndex, ShadowyOpIndexVectorWrapper, Word32, Word64,
};
use crate::src::compiler::turboshaft::loop_unrolling_reducer::LoopUnrollingAnalyzer;
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArgumentsLengthOpKind, ArrayAtomicRMWOp, ArrayGetOp,
    ArrayLengthOp, ArraySetOp, ArraySetOpKind, AssumeMapOp, AtomicRMWOp, AtomicRMWOpBinOp, AtomicWord32PairOp,
    AtomicWord32PairOpKind, BigIntUnaryOp, BigIntUnaryOpKind, CallOp, ChangeOp, ChangeOpAssumption, ChangeOpKind,
    CheckMapsOp, CompareMapsOp, ConstantOp, ConstantOpKind, ConstantOpStorage, ConvertJSPrimitiveToUntaggedOp,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOp, ConvertOpKind, ConvertUntaggedToJSPrimitiveOp,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, DeadOp,
    DebugPrintOp, DidntThrowOp, DoubleArrayMinMaxOp, DoubleArrayMinMaxOpKind, FastApiCallOp, FastApiCallParameters,
    FixedArityOperationT, FloatUnaryOp, FloatUnaryOpKind, FrameConstantOp, FrameConstantOpKind, FrameStateOp, GotoOp,
    IsRootConstantOp, JSStackCheckOp, JSStackCheckOpKind, LaneKind, LoadDictionaryFieldOp, LoadExternalPointerOp,
    LoadOp, LoadOpKind, MakeTupleOp, MakeWith2Args, MakeWith2ArgsShadowyOpIndexVectorWrapper, MakeWith3Args,
    MakeWith4Args, MakeWith5Args, MakeWith6Args, MakeWith7Args, MakeWith8Args, MakeWithArgs, MemoryBarrierOp,
    NewArgumentsElementsOp, NewArrayOp, NewArrayOpKind, NullOp, NumericKind, ObjectIsOp, ObjectIsOpInputAssumptions,
    ObjectIsOpKind, OpEffects, Operation, OperationT, OsrValueOp, OverflowCheckedUnaryOp, OverflowCheckedUnaryOpKind,
    ParameterOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProjectionOp, ReturnOp, RootConstantOp, RttCanonOp,
    RuntimeAbortOp, SelectOp, SelectOpImplementation, Simd128ExtractLaneOp, Simd128ExtractLaneOpKind,
    Simd128LaneMemoryOp, Simd128LaneMemoryOpMode, Simd128ReduceOp, Simd128ReduceOpKind, Simd128SplatOp,
    Simd128SplatOpKind, Simd128TestOp, Simd128TestOpKind, Simd128UnaryOp, Simd128UnaryOpKind, Simd256SplatOp,
    Simd256SplatOpKind, Simd256UnaryOp, Simd256UnaryOpKind, StackPointerGreaterThanOp, StackSlotOp, StoreOp,
    StructAtomicRMWOp, StructGetOp, StructSetOp, StructSetOpKind, SwitchOp, SwitchOpCase, TSCallDescriptor, TailCallOp,
    TransitionAndStoreArrayElementOp, TransitionAndStoreArrayElementOpKind, TransitionElementsKindOp,
    TruncateJSPrimitiveToUntaggedOp, TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind, TryChangeOp, TryChangeOpKind, TypedArrayLengthOp,
    WasmAllocateStructOp, WasmIncCoverageCounterOp, WasmStackCheckOp, WasmTrapOp, WasmTypeCastOp, WasmTypeCheckOp,
    WordUnaryOp, WordUnaryOpKind, print_block_index, print_operation,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::union::{Union, Union3};
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::printf;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_objects::{WasmArray, WasmCustomMap, WasmNull, WasmStruct};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashSetU32, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetU32U32FlatHashSetPolicy;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::turboshaft::operations::NUMBER_OF_OPCODES, src::compiler::turboshaft::operations::opcode_index};

/// `OperationBuffer` is a growable, Zone-allocated buffer to store Turboshaft
/// operations. It is part of a `Graph`.
/// The buffer can be seen as an array of 8-byte `OperationStorageSlot` values.
/// The structure is append-only, that is, we only add operations at the end.
/// There are rare cases (i.e., loop phis) where we overwrite an existing
/// operation, but only if we can guarantee that the new operation is not bigger
/// than the operation we overwrite.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationBuffer {
    pub zone: Ptr<Zone>,
    pub begin: Ptr<usize>,
    pub end: Ptr<usize>,
    pub end_cap: Ptr<usize>,
    pub operation_sizes: Ptr<u16>,
}

/// A `ReplaceScope` is to overwrite an existing operation.
/// It moves the end-pointer temporarily so that the next emitted operation
/// overwrites an old one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplaceScope {
    pub buffer: Ptr<OperationBuffer>,
    pub replaced: OpIndex,
    pub old_end: Ptr<usize>,
    pub old_slot_count: u16,
}

impl ReplaceScope {
    #[inline]
    pub unsafe fn new(buffer: Ptr<OperationBuffer>, replaced: OpIndex) -> Self {
        let this = Self { buffer, replaced, old_end: buffer.end, old_slot_count: buffer.slot_count(replaced) };
        this.buffer.m().end = this.buffer.get_mut(replaced);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.buffer.slot_count(self.replaced) <= self.old_slot_count);
        self.buffer.m().end = self.old_end;
        // Preserve the original operation size in case it has become smaller.
        *self.buffer.operation_sizes.offset(self.replaced.id() as isize).m() = self.old_slot_count;
        *self
            .buffer
            .operation_sizes
            .offset(
                OpIndex::with_offset(
                    self.replaced
                        .offset()
                        .wrapping_add((self.old_slot_count as u32).wrapping_mul(size_of::<usize>() as u32)),
                )
                .id()
                .wrapping_sub(1) as isize,
            )
            .m() = self.old_slot_count;
    }
}

impl rt::Destroy for ReplaceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReplaceScope) { ReplaceScope::destroy(&*this) }
}

impl OperationBuffer {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, initial_capacity: usize) -> Self {
        let mut this =
            Self { zone, begin: Ptr::null(), end: Ptr::null(), end_cap: Ptr::null(), operation_sizes: Ptr::null() };
        rt::dcheck!(initial_capacity != 0);
        this.end = this.zone.allocate_array::<usize>(initial_capacity);
        this.begin = this.end;
        this.operation_sizes = this.zone.allocate_array::<u16>(initial_capacity.wrapping_add(1) / SLOTS_PER_ID);
        this.end_cap = this.begin.add(initial_capacity);
        this
    }

    #[inline]
    pub unsafe fn allocate(&self, slot_count: usize) -> Ptr<usize> {
        if (rt::ptr_diff(self.end_cap, self.end) as usize) < slot_count {
            self.grow((self.capacity() as usize).wrapping_add(slot_count));
            rt::dcheck!(slot_count <= rt::ptr_diff(self.end_cap, self.end) as usize);
        }
        let result = self.end;
        self.m().end = self.end.add(slot_count);
        let idx = self.index_usize(result);
        // Store the size in both for the first and last id corresponding to the new
        // operation. This enables iteration in both directions. The two id's are
        // the same if the operation is small.
        *self.operation_sizes.offset(idx.id() as isize).m() = slot_count as u16;
        *self
            .operation_sizes
            .offset(
                OpIndex::with_offset(
                    idx.offset().wrapping_add((slot_count as u32).wrapping_mul(size_of::<usize>() as u32)),
                )
                .id()
                .wrapping_sub(1) as isize,
            )
            .m() = slot_count as u16;
        result
    }

    #[inline]
    pub unsafe fn remove_last(&self) {
        let slot_count = *self.operation_sizes.offset(self.end_index().id().wrapping_sub(1) as isize) as usize;
        self.m().end = self.end.offset((slot_count as isize).wrapping_neg());
        rt::dcheck!(self.end >= self.begin);
    }

    #[inline]
    pub unsafe fn index(&self, op: Ptr<Operation>) -> OpIndex { self.index_usize(op.cast()) }

    #[inline]
    // DCHECK(begin <= ptr && ptr <= end);
    pub unsafe fn index_usize(&self, ptr: Ptr<usize>) -> OpIndex {
        OpIndex::with_offset((ptr.raw() as usize).wrapping_sub(self.begin.raw() as usize) as u32)
    }

    #[inline]
    // DCHECK_LT(idx.offset() / sizeof(OperationStorageSlot), size());
    pub unsafe fn get_mut(&self, idx: OpIndex) -> Ptr<usize> {
        Ptr::new((self.begin.raw() as usize).wrapping_add(idx.offset() as usize) as *mut usize)
    }

    #[inline]
    // DCHECK_LT(idx.offset() / sizeof(OperationStorageSlot), size());
    pub unsafe fn slot_count(&self, idx: OpIndex) -> u16 { *self.operation_sizes.offset(idx.id() as isize) }

    #[inline]
    // DCHECK_LT(idx.offset(), capacity() * sizeof(OperationStorageSlot));
    pub unsafe fn get(&self, idx: OpIndex) -> Ptr<usize> {
        Ptr::new((self.begin.raw() as usize).wrapping_add(idx.offset() as usize) as *mut usize)
    }

    #[inline]
    pub unsafe fn next(&self, idx: OpIndex) -> OpIndex {
        rt::dcheck!(*self.operation_sizes.offset(idx.id() as isize) > 0);
        let result = OpIndex::with_offset(idx.offset().wrapping_add(
            (*self.operation_sizes.offset(idx.id() as isize) as u32).wrapping_mul(size_of::<usize>() as u32),
        ));
        rt::dcheck!(0 < result.offset());
        rt::dcheck!(result.offset() as usize <= self.capacity() as usize * size_of::<usize>());
        result
    }

    #[inline]
    pub unsafe fn previous(&self, idx: OpIndex) -> OpIndex {
        rt::dcheck!(idx.id() > 0);
        rt::dcheck!(*self.operation_sizes.offset(idx.id().wrapping_sub(1) as isize) > 0);
        let result = OpIndex::with_offset(
            idx.offset().wrapping_sub(
                (*self.operation_sizes.offset(idx.id().wrapping_sub(1) as isize) as u32)
                    .wrapping_mul(size_of::<usize>() as u32),
            ),
        );
        rt::dcheck!(0 <= result.offset());
        rt::dcheck!((result.offset() as usize) < self.capacity() as usize * size_of::<usize>());
        result
    }

    /// Offset of the first operation.
    #[inline]
    pub unsafe fn begin_index(&self) -> OpIndex { OpIndex::with_offset(0) }

    /// One-past-the-end offset.
    #[inline]
    pub unsafe fn end_index(&self) -> OpIndex { self.index_usize(self.end) }

    #[inline]
    pub unsafe fn size(&self) -> u32 { rt::ptr_diff(self.end, self.begin) as u32 }

    #[inline]
    pub unsafe fn capacity(&self) -> u32 { rt::ptr_diff(self.end_cap, self.begin) as u32 }

    #[inline]
    pub unsafe fn grow(&self, min_capacity: usize) {
        let size = self.size() as usize;
        let capacity = self.capacity() as usize;
        let mut new_capacity: usize = 2 * capacity;
        while new_capacity < min_capacity {
            new_capacity = new_capacity.wrapping_mul(2);
        }
        check_lt!(
            new_capacity,
            u32::MAX as usize / size_of::<usize>(),
            c"new_capacity < std::numeric_limits<uint32_t>::max() / sizeof(OperationStorageSlot)"
        );
        let new_buffer = self.zone.allocate_array::<usize>(new_capacity);
        rt::memcpy(new_buffer.cast::<rt::c_void>(), self.begin.cast::<rt::c_void>(), size * size_of::<usize>());
        let new_operation_sizes = self.zone.allocate_array::<u16>(new_capacity / SLOTS_PER_ID);
        rt::memcpy(
            new_operation_sizes.cast::<rt::c_void>(),
            self.operation_sizes.cast::<rt::c_void>(),
            size / SLOTS_PER_ID * size_of::<u16>(),
        );
        self.m().begin = new_buffer;
        self.m().end = new_buffer.add(size);
        self.m().end_cap = new_buffer.add(new_capacity);
        self.m().operation_sizes = new_operation_sizes;
    }

    #[inline]
    pub unsafe fn reset(&self) { self.m().end = self.begin; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DominatorForwardTreeNode {
    pub neighboring_child: Ptr<Block>,
    pub last_child: Ptr<Block>,
}

impl DominatorForwardTreeNode {
    #[inline]
    pub unsafe fn new() -> Self { Self { neighboring_child: Ptr::null(), last_child: Ptr::null() } }

    // A class storing a forward representation of the dominator tree, since the
    // regular dominator tree is represented as pointers from the children to
    // parents rather than parents to children.

    #[inline]
    pub unsafe fn add_child(&self, next: Ptr<Block>) {
        // DCHECK_EQ(static_cast<Derived*>(this)->len + 1, next->len);
        next.m().neighboring_child = self.last_child;
        self.m().last_child = next;
    }

    #[inline]
    pub unsafe fn last_child(self) -> Ptr<Block> { self.last_child }

    #[inline]
    pub unsafe fn neighboring_child(self) -> Ptr<Block> { self.neighboring_child }

    #[inline]
    pub unsafe fn children(self, ret: Ptr<SmallVector<Ptr<Block>, 8>>) {
        ret.construct();
        let _result = rt::guard(ret);
        let mut child = self.last_child;
        while !child.is_null() {
            ret.push_back(child);
            child = child.neighboring_child;
        }
        reverse(ret.begin_mut(), ret.end_mut());
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomAccessStackDominatorNode {
    pub base: DominatorForwardTreeNode,
    /// Myers' original datastructure requires to often check jmp->len, which is
    /// not so great on modern computers (memory access, caches & co). To speed up
    /// things a bit, we store here jmp_len.
    pub jmp_len: i32,
    pub len: i32,
    pub nxt: Ptr<Block>,
    pub jmp: Ptr<Block>,
}

rt::derives!(RandomAccessStackDominatorNode, base: DominatorForwardTreeNode);

impl RandomAccessStackDominatorNode {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: DominatorForwardTreeNode::new(), jmp_len: 0, len: 0, nxt: Ptr::null(), jmp: Ptr::null() }
    }

    #[inline]
    pub unsafe fn get_dominator(&self) -> Ptr<Block> { self.nxt }

    #[inline]
    pub unsafe fn depth(&self) -> i32 { self.len }

    #[inline]
    pub unsafe fn set_as_dominator_root(&self) {
        self.m().jmp = self.p().cast();
        self.m().nxt = Ptr::null();
        self.m().len = 0;
        self.m().jmp_len = 0;
    }

    // This class represents a node of a dominator tree implemented using Myers'
    // Random-Access Stack (see
    // https://publications.mpi-cbg.de/Myers_1983_6328.pdf). This datastructure
    // enables searching for a predecessor of a node in log(h) time, where h is
    // the height of the dominator tree.

    #[inline]
    pub unsafe fn set_dominator(&self, dominator: Ptr<Block>) {
        // DCHECK_NOT_NULL(dominator);
        // DCHECK_NULL(static_cast<Block*>(this)->neighboring_child);
        // DCHECK_NULL(static_cast<Block*>(this)->last_child);
        // Determining the jmp pointer
        let mut t = dominator.jmp;
        if dominator.len.wrapping_sub(t.len) == t.len.wrapping_sub(t.jmp_len) {
            t = t.jmp;
        } else {
            t = dominator;
        }
        // Initializing fields
        self.m().nxt = dominator;
        self.m().jmp = t;
        self.m().len = dominator.len.wrapping_add(1);
        self.m().jmp_len = self.jmp.len;
        dominator.add_child(self.p().cast());
    }

    /// Returns the lowest common dominator of {this} and {other}.
    #[inline]
    pub unsafe fn get_common_dominator(&self, other: Ptr<Self>) -> Ptr<Block> {
        let mut a = self.p();
        let mut b = other;
        if b.len > a.len {
            // Swapping |a| and |b| so that |a| always has a greater length.
            swap_mut(a.p(), b.p());
        }
        // DCHECK_GE(a->len, 0);
        // DCHECK_GE(b->len, 0);
        // Going up the dominators of |a| in order to reach the level of |b|.
        while a.len != b.len {
            // DCHECK_GE(a->len, 0);
            if a.jmp_len >= b.len {
                a = a.jmp.cast();
            } else {
                a = a.nxt.cast();
            }
        }
        // Going up the dominators of |a| and |b| simultaneously until |a| == |b|
        while a != b {
            // DCHECK_EQ(a->len, b->len);
            // DCHECK_GE(a->len, 0);
            if a.jmp == b.jmp {
                // We found a common dominator, but we actually want to find the smallest
                // one, so we go down in the current subtree.
                a = a.nxt.cast();
                b = b.nxt.cast();
            } else {
                a = a.jmp.cast();
                b = b.jmp.cast();
            }
        }
        a.cast()
    }
}

/// A simple iterator to walk over the predecessors of a block. Note that the
/// iteration order is reversed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredecessorIterator {
    pub current: Ptr<Block>,
}

impl PredecessorIterator {
    #[inline]
    pub unsafe fn new(block: Ptr<Block>) -> Self { Self { current: block } }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.current == other.current }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn deref(self) -> Ptr<Block> { self.current }
}

/// An iterable wrapper for the predecessors of a block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NeighboringPredecessorIterable {
    pub begin: Ptr<Block>,
}

impl NeighboringPredecessorIterable {
    #[inline]
    pub unsafe fn new(begin: Ptr<Block>) -> Self { Self { begin } }

    #[inline]
    pub unsafe fn begin(self) -> PredecessorIterator { PredecessorIterator::new(self.begin) }

    #[inline]
    pub unsafe fn end(self) -> PredecessorIterator { PredecessorIterator::new(Ptr::null()) }
}

/// A basic block
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub base: RandomAccessStackDominatorNode,
    pub kind: BlockKind,
    pub begin: OpIndex,
    pub end: OpIndex,
    pub index: BlockIndex,
    pub last_predecessor: Ptr<Block>,
    pub neighboring_predecessor: Ptr<Block>,
    pub single_loop_predecessor: Ptr<Block>,
    pub predecessor_count: u32,
    pub origin: Ptr<Block>,
    /// The {custom_data} field can be used by algorithms to temporarily store
    /// block-specific data. This field is not preserved when constructing a new
    /// output graph and algorithms cannot rely on this field being properly reset
    /// after previous uses.
    pub custom_data: u32,
    pub pgo_execution_count: usize,
}

rt::derives!(Block, base: RandomAccessStackDominatorNode);

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    Merge,
    LoopHeader,
    BranchTarget,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CustomDataKind {
    /// No custom data has been set for this block.
    Unset,
    PhiInputIndex,
    DeferredInSchedule,
}

impl Block {
    #[inline]
    pub unsafe fn new(kind: BlockKind) -> Self {
        Self {
            base: RandomAccessStackDominatorNode::new(),
            kind,
            begin: OpIndex::invalid(),
            end: OpIndex::invalid(),
            index: BlockIndex::invalid(),
            last_predecessor: Ptr::null(),
            neighboring_predecessor: Ptr::null(),
            single_loop_predecessor: Ptr::null(),
            predecessor_count: 0,
            origin: Ptr::null(),
            custom_data: 0,
            pgo_execution_count: 0,
        }
    }

    #[inline]
    pub unsafe fn is_loop(&self) -> bool { matches!(self.kind, BlockKind::LoopHeader) }

    #[inline]
    pub unsafe fn is_merge(&self) -> bool { matches!(self.kind, BlockKind::Merge) }

    #[inline]
    pub unsafe fn is_branch_target(&self) -> bool { matches!(self.kind, BlockKind::BranchTarget) }

    #[inline]
    pub unsafe fn kind(&self) -> BlockKind { self.kind }

    #[inline]
    pub unsafe fn set_kind(&self, kind: BlockKind) { self.m().kind = kind; }

    #[inline]
    pub unsafe fn index(&self) -> BlockIndex { self.index }

    #[inline]
    pub unsafe fn contains(&self, op_idx: OpIndex) -> bool { self.begin.le(op_idx) && op_idx.lt(self.end) }

    #[inline]
    pub unsafe fn is_bound(&self) -> bool { self.index.ne(BlockIndex::invalid()) }

    #[inline]
    pub unsafe fn predecessors(&self, ret: Ptr<SmallVector<Ptr<Self>, 8>>) {
        ret.construct();
        let _result = rt::guard(ret);
        let mut pred = self.last_predecessor;
        while !pred.is_null() {
            ret.push_back(pred);
            pred = pred.neighboring_predecessor;
        }
        reverse(ret.begin_mut(), ret.end_mut());
        core::mem::forget(_result);
    }

    /// Returns an iterable object (defining begin() and end()) to iterate over the
    /// block's predecessors.
    #[inline]
    pub unsafe fn predecessors_iterable(&self) -> NeighboringPredecessorIterable {
        NeighboringPredecessorIterable::new(self.last_predecessor)
    }

    #[inline]
    pub unsafe fn predecessor_count(&self) -> i32 { self.predecessor_count as i32 }

    pub const INVALID_PREDECESSOR_INDEX: i32 = -1;
}

pub static INVALID_PREDECESSOR_INDEX_STATIC: rt::Const<i32> = rt::Const::new(Block::INVALID_PREDECESSOR_INDEX);

impl Block {
    /// Returns the index of {target} in the predecessors of the current Block.
    /// If {target} is not a direct predecessor, returns -1.
    #[inline]
    pub unsafe fn get_predecessor_index(&self, target: Ptr<Self>) -> i32 {
        let mut pred_count: i32 = 0;
        let mut pred_reverse_index: i32 = -1;
        let mut pred = self.last_predecessor;
        while !pred.is_null() {
            if pred == target {
                rt::dcheck!(pred_reverse_index == -1);
                pred_reverse_index = pred_count;
            }
            pred_count = pred_count.wrapping_add(1);
            pred = pred.neighboring_predecessor;
        }
        if pred_reverse_index == -1 {
            return Self::INVALID_PREDECESSOR_INDEX;
        }
        pred_count.wrapping_sub(pred_reverse_index).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn last_predecessor(&self) -> Ptr<Self> { self.last_predecessor }

    #[inline]
    pub unsafe fn neighboring_predecessor(&self) -> Ptr<Self> { self.neighboring_predecessor }

    #[inline]
    // DCHECK_EQ(predecessor_count == 0, last_predecessor == nullptr);
    pub unsafe fn has_predecessors(&self) -> bool { !self.last_predecessor.is_null() }

    #[inline]
    pub unsafe fn reset_last_predecessor(&self) {
        self.m().last_predecessor = Ptr::null();
        self.m().predecessor_count = 0;
    }

    #[inline]
    pub unsafe fn reset_all_predecessors(&self) {
        let mut pred = self.last_predecessor;
        self.m().last_predecessor = Ptr::null();
        while !pred.neighboring_predecessor.is_null() {
            let tmp = pred.neighboring_predecessor;
            pred.m().neighboring_predecessor = Ptr::null();
            pred = tmp;
        }
        self.m().predecessor_count = 0;
    }

    #[inline]
    // DCHECK(is_loop());
    pub unsafe fn single_loop_predecessor(&self) -> Ptr<Self> { self.single_loop_predecessor }

    #[inline]
    pub unsafe fn set_single_loop_predecessor(&self, single_loop_predecessor: Ptr<Self>) {
        rt::dcheck!(self.is_loop());
        rt::dcheck!(self.single_loop_predecessor.is_null());
        rt::dcheck!(!single_loop_predecessor.is_null());
        self.m().single_loop_predecessor = single_loop_predecessor;
    }

    /// The block from the previous graph which produced the current block. This
    /// has to be updated to be the last block that contributed operations to the
    /// current block to ensure that phi nodes are created correctly.
    #[inline]
    pub unsafe fn set_origin(&self, origin: Ptr<Self>) {
        // DCHECK_IMPLIES(origin != nullptr, origin->graph_generation + 1 == graph_generation);
        self.m().origin = origin;
    }

    /// The block from the input graph that is equivalent as a predecessor. It is
    /// only available for bound blocks and it does *not* refer to an equivalent
    /// block as a branch destination.
    #[inline]
    // DCHECK(is_bound());
    pub unsafe fn origin_for_block_end(&self) -> Ptr<Self> { self.origin }

    #[inline]
    // DCHECK(is_loop());
    pub unsafe fn origin_for_loop_header(&self) -> Ptr<Self> { self.origin }

    #[inline]
    pub unsafe fn is_complete(&self) -> bool { self.end.valid() }

    #[inline]
    // DCHECK(begin.valid());
    pub unsafe fn begin(&self) -> OpIndex { self.begin }

    #[inline]
    // DCHECK(end.valid());
    pub unsafe fn end(&self) -> OpIndex { self.end }

    /// Returns an approximation of the number of operations contained in this
    /// block, by counting how many slots it contains. Depending on the size of the
    /// operations it contains, this could be exactly how many operations it
    /// contains, or it could be less.
    #[inline]
    pub unsafe fn op_count_upper_bound(&self) -> i32 { self.end().id().wrapping_sub(self.begin().id()) as i32 }

    #[inline]
    pub unsafe fn set_custom_data(&self, data: u32, kind_for_debug_check: CustomDataKind) {
        self.m().custom_data = data;
    }

    #[inline]
    // DCHECK_EQ(custom_data_kind_for_debug_check, kind_for_debug_check);
    pub unsafe fn get_custom_data(&self, kind_for_debug_check: CustomDataKind) -> u32 { self.custom_data }

    #[inline]
    pub unsafe fn set_pgo_execution_count(&self, count: usize) { self.m().pgo_execution_count = count; }

    #[inline]
    pub unsafe fn pgo_execution_count(&self) -> usize { self.pgo_execution_count }

    /// add_predecessor should never be called directly except from Assembler's
    /// add_predecessor and split_edge methods, which takes care of maintaining
    /// split-edge form.
    #[inline]
    pub unsafe fn add_predecessor(&self, predecessor: Ptr<Self>) {
        // DCHECK(!is_bound() || (predecessors().size() == 1 && kind == Kind::LoopHeader));
        rt::dcheck!(predecessor.neighboring_predecessor.is_null());
        predecessor.m().neighboring_predecessor = self.last_predecessor;
        self.m().last_predecessor = predecessor;
        self.m().predecessor_count = self.predecessor_count.wrapping_add(1);
    }
}

impl PredecessorIterator {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        rt::dcheck!(!self.current.is_null());
        self.m().current = self.current.neighboring_predecessor();
        self.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph {
    pub origin: GraphOrigin,
    pub operations: OperationBuffer,
    pub bound_blocks: ZoneVector<Ptr<Block>>,
    /// The next two fields essentially form a `ZoneVector` but with pointer
    /// stability for the `Block` elements. That is, `all_blocks` contains
    /// pointers to (potentially non-contiguous) Zone-allocated `Block`s.
    /// Each pointer in `all_blocks` points to already allocated space, but they
    /// are only properly value-initialized up to index `next_block`.
    pub all_blocks: Vector<Ptr<Block>>,
    pub next_block: usize,
    pub op_to_block: GrowingOpIndexSidetable<BlockIndex>,
    /// When `reorder_blocks` is called, `block_permutation` contains the original
    /// order of blocks in order to provide a proper OpIndex->Block mapping for
    /// `block_of`. In non-reordered graphs, this vector is empty.
    pub block_permutation: ZoneVector<Ptr<Block>>,
    pub graph_zone: Ptr<Zone>,
    pub source_positions: GrowingOpIndexSidetable<SourcePosition>,
    pub operation_origins: GrowingOpIndexSidetable<OpIndex>,
    pub dominator_tree_depth: u32,
    /// {max_merge_pred_count} stores the maximum number of predecessors that any
    /// Merge in the graph has.
    pub max_merge_pred_count: u32,
    pub operation_types: GrowingOpIndexSidetable<Type>,
    pub companion: Ptr<Graph>,
    pub has_profile: bool,
    // Phase specific data.
    // For some reducers/phases, we use the graph to pass data around. These data
    // should always be invalidated at the end of the graph copy.
    pub loop_unrolling_analyzer: Ptr<LoopUnrollingAnalyzer>,
    /// {stack_checks_to_remove} contains the BlockIndex of loop headers whose
    /// stack checks should be removed.
    /// TODO(dmercadier): using the Zone for a resizable structure is not great
    /// (because it tends to waste memory), but using a newed/malloced structure in
    /// the Graph means that we have to remember to delete/free it, which isn't
    /// convenient, because Zone memory typically isn't manually deleted (and the
    /// Graph thus isn't). Still, it's probably not a big deal, because
    /// {stack_checks_to_remove} should never contain more than a handful of
    /// items, and thus shouldn't waste too much memory.
    pub stack_checks_to_remove: ZoneAbslFlatHashSetU32,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GraphOrigin {
    Invalid,
    CreatedFromTurbofan,
    CreatedFromMaglev,
    PureTurboshaft,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpIndexIterator {
    pub index: OpIndex,
    pub graph: Ptr<Graph>,
}

impl OpIndexIterator {
    #[inline]
    pub unsafe fn new(index: OpIndex, graph: Ptr<Graph>) -> Self { Self { index, graph } }

    #[inline]
    pub unsafe fn deref(self) -> OpIndex { self.index }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().index = self.graph.next_index(self.index);
        self.p()
    }

    #[inline]
    pub unsafe fn dec(&self) -> Ptr<Self> {
        self.m().index = self.graph.previous_index(self.index);
        self.p()
    }

    #[inline]
    // DCHECK_EQ(graph, other.graph);
    pub unsafe fn ne(self, other: Self) -> bool { self.index.ne(other.index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationIterator {
    pub index: OpIndex,
    pub graph: Ptr<Graph>,
}

impl OperationIterator {
    #[inline]
    pub unsafe fn new(index: OpIndex, graph: Ptr<Graph>) -> Self { Self { index, graph } }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        // DCHECK_NE(index, graph->end_index());
        self.m().index = self.graph.next_index(self.index);
        self.p()
    }

    #[inline]
    pub unsafe fn dec(&self) -> Ptr<Self> {
        // DCHECK_NE(index, graph->begin_index());
        self.m().index = self.graph.previous_index(self.index);
        self.p()
    }

    #[inline]
    // DCHECK_EQ(graph, other.graph);
    pub unsafe fn ne(self, other: Self) -> bool { self.index.ne(other.index) }

    #[inline]
    pub unsafe fn deref_const(&self) -> Ptr<Operation> { self.graph.get(self.index) }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<Operation> { self.graph.get_mut(self.index) }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<Operation> { self.graph.get_mut(self.index) }
}

impl Graph {
    /// A big initial capacity prevents many growing steps. It also makes sense
    /// because the graph and its memory is recycled for following phases.
    #[inline]
    pub unsafe fn construct(&self, graph_zone: Ptr<Zone>, origin: GraphOrigin, initial_capacity: usize) {
        self.m().origin = origin;
        self.m().operations = OperationBuffer::new(graph_zone, initial_capacity);
        self.m().bound_blocks = ZoneVector::<Ptr<Block>>::new(graph_zone);
        self.m().all_blocks = Vector::<Ptr<Block>>::new();
        self.m().next_block = 0;
        self.m().op_to_block = GrowingOpIndexSidetable::<BlockIndex>::new(graph_zone, self.p());
        self.m().block_permutation = ZoneVector::<Ptr<Block>>::new(graph_zone);
        self.m().graph_zone = graph_zone;
        self.m().source_positions = GrowingOpIndexSidetable::<SourcePosition>::new(graph_zone, self.p());
        self.m().operation_origins = GrowingOpIndexSidetable::<OpIndex>::new(graph_zone, self.p());
        self.m().dominator_tree_depth = 0;
        self.m().max_merge_pred_count = 0;
        self.m().operation_types = GrowingOpIndexSidetable::<Type>::new(graph_zone, self.p());
        self.m().companion = Ptr::null();
        self.m().has_profile = false;
        self.m().loop_unrolling_analyzer = Ptr::null();
        self.stack_checks_to_remove.construct(graph_zone, 0);
    }

    /// Reset the graph to recycle its memory.
    #[inline]
    pub unsafe fn reset(&self) {
        self.operations.reset();
        self.bound_blocks.clear();
        // No need to explicitly reset `all_blocks`, since we will placement-new
        // new blocks into it, reusing the already allocated backing storage.
        self.m().next_block = 0;
        self.op_to_block.reset();
        self.block_permutation.clear();
        self.source_positions.reset_source_position();
        self.operation_origins.reset();
        self.operation_types.reset_type();
        self.m().dominator_tree_depth = 0;
        self.m().max_merge_pred_count = 0;
        // Do not reset of graph_kind as it is propagated along
        // the phases.
    }

    #[inline(always)]
    pub unsafe fn get(&self, i: OpIndex) -> Ptr<Operation> {
        rt::dcheck!(i.valid());
        // DCHECK(BelongsToThisGraph(i));
        // `Operation` contains const fields and can be overwritten with placement
        // new. Therefore, std::launder is necessary to avoid undefined behavior.
        let ptr = launder::<Operation>(self.operations.get(i).cast());
        // Detect invalid memory by checking if opcode is valid.
        rt::dcheck!((opcode_index(ptr.opcode) as i32) < NUMBER_OF_OPCODES as i32);
        ptr
    }

    #[inline(always)]
    pub unsafe fn get_mut(&self, i: OpIndex) -> Ptr<Operation> {
        rt::dcheck!(i.valid());
        // DCHECK(BelongsToThisGraph(i));
        // `Operation` contains const fields and can be overwritten with placement
        // new. Therefore, std::launder is necessary to avoid undefined behavior.
        let ptr = launder::<Operation>(self.operations.get_mut(i).cast());
        // Detect invalid memory by checking if opcode is valid.
        rt::dcheck!((opcode_index(ptr.opcode) as i32) < NUMBER_OF_OPCODES as i32);
        ptr
    }

    #[inline]
    pub unsafe fn kill_operation(&self, i: OpIndex) { self.replace_dead_op(i); }

    #[inline]
    pub unsafe fn start_block_mut(&self) -> Ptr<Block> { self.get_block_index_mut(BlockIndex::with_id(0)) }

    #[inline]
    pub unsafe fn start_block(&self) -> Ptr<Block> { self.get_block_index(BlockIndex::with_id(0)) }

    #[inline]
    // DCHECK_LT(i.id(), bound_blocks.size());
    pub unsafe fn get_block_index_mut(&self, i: BlockIndex) -> Ptr<Block> {
        *self.bound_blocks.index_mut(i.id() as usize)
    }

    #[inline]
    // DCHECK_LT(i.id(), bound_blocks.size());
    pub unsafe fn get_block_index(&self, i: BlockIndex) -> Ptr<Block> { *self.bound_blocks.index(i.id() as usize) }

    #[inline]
    pub unsafe fn index(&self, op: Ptr<Operation>) -> OpIndex {
        let result = self.operations.index(op);
        result
    }

    #[inline]
    pub unsafe fn block_of(&self, index: OpIndex) -> BlockIndex {
        let mut it: Ptr<Ptr<Block>> = if self.block_permutation.empty() {
            upper_bound(
                self.bound_blocks.begin(),
                self.bound_blocks.end(),
                index.p(),
                |value: OpIndex, b: Ptr<Block>| value.lt(b.begin),
            )
        } else {
            upper_bound(
                self.block_permutation.begin(),
                self.block_permutation.end(),
                index.p(),
                |value: OpIndex, b: Ptr<Block>| value.lt(b.begin),
            )
        };
        it = prev(it);
        rt::dcheck!((*it).contains(index));
        (*it).index()
    }

    #[inline]
    pub unsafe fn set_block_of(&self, block: BlockIndex, op: OpIndex) { *self.op_to_block.index_mut(op).m() = block; }

    #[inline]
    pub unsafe fn block_index_of(&self, op: OpIndex) -> BlockIndex { *self.op_to_block.index(op) }

    #[inline]
    pub unsafe fn block_index_of_operation(&self, op: Ptr<Operation>) -> BlockIndex {
        *self.op_to_block.index(self.index(op))
    }

    #[inline]
    pub unsafe fn next_index(&self, idx: OpIndex) -> OpIndex {
        let next = self.operations.next(idx);
        next
    }

    #[inline]
    pub unsafe fn previous_index(&self, idx: OpIndex) -> OpIndex {
        let prev = self.operations.previous(idx);
        prev
    }

    #[inline]
    pub unsafe fn last_operation(&self) -> OpIndex { self.previous_index(self.next_operation_index()) }

    #[inline]
    pub unsafe fn allocate(&self, slot_count: usize) -> Ptr<usize> { self.operations.allocate(slot_count) }

    #[inline]
    pub unsafe fn remove_last(&self) {
        self.decrement_input_uses(self.all_operations_mut().rbegin().deref_operation());
        self.operations.remove_last();
    }

    #[inline(always)]
    pub unsafe fn add_with_arg<Op: Copy, Args0: Copy, const N: usize>(&self, args: Args0) -> Ptr<Op>
    where
        OperationT<Op>: MakeWithArgs<Args0, Op> + Inputs,
    {
        let op = FixedArityOperationT::<N, Op>::make_with_arg::<Args0>(self.p(), args);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_with_3_args<Op: Copy, Args0: Copy, Args1: Copy, Args2: Copy, const N: usize>(
        &self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
    ) -> Ptr<Op>
    where
        OperationT<Op>: MakeWith3Args<Args0, Args1, Args2, Op> + Inputs,
    {
        let op = FixedArityOperationT::<N, Op>::make_with_3_args::<Args0, Args1, Args2>(self.p(), args, args_2, args_3);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_with_2_args<Op: Copy, Args0: Copy, Args1: Copy, const N: usize>(
        &self,
        args: Args0,
        args_2: Args1,
    ) -> Ptr<Op>
    where
        OperationT<Op>: MakeWith2Args<Args0, Args1, Op> + Inputs,
    {
        let op = FixedArityOperationT::<N, Op>::make_with_2_args::<Args0, Args1>(self.p(), args, args_2);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_2<Op: Copy, Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy, const N: usize>(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
    ) -> Ptr<Op>
    where
        OperationT<Op>: MakeWith6Args<Args2, Args3, Args4, Args5, Op> + Inputs,
    {
        let op = FixedArityOperationT::<N, Op>::make_graph::<Args2, Args3, Args4, Args5>(
            self.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_optional_op_index<Op: Copy, Args2: Copy, Args3: Copy, T: Copy>(
        &self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: Args2,
        args_4: Args3,
    ) -> Ptr<Op>
    where
        Op: MakeWithObject<T, EagerFrameState, Args2, Args3>,
        OperationT<Op>: Inputs,
    {
        let op = <Op as MakeWithObject<T, EagerFrameState, Args2, Args3>>::make(
            self.p(),
            args.to_v::<T>(),
            OptionalV::<EagerFrameState>::from_index(args_2),
            args_3,
            args_4,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_optional_v_3<Op: Copy, Args2: Copy, Args3: Copy, T: Copy, U: Copy>(
        &self,
        args: ShadowyOpIndex,
        args_2: OptionalV<T>,
        args_3: Args2,
        args_4: Args3,
    ) -> Ptr<Op>
    where
        Op: MakeWithObject<U, T, Args2, Args3>,
        OperationT<Op>: Inputs,
    {
        let op = <Op as MakeWithObject<U, T, Args2, Args3>>::make(self.p(), args.to_v::<U>(), args_2, args_3, args_4);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index<Op: Copy, Args3: Copy, Args4: Copy, Args5: Copy, Args6: Copy, Args7: Copy>(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
        args_8: Args7,
    ) -> Ptr<Op>
    where
        OperationT<Op>: MakeWith8Args<Args3, Args4, Args5, Args6, Args7, Op> + Inputs,
    {
        let op = FixedArityOperationT::<3, Op>::make::<Args3, Args4, Args5, Args6, Args7>(
            self.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_optional_v<
        Op: Copy,
        Args2: Copy,
        Args3: Copy,
        Args4: Copy,
        Args5: Copy,
        Args6: Copy,
        Args7: Copy,
        T: Copy,
        U: Copy,
    >(
        &self,
        args: ShadowyOpIndex,
        args_2: OptionalV<T>,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
        args_8: Args7,
    ) -> Ptr<Op>
    where
        Op: MakeWithBase<U, T, Args2, Args3, Args4, Args5, Args6, Args7>,
        OperationT<Op>: Inputs,
    {
        let op = <Op as MakeWithBase<U, T, Args2, Args3, Args4, Args5, Args6, Args7>>::make(
            self.p(),
            args.to_v::<U>(),
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_4<Op: Copy, Args1: Copy, Args2: Copy, Args3: Copy, const N: usize>(
        &self,
        args: ShadowyOpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
    ) -> Ptr<Op>
    where
        OperationT<Op>: MakeWith4Args<Args1, Args2, Args3, Op> + Inputs,
    {
        let op = FixedArityOperationT::<N, Op>::make_3::<Args1, Args2, Args3>(self.p(), args, args_2, args_3, args_4);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add<Op: Copy>(&self) -> Ptr<Op>
    where
        OperationT<Op>: operations::Make<Op> + Inputs,
    {
        let op = FixedArityOperationT::<0, Op>::make(self.p());
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_2<Op: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy, const N: usize>(
        &self,
        args: ShadowyOpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
    ) -> Ptr<Op>
    where
        OperationT<Op>: MakeWith5Args<Args1, Args2, Args3, Args4, Op> + Inputs,
    {
        let op = FixedArityOperationT::<N, Op>::make_shadowy_op_index::<Args1, Args2, Args3, Args4>(
            self.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_3<Op: Copy, Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy, Args6: Copy, const N: usize>(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
    ) -> Ptr<Op>
    where
        OperationT<Op>: MakeWith7Args<Args2, Args3, Args4, Args5, Args6, Op> + Inputs,
    {
        let op = FixedArityOperationT::<N, Op>::make_2::<Args2, Args3, Args4, Args5, Args6>(
            self.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_optional_op_index_2<Op: Copy, Args2: Copy, T: Copy, U: Copy>(
        &self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: Args2,
    ) -> Ptr<Op>
    where
        Op: Make<T, U, Args2>,
        OperationT<Op>: Inputs,
    {
        let op =
            <Op as Make<T, U, Args2>>::make(self.p(), args.to_v::<T>(), OptionalV::<U>::from_index(args_2), args_3);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_optional_v_2<Op: Copy, Args2: Copy, T: Copy, U: Copy>(
        &self,
        args: ShadowyOpIndex,
        args_2: OptionalV<T>,
        args_3: Args2,
    ) -> Ptr<Op>
    where
        Op: Make<U, T, Args2>,
        OperationT<Op>: Inputs,
    {
        let op = <Op as Make<U, T, Args2>>::make(self.p(), args.to_v::<U>(), args_2, args_3);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline]
    pub unsafe fn replace<Args1: Copy>(&self, replaced: OpIndex, args: Vector<OpIndex>, args_2: Args1)
    where
        OperationT<PhiOp>: MakeWith2ArgsShadowyOpIndexVectorWrapper<Args1>,
    {
        let old_op = self.get_mut(replaced);
        self.decrement_input_uses(old_op);
        let old_uses = old_op.saturated_use_count;
        let new_op: Ptr<PhiOp> = {
            let _replace_scope = rt::scoped(ReplaceScope::new(self.operations.p(), replaced));
            OperationT::<PhiOp>::make_shadowy_op_index_vector_wrapper::<Args1>(
                self.p(),
                ShadowyOpIndexVectorWrapper::from_op_index(args),
                args_2,
            )
        };
        new_op.m().saturated_use_count = old_uses;
        self.increment_input_uses(new_op);
    }

    #[inline]
    pub unsafe fn increment_input_uses<Op: Copy>(&self, op: Ptr<Op>)
    where
        OperationT<Op>: Inputs,
    {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range = <OperationT<Op> as Inputs>::inputs(&op.cast::<OperationT<Op>>());
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            // DCHECK(!Get(input).Is<MakeTupleOp>());
            self.get_mut(input).saturated_use_count.incr();
        }
    }

    #[inline(always)]
    pub unsafe fn add_array_atomic_rmw_op_optional_op_index(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: SharedFlag,
        args_8: AtomicMemoryOrder,
    ) -> Ptr<ArrayAtomicRMWOp> {
        let op = ArrayAtomicRMWOp::make(
            self.p(),
            args.to_v::<Union<WasmArray, WasmNull>>(),
            args_2.to_v::<Word32>(),
            args_3.base,
            OptionalV::from_index(args_4),
            args_5,
            args_6,
            args_7,
            args_8,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_array_atomic_rmw_op_any(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: OptionalV<Any>,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: SharedFlag,
        args_8: AtomicMemoryOrder,
    ) -> Ptr<ArrayAtomicRMWOp> {
        let op = ArrayAtomicRMWOp::make(
            self.p(),
            args.to_v::<Union<WasmArray, WasmNull>>(),
            args_2.to_v::<Word32>(),
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_atomic_rmw_op_optional_op_index(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> Ptr<AtomicRMWOp> {
        let op = AtomicRMWOp::make(
            self.p(),
            args.base,
            args_2.to_v::<Word64>(),
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_atomic_rmw_op_shadowy_op_index(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> Ptr<AtomicRMWOp> {
        let op = AtomicRMWOp::make(
            self.p(),
            args.base,
            args_2.to_v::<Word64>(),
            args_3.base,
            OptionalOpIndex::from_op_index(args_4.base),
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_atomic_word32_pair_op(
        &self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> Ptr<AtomicWord32PairOp> {
        let op = AtomicWord32PairOp::make(
            self.p(),
            args.to_v::<Word64>(),
            OptionalV::from_index(args_2),
            OptionalV::from_index(args_3),
            OptionalV::from_index(args_4),
            OptionalV::from_index(args_5),
            OptionalV::from_index(args_6),
            args_7,
            args_8,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_call_op(
        &self,
        args: ShadowyOpIndex,
        args_2: OptionalV<LazyFrameState>,
        args_3: ShadowyOpIndexVectorWrapper,
        args_4: Ptr<TSCallDescriptor>,
        args_5: OpEffects,
    ) -> Ptr<CallOp> {
        let op = CallOp::make(self.p(), args.to_v::<CallTarget>(), args_2, args_3.to_op_index_vector(), args_4, args_5);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_check_maps_op_optional_op_index(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> Ptr<CheckMapsOp> {
        let op = CheckMapsOp::make(
            self.p(),
            args.to_v::<HeapObject>(),
            args_2.to_v::<EagerFrameState>(),
            OptionalV::from_index(args_3),
            args_4,
            args_5,
            args_6,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_check_maps_op_map(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV<Map>,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> Ptr<CheckMapsOp> {
        let op = CheckMapsOp::make(
            self.p(),
            args.to_v::<HeapObject>(),
            args_2.to_v::<EagerFrameState>(),
            args_3,
            args_4,
            args_5,
            args_6,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_debug_print_op(
        &self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> Ptr<DebugPrintOp> {
        let op = DebugPrintOp::make(self.p(), args.base, OptionalV::from_index(args_2), args_3);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_fast_api_call_op(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndexVectorWrapper,
        args_5: Ptr<FastApiCallParameters>,
        args_6: Vector<RegisterRepresentation>,
    ) -> Ptr<FastApiCallOp> {
        let op = FastApiCallOp::make(
            self.p(),
            args.to_v::<LazyFrameState>(),
            args_2.to_v::<Object>(),
            args_3.to_v::<Context>(),
            args_4.to_op_index_vector(),
            args_5,
            args_6,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_frame_state_op_op_index(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> Ptr<FrameStateOp> {
        let op = OperationT::<FrameStateOp>::make_shadowy_op_index_vector_wrapper(
            self.p(),
            ShadowyOpIndexVectorWrapper::from_op_index_2(args),
            args_2,
            args_3,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_frame_state_op_shadowy_op_index_vector_wrapper(
        &self,
        args: ShadowyOpIndexVectorWrapper,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> Ptr<FrameStateOp> {
        let op = OperationT::<FrameStateOp>::make_shadowy_op_index_vector_wrapper(self.p(), args, args_2, args_3);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_load_dictionary_field_op(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: LazyDeoptOnThrow,
    ) -> Ptr<LoadDictionaryFieldOp> {
        let op = FixedArityOperationT::<4, LoadDictionaryFieldOp>::make(
            self.p(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_load_op(
        &self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> Ptr<LoadOp> {
        let op = LoadOp::make(self.p(), args.base, args_2, args_3, args_4, args_5, args_6, args_7);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_make_tuple_op_op_index(&self, args: Vector<OpIndex>) -> Ptr<MakeTupleOp> {
        let op = OperationT::<MakeTupleOp>::make_shadowy_op_index_vector_wrapper(
            self.p(),
            ShadowyOpIndexVectorWrapper::from_op_index_2(args),
        );
        self.increment_input_uses_make_tuple_op(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_make_tuple_op_shadowy_op_index_vector_wrapper(
        &self,
        args: ShadowyOpIndexVectorWrapper,
    ) -> Ptr<MakeTupleOp> {
        let op = OperationT::<MakeTupleOp>::make_shadowy_op_index_vector_wrapper(self.p(), args);
        self.increment_input_uses_make_tuple_op(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_phi_op(&self, args: ShadowyOpIndexVectorWrapper, args_2: RegisterRepresentation) -> Ptr<PhiOp> {
        let op = OperationT::<PhiOp>::make_shadowy_op_index_vector_wrapper(self.p(), args, args_2);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_return_op_op_index(&self, args: ShadowyOpIndex, args_2: Vector<OpIndex>) -> Ptr<ReturnOp> {
        let op = ReturnOp::make(self.p(), args.to_v::<Word32>(), args_2.to_vector());
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_return_op_shadowy_op_index_vector_wrapper(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndexVectorWrapper,
    ) -> Ptr<ReturnOp> {
        let op = ReturnOp::make(self.p(), args.to_v::<Word32>(), args_2.to_op_index_vector());
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_store_op(
        &self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: ShadowyOpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional_2<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> Ptr<StoreOp> {
        let op = StoreOp::make(
            self.p(),
            args.base,
            args_2,
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_struct_atomic_rmw_op_optional_op_index(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: AtomicRMWOpBinOp,
        args_5: Ptr<StructType>,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> Ptr<StructAtomicRMWOp> {
        let op = StructAtomicRMWOp::make(
            self.p(),
            args.to_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(),
            args_2.to_v::<Any>(),
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_struct_atomic_rmw_op_any(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV<Any>,
        args_4: AtomicRMWOpBinOp,
        args_5: Ptr<StructType>,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> Ptr<StructAtomicRMWOp> {
        let op = StructAtomicRMWOp::make(
            self.p(),
            args.to_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(),
            args_2.to_v::<Any>(),
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_struct_get_op(
        &self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: Ptr<StructType>,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional_2<u8>,
    ) -> Ptr<StructGetOp> {
        let op = StructGetOp::make(
            self.p(),
            args.to_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(),
            OptionalV::from_index(args_2),
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_struct_set_op_optional_op_index(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: Ptr<StructType>,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional_2<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> Ptr<StructSetOp> {
        let op = StructSetOp::make(
            self.p(),
            args.to_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(),
            args_2.to_v::<Any>(),
            OptionalV::from_index(args_3),
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_struct_set_op_eager_frame_state(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV<EagerFrameState>,
        args_4: Ptr<StructType>,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional_2<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> Ptr<StructSetOp> {
        let op = StructSetOp::make(
            self.p(),
            args.to_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(),
            args_2.to_v::<Any>(),
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_tail_call_op_op_index(
        &self,
        args: ShadowyOpIndex,
        args_2: Vector<OpIndex>,
        args_3: Ptr<TSCallDescriptor>,
    ) -> Ptr<TailCallOp> {
        let op = TailCallOp::make(self.p(), args.base, args_2.to_vector(), args_3);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_tail_call_op_shadowy_op_index_vector_wrapper(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndexVectorWrapper,
        args_3: Ptr<TSCallDescriptor>,
    ) -> Ptr<TailCallOp> {
        let op = TailCallOp::make(self.p(), args.base, args_2.to_op_index_vector(), args_3);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_wasm_trap_op_optional_op_index(&self, args: OptionalOpIndex, args_2: TrapId) -> Ptr<WasmTrapOp> {
        let op = WasmTrapOp::make(self.p(), OptionalV::from_index(args), args_2);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_wasm_trap_op_eager_frame_state(
        &self,
        args: OptionalV<EagerFrameState>,
        args_2: TrapId,
    ) -> Ptr<WasmTrapOp> {
        let op = WasmTrapOp::make(self.p(), args, args_2);
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_wasm_type_cast_op(
        &self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> Ptr<WasmTypeCastOp> {
        let op = WasmTypeCastOp::make(
            self.p(),
            args.to_v::<Object>(),
            OptionalV::from_index(args_2),
            OptionalV::from_index(args_3),
            args_4,
        );
        self.increment_input_uses(op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline]
    pub unsafe fn replace_dead_op(&self, replaced: OpIndex) {
        let old_op = self.get_mut(replaced);
        self.decrement_input_uses(old_op);
        let new_op: Ptr<DeadOp> = {
            let _replace_scope = rt::scoped(ReplaceScope::new(self.operations.p(), replaced));
            FixedArityOperationT::<0, DeadOp>::make(self.p())
        };
        self.increment_input_uses(new_op);
    }

    #[inline]
    pub unsafe fn replace_goto_op(&self, replaced: OpIndex, args: Ptr<Block>, args_2: bool) {
        let old_op = self.get_mut(replaced);
        self.decrement_input_uses(old_op);
        let old_uses = old_op.saturated_use_count;
        let new_op: Ptr<GotoOp> = {
            let _replace_scope = rt::scoped(ReplaceScope::new(self.operations.p(), replaced));
            FixedArityOperationT::<0, GotoOp>::make_with_2_args(self.p(), args, args_2)
        };
        new_op.m().saturated_use_count = old_uses;
        self.increment_input_uses(new_op);
    }

    #[inline(always)]
    pub unsafe fn new_loop_header(&self, origin: Ptr<Block>) -> Ptr<Block> {
        self.new_block_block_kind(BlockKind::LoopHeader, origin)
    }

    #[inline(always)]
    pub unsafe fn new_block(&self, origin: Ptr<Block>) -> Ptr<Block> {
        self.new_block_block_kind(BlockKind::Merge, origin)
    }

    #[inline(always)]
    pub unsafe fn new_block_unchecked(&self, kind: BlockKind, origin: Ptr<Block>) -> Ptr<Block> {
        let v = self.next_block;
        self.m().next_block = v.wrapping_add(1);
        let result = *self.all_blocks.index(v);
        rt::new_at(result, Block::new(kind));
        if !origin.is_null() {
            result.set_pgo_execution_count(origin.pgo_execution_count());
        }
        result.set_origin(origin);
        result
    }

    #[inline(always)]
    pub unsafe fn new_block_block_kind(&self, kind: BlockKind, origin: Ptr<Block>) -> Ptr<Block> {
        if self.next_block == self.all_blocks.size() {
            return self.grow_and_new_block(kind, origin);
        }
        self.new_block_unchecked(kind, origin)
    }

    #[inline(always)]
    pub unsafe fn add_with_block(&self, block: Ptr<Block>) -> bool {
        // DCHECK_EQ(block->graph_generation, generation);
        if !self.bound_blocks.empty() && !block.has_predecessors() {
            return false;
        }
        rt::dcheck!(!block.begin.valid());
        block.m().begin = self.next_operation_index();
        rt::dcheck!(block.index.eq(BlockIndex::invalid()));
        block.m().index = self.next_block_index();
        self.bound_blocks.push_back_copy(block.p());
        let depth = block.compute_dominator();
        self.m().dominator_tree_depth = self.dominator_tree_depth.max(depth);
        self.m().max_merge_pred_count = self.max_merge_pred_count.max(block.predecessor_count() as u32);
        true
    }

    #[inline]
    pub unsafe fn finalize(&self, block: Ptr<Block>) {
        rt::dcheck!(!block.end.valid());
        block.m().end = self.next_operation_index();
        // Upading mapping from Operations to Blocks for the Operations in {block}.
        let range = self.operations_mut(block);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let op = begin.deref();
            self.set_block_of(block.index(), self.index(op));
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn turn_loop_into_merge(&self, loop_: Ptr<Block>) {
        rt::dcheck!(loop_.is_loop());
        rt::dcheck!(loop_.predecessor_count() == 1);
        loop_.m().kind = BlockKind::Merge;
        let range = self.operations_mut(loop_);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let op = begin.deref();
            let pending_phi = op.try_cast_mut::<PendingLoopPhiOp, { OperationT::<PendingLoopPhiOp>::OPCODE as u8 }>();
            if !pending_phi.is_null() {
                self.replace(
                    self.index(pending_phi.cast()),
                    vector_of_initializer_list(initializer_list::of(&[pending_phi.first()])),
                    pending_phi.rep,
                );
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn next_operation_index(&self) -> OpIndex { self.end_index() }

    #[inline]
    pub unsafe fn next_block_index(&self) -> BlockIndex { BlockIndex::with_id(self.bound_blocks.size() as u32) }

    #[inline]
    pub unsafe fn graph_zone(&self) -> Ptr<Zone> { self.graph_zone }

    #[inline]
    pub unsafe fn block_count(&self) -> u32 { self.bound_blocks.size() as u32 }

    #[inline]
    pub unsafe fn op_id_count(&self) -> u32 {
        ((self.operations.size() as usize + (SLOTS_PER_ID - 1)) / SLOTS_PER_ID) as u32
    }

    #[inline]
    pub unsafe fn number_of_operations_for_debugging(&self) -> u32 {
        let mut number_of_operations: u32 = 0;
        let range = self.all_operations();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            number_of_operations = number_of_operations.wrapping_add(1);
            begin.inc();
        }
        number_of_operations
    }

    #[inline]
    pub unsafe fn op_id_capacity(&self) -> u32 { (self.operations.capacity() as usize / SLOTS_PER_ID) as u32 }

    #[inline]
    pub unsafe fn begin_index(&self) -> OpIndex {
        let begin = self.operations.begin_index();
        begin
    }

    #[inline]
    pub unsafe fn end_index(&self) -> OpIndex {
        let end = self.operations.end_index();
        end
    }

    #[inline]
    pub unsafe fn all_operations_mut(&self) -> iterator_range<OperationIterator> {
        self.operations_op_index_mut(self.begin_index(), self.end_index())
    }

    #[inline]
    pub unsafe fn all_operations(&self) -> iterator_range<OperationIterator> {
        self.operations_op_index(self.begin_index(), self.end_index())
    }

    #[inline]
    pub unsafe fn all_operation_indices(&self) -> iterator_range<OpIndexIterator> {
        self.operation_indices_op_index(self.begin_index(), self.end_index())
    }

    #[inline]
    pub unsafe fn operations_mut(&self, block: Ptr<Block>) -> iterator_range<OperationIterator> {
        self.operations_op_index_mut(block.begin, block.end)
    }

    #[inline]
    pub unsafe fn operations(&self, block: Ptr<Block>) -> iterator_range<OperationIterator> {
        self.operations_op_index(block.begin, block.end)
    }

    #[inline]
    pub unsafe fn operation_indices(&self, block: Ptr<Block>) -> iterator_range<OpIndexIterator> {
        self.operation_indices_op_index(block.begin, block.end)
    }

    #[inline]
    // DCHECK(begin.valid());
    // DCHECK(end.valid());
    pub unsafe fn operations_op_index(&self, begin: OpIndex, end: OpIndex) -> iterator_range<OperationIterator> {
        iterator_range::with_begin(OperationIterator::new(begin, self.p()), OperationIterator::new(end, self.p()))
    }

    #[inline]
    // DCHECK(begin.valid());
    // DCHECK(end.valid());
    pub unsafe fn operations_op_index_mut(&self, begin: OpIndex, end: OpIndex) -> iterator_range<OperationIterator> {
        iterator_range::with_begin(OperationIterator::new(begin, self.p()), OperationIterator::new(end, self.p()))
    }

    #[inline]
    // DCHECK(begin.valid());
    // DCHECK(end.valid());
    pub unsafe fn operation_indices_op_index(&self, begin: OpIndex, end: OpIndex) -> iterator_range<OpIndexIterator> {
        iterator_range::with_begin(OpIndexIterator::new(begin, self.p()), OpIndexIterator::new(end, self.p()))
    }

    #[inline]
    pub unsafe fn blocks_mut(&self) -> iterator_range<DerefPtrIterator> {
        iterator_range::with_begin(
            DerefPtrIterator::new(self.bound_blocks.data_mut()),
            DerefPtrIterator::new(self.bound_blocks.data_mut().add(self.bound_blocks.size())),
        )
    }

    #[inline]
    pub unsafe fn blocks(&self) -> iterator_range<DerefPtrIterator> {
        iterator_range::with_begin(
            DerefPtrIterator::new(self.bound_blocks.data()),
            DerefPtrIterator::new(self.bound_blocks.data().add(self.bound_blocks.size())),
        )
    }

    #[inline]
    pub unsafe fn blocks_vector(&self) -> Ptr<ZoneVector<Ptr<Block>>> { self.bound_blocks.p() }

    #[inline]
    // DCHECK(op.destination->is_bound());
    pub unsafe fn is_loop_backedge(&self, op: Ptr<GotoOp>) -> bool {
        op.destination.begin().le(self.index(op.base.base.base.p()))
    }

    #[inline]
    pub unsafe fn source_positions(&self) -> Ptr<GrowingOpIndexSidetable<SourcePosition>> { self.source_positions.p() }

    #[inline]
    pub unsafe fn source_positions_mut(&self) -> Ptr<GrowingOpIndexSidetable<SourcePosition>> {
        self.source_positions.p()
    }

    #[inline]
    pub unsafe fn operation_origins(&self) -> Ptr<GrowingOpIndexSidetable<OpIndex>> { self.operation_origins.p() }

    #[inline]
    pub unsafe fn dominator_tree_depth(&self) -> u32 { self.dominator_tree_depth }

    #[inline]
    pub unsafe fn max_merge_pred_count(&self) -> u32 { self.max_merge_pred_count }

    #[inline]
    pub unsafe fn operation_types(&self) -> Ptr<GrowingOpIndexSidetable<Type>> { self.operation_types.p() }

    #[inline]
    pub unsafe fn operation_types_mut(&self) -> Ptr<GrowingOpIndexSidetable<Type>> { self.operation_types.p() }

    #[inline]
    pub unsafe fn reorder_blocks(&self, permutation: Vector<u32>) {
        // DCHECK_EQ(permutation.size(), bound_blocks.size());
        self.block_permutation.resize_usize(self.bound_blocks.size());
        swap_mut_zone_vector(self.block_permutation.p(), self.bound_blocks.p());
        for i in 0..permutation.size() {
            // DCHECK_LE(0, permutation[i]);
            // DCHECK_LT(permutation[i], block_permutation.size());
            *self.bound_blocks.index_mut(i).m() = *self.block_permutation.index_mut(*permutation.index(i) as usize);
            (*self.bound_blocks.index_mut(i)).m().index = BlockIndex::with_id(i as u32);
        }
    }

    #[inline]
    pub unsafe fn get_or_create_companion(&self) -> Ptr<Self> {
        if self.companion.is_null() {
            self.m().companion =
                self.graph_zone.make_graph_zone(self.graph_zone, self.origin, self.operations.size() as usize);
        }
        self.companion
    }

    /// Swap the graph with its companion graph to turn the output of one phase
    /// into the input of the next phase.
    #[inline]
    pub unsafe fn swap_with_companion(&self) {
        let companion = self.get_or_create_companion();
        swap_mut(self.operations.p(), companion.operations.p());
        swap_mut_zone_vector(self.bound_blocks.p(), companion.bound_blocks.p());
        swap_mut(self.all_blocks.p(), companion.all_blocks.p());
        swap_mut(self.next_block.p(), companion.next_block.p());
        swap_mut_zone_vector(self.block_permutation.p(), companion.block_permutation.p());
        swap_mut(self.graph_zone.p(), companion.graph_zone.p());
        swap_mut(self.max_merge_pred_count.p(), companion.max_merge_pred_count.p());
        self.op_to_block.swap_data(companion.op_to_block.p());
        self.source_positions.swap_data(companion.source_positions.p());
        self.operation_origins.swap_data(companion.operation_origins.p());
        self.operation_types.swap_data(companion.operation_types.p());
        // Reseting phase-specific fields.
        self.m().loop_unrolling_analyzer = Ptr::null();
        RawHashSetU32U32FlatHashSetPolicy::clear(&self.stack_checks_to_remove);
    }

    #[inline]
    pub unsafe fn set_loop_unrolling_analyzer(&self, loop_unrolling_analyzer: Ptr<LoopUnrollingAnalyzer>) {
        rt::dcheck!(self.loop_unrolling_analyzer.is_null());
        self.m().loop_unrolling_analyzer = loop_unrolling_analyzer;
    }

    #[inline]
    // DCHECK_NOT_NULL(loop_unrolling_analyzer);
    pub unsafe fn loop_unrolling_analyzer(&self) -> Ptr<LoopUnrollingAnalyzer> { self.loop_unrolling_analyzer }

    #[inline]
    pub unsafe fn stack_checks_to_remove_mut(&self) -> Ptr<ZoneAbslFlatHashSetU32> { self.stack_checks_to_remove.p() }

    #[inline]
    pub unsafe fn stack_checks_to_remove(&self) -> Ptr<ZoneAbslFlatHashSetU32> { self.stack_checks_to_remove.p() }

    #[inline]
    pub unsafe fn has_profile(&self) -> bool { self.has_profile }

    #[inline]
    pub unsafe fn set_has_profile(&self) { self.m().has_profile = true; }

    #[inline]
    pub unsafe fn increment_input_uses_make_tuple_op(&self, op: Ptr<MakeTupleOp>) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
    }

    #[inline]
    pub unsafe fn decrement_input_uses(&self, op: Ptr<Operation>) {
        // Avoid underflow since synthetic MakeTupleOp inputs are not use-counted.
        if op.is::<{ OperationT::<MakeTupleOp>::OPCODE as u8 }>() {
            return;
        }
        let range = op.inputs();
        for input in rt::values(range.begin(), range.end()) {
            // DCHECK(!Get(input).Is<MakeTupleOp>());
            self.get_mut(input).saturated_use_count.decr();
        }
    }

    /// Allocates pointer-stable storage for new blocks, and pushes the pointers
    /// to that storage to `bound_blocks`. Initialization of the blocks is defered
    /// to when they are actually constructed in `NewBlocks`.
    #[inline(never)]
    pub unsafe fn allocate_new_blocks(&self) {
        let min_capacity: usize = 32;
        let next_capacity = min_capacity.max(self.all_blocks.size().wrapping_mul(2));
        let new_block_count = next_capacity.wrapping_sub(self.all_blocks.size());
        rt::dcheck!(new_block_count > 0);
        let block_storage = self.graph_zone.allocate_vector::<Block>(new_block_count);
        let new_all_blocks = self.graph_zone.allocate_vector::<Ptr<Block>>(next_capacity);
        // DCHECK_EQ(new_all_blocks.size(), all_blocks.size() + new_block_count);
        copy::<_, _, Ptr<Block>>(self.all_blocks.begin(), self.all_blocks.end(), new_all_blocks.begin());
        let insert_begin = new_all_blocks.begin().add(self.all_blocks.size());
        // DCHECK_EQ(insert_begin + new_block_count, new_all_blocks.end());
        for i in 0..new_block_count {
            *insert_begin.add(i).m() = block_storage.index(i);
        }
        let old_all_blocks = self.all_blocks;
        self.m().all_blocks = new_all_blocks;
        if !old_all_blocks.empty() {
            self.graph_zone.delete_array(old_all_blocks.data(), old_all_blocks.length() as usize);
        }
        // Eventually most new blocks will be bound anyway, so pre-allocate as well.
        // DCHECK_LE(bound_blocks.size(), all_blocks.size());
        self.bound_blocks.reserve(self.all_blocks.size());
    }

    #[inline(never)]
    pub unsafe fn grow_and_new_block(&self, kind: BlockKind, origin: Ptr<Block>) -> Ptr<Block> {
        self.allocate_new_blocks();
        self.new_block_unchecked(kind, origin)
    }
}

pub trait MakeWithBase<T, U, V, W, X, Y, Z, T2>: Sized {
    unsafe fn make(
        graph: Ptr<Graph>,
        base: index::V<T>,
        index: OptionalV<U>,
        value_low: V,
        value_high: W,
        expected_low: X,
        expected_high: Y,
        kind: Z,
        offset: T2,
    ) -> Ptr<Self>;
}

pub trait Make<T, U, V>: Sized {
    unsafe fn make(graph: Ptr<Graph>, context: index::V<T>, frame_state: OptionalV<U>, kind: V) -> Ptr<Self>;
}

pub trait MakeWithObject<T, U, V, W>: Sized {
    unsafe fn make(graph: Ptr<Graph>, object: index::V<T>, rtt: OptionalV<U>, frame_state: V, config: W) -> Ptr<Self>;
}

impl<T: Copy> Add<ShadowyOpIndex, T> for Graph
where
    OperationT<T>: MakeWithArgs<ShadowyOpIndex, T> + Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: ShadowyOpIndex) -> Ptr<T> { Graph::add_with_arg::<T, ShadowyOpIndex, 1>(self, args) }
}

impl<T: Copy, U: Copy> Add<Ptr<T>, U> for Graph
where
    OperationT<U>: MakeWithArgs<Ptr<T>, U> + Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: Ptr<T>) -> Ptr<U> { Graph::add_with_arg::<U, Ptr<T>, 0>(self, args) }
}

rt::forward!(Graph as Add<FrameConstantOpKind, FrameConstantOp>: add(&self, args: FrameConstantOpKind) -> Ptr<FrameConstantOp> = Self::add_with_arg::<FrameConstantOp, FrameConstantOpKind, 0>);
rt::forward!(Graph as Add<AtomicMemoryOrder, MemoryBarrierOp>: add(&self, args: AtomicMemoryOrder) -> Ptr<MemoryBarrierOp> = Self::add_with_arg::<MemoryBarrierOp, AtomicMemoryOrder, 0>);
rt::forward!(Graph as Add<ValueType, NullOp>: add(&self, args: ValueType) -> Ptr<NullOp> = Self::add_with_arg::<NullOp, ValueType, 0>);
rt::forward!(Graph as Add<i32, OsrValueOp>: add(&self, args: i32) -> Ptr<OsrValueOp> = Self::add_with_arg::<OsrValueOp, i32, 0>);
rt::forward!(Graph as Add<RootIndex, RootConstantOp>: add(&self, args: RootIndex) -> Ptr<RootConstantOp> = Self::add_with_arg::<RootConstantOp, RootIndex, 0>);
rt::forward!(Graph as Add<AbortReason, RuntimeAbortOp>: add(&self, args: AbortReason) -> Ptr<RuntimeAbortOp> = Self::add_with_arg::<RuntimeAbortOp, AbortReason, 0>);

impl<const N: usize, T: Copy> Add<array<u8, N>, T> for Graph
where
    OperationT<T>: MakeWithArgs<array<u8, N>, T> + Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: array<u8, N>) -> Ptr<T> { Graph::add_with_arg::<T, array<u8, N>, 0>(self, args) }
}

rt::forward!(Graph as Add<usize, WasmIncCoverageCounterOp>: add(&self, args: usize) -> Ptr<WasmIncCoverageCounterOp> = Self::add_with_arg::<WasmIncCoverageCounterOp, usize, 0>);
rt::forward!(Graph as Add<JSStackCheckOpKind, WasmStackCheckOp>: add(&self, args: JSStackCheckOpKind) -> Ptr<WasmStackCheckOp> = Self::add_with_arg::<WasmStackCheckOp, JSStackCheckOpKind, 0>);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, AllocationType, AllocationAlignment, AllocateOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: AllocationType, args_3: AllocationAlignment) -> Ptr<AllocateOp> = Self::add_with_3_args::<AllocateOp, ShadowyOpIndex, AllocationType, AllocationAlignment, 1>);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, SharedFlag, bool, AnyConvertExternOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: SharedFlag, args_3: bool) -> Ptr<AnyConvertExternOp> = Self::add_with_3_args::<AnyConvertExternOp, ShadowyOpIndex, SharedFlag, bool, 1>);

impl<T: Copy, U: Copy, const N: usize> AddWith2Args<ShadowyOpIndex, ShadowyOpIndex, T, U, N, ()> for Graph
where
    OperationT<U>: MakeWith3Args<ShadowyOpIndex, ShadowyOpIndex, T, U> + Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: T) -> Ptr<U> {
        Graph::add_with_3_args::<U, ShadowyOpIndex, ShadowyOpIndex, T, N>(self, args, args_2, args_3)
    }
}

rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind, args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions) -> Ptr<ConvertJSPrimitiveToUntaggedOp> = Self::add_with_3_args::<ConvertJSPrimitiveToUntaggedOp, ShadowyOpIndex, ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions, 1>);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, ConvertOpKind, ConvertOpKind, ConvertOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: ConvertOpKind, args_3: ConvertOpKind) -> Ptr<ConvertOp> = Self::add_with_3_args::<ConvertOp, ShadowyOpIndex, ConvertOpKind, ConvertOpKind, 1>);

impl<T: Copy> AddWith2Args<ShadowyOpIndex, NumericKind, FloatRepresentation, T, 0, ()> for Graph
where
    OperationT<T>: MakeWith3Args<ShadowyOpIndex, NumericKind, FloatRepresentation, T> + Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: ShadowyOpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> Ptr<T> {
        Graph::add_with_3_args::<T, ShadowyOpIndex, NumericKind, FloatRepresentation, 1>(self, args, args_2, args_3)
    }
}

rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, FloatUnaryOpKind, FloatRepresentation, FloatUnaryOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: FloatUnaryOpKind, args_3: FloatRepresentation) -> Ptr<FloatUnaryOp> = Self::add_with_3_args::<FloatUnaryOp, ShadowyOpIndex, FloatUnaryOpKind, FloatRepresentation, 1>);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, CreateArgumentsType, i32, NewArgumentsElementsOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: CreateArgumentsType, args_3: i32) -> Ptr<NewArgumentsElementsOp> = Self::add_with_3_args::<NewArgumentsElementsOp, ShadowyOpIndex, CreateArgumentsType, i32, 1>);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, NewArrayOpKind, AllocationType, NewArrayOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: NewArrayOpKind, args_3: AllocationType) -> Ptr<NewArrayOp> = Self::add_with_3_args::<NewArrayOp, ShadowyOpIndex, NewArrayOpKind, AllocationType, 1>);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, ObjectIsOpKind, ObjectIsOpInputAssumptions, ObjectIsOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: ObjectIsOpKind, args_3: ObjectIsOpInputAssumptions) -> Ptr<ObjectIsOp> = Self::add_with_3_args::<ObjectIsOp, ShadowyOpIndex, ObjectIsOpKind, ObjectIsOpInputAssumptions, 1>);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, OverflowCheckedUnaryOpKind, WordRepresentation, OverflowCheckedUnaryOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: OverflowCheckedUnaryOpKind, args_3: WordRepresentation) -> Ptr<OverflowCheckedUnaryOp> = Self::add_with_3_args::<OverflowCheckedUnaryOp, ShadowyOpIndex, OverflowCheckedUnaryOpKind, WordRepresentation, 1>);
rt::forward!(Graph as AddWith2Args<i32, RegisterRepresentation, Ptr<i8>, ParameterOp, 0, ()>: add(&self, args: i32, args_2: RegisterRepresentation, args_3: Ptr<i8>) -> Ptr<ParameterOp> = Self::add_with_3_args::<ParameterOp, i32, RegisterRepresentation, Ptr<i8>, 0>);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, u16, RegisterRepresentation, ProjectionOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: u16, args_3: RegisterRepresentation) -> Ptr<ProjectionOp> = Self::add_with_3_args::<ProjectionOp, ShadowyOpIndex, u16, RegisterRepresentation, 1>);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, Simd128ExtractLaneOpKind, u8, Simd128ExtractLaneOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: Simd128ExtractLaneOpKind, args_3: u8) -> Ptr<Simd128ExtractLaneOp> = Self::add_with_3_args::<Simd128ExtractLaneOp, ShadowyOpIndex, Simd128ExtractLaneOpKind, u8, 1>);
rt::forward!(Graph as AddWith2Args<i32, i32, bool, StackSlotOp, 0, ()>: add(&self, args: i32, args_2: i32, args_3: bool) -> Ptr<StackSlotOp> = Self::add_with_3_args::<StackSlotOp, i32, i32, bool, 0>);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions, TruncateJSPrimitiveToUntaggedOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind, args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions) -> Ptr<TruncateJSPrimitiveToUntaggedOp> = Self::add_with_3_args::<TruncateJSPrimitiveToUntaggedOp, ShadowyOpIndex, TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions, 1>);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, Ptr<StructType>, ModuleTypeIndex, WasmAllocateStructOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: Ptr<StructType>, args_3: ModuleTypeIndex) -> Ptr<WasmAllocateStructOp> = Self::add_with_3_args::<WasmAllocateStructOp, ShadowyOpIndex, Ptr<StructType>, ModuleTypeIndex, 1>);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, WordUnaryOpKind, WordRepresentation, WordUnaryOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: WordUnaryOpKind, args_3: WordRepresentation) -> Ptr<WordUnaryOp> = Self::add_with_3_args::<WordUnaryOp, ShadowyOpIndex, WordUnaryOpKind, WordRepresentation, 1>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ArgumentsLengthOpKind, i32, ArgumentsLengthOp, 0>: add(&self, args: ArgumentsLengthOpKind, args_2: i32) -> Ptr<ArgumentsLengthOp> = Self::add_with_2_args::<ArgumentsLengthOp, ArgumentsLengthOpKind, i32, 0>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, ZoneCompactSet<MapRef>, AssumeMapOp, 0>: add(&self, args: ShadowyOpIndex, args_2: ZoneCompactSet<MapRef>) -> Ptr<AssumeMapOp> = Self::add_with_2_args::<AssumeMapOp, ShadowyOpIndex, ZoneCompactSet<MapRef>, 1>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, BigIntUnaryOpKind, BigIntUnaryOp, 0>: add(&self, args: ShadowyOpIndex, args_2: BigIntUnaryOpKind) -> Ptr<BigIntUnaryOp> = Self::add_with_2_args::<BigIntUnaryOp, ShadowyOpIndex, BigIntUnaryOpKind, 1>);

impl<T: Copy> AddArgumentsLengthOpKind<ShadowyOpIndex, ShadowyOpIndex, T, 0> for Graph
where
    OperationT<T>: MakeWith2Args<ShadowyOpIndex, ShadowyOpIndex, T> + Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex) -> Ptr<T> {
        Graph::add_with_2_args::<T, ShadowyOpIndex, ShadowyOpIndex, 2>(self, args, args_2)
    }
}

impl<T: Copy, U: Copy, const N: usize> AddArgumentsLengthOpKind<T, u32, U, N> for Graph
where
    OperationT<U>: MakeWith2Args<T, u32, U> + Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: T, args_2: u32) -> Ptr<U> { Graph::add_with_2_args::<U, T, u32, N>(self, args, args_2) }
}

rt::forward!(Graph as AddArgumentsLengthOpKind<ConstantOpKind, usize, ConstantOp, 0>: add(&self, args: ConstantOpKind, args_2: usize) -> Ptr<ConstantOp> = Self::add_with_2_args::<ConstantOp, ConstantOpKind, usize, 0>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ConstantOpKind, ExternalReference, ConstantOp, 0>: add(&self, args: ConstantOpKind, args_2: ExternalReference) -> Ptr<ConstantOp> = Self::add_with_2_args::<ConstantOp, ConstantOpKind, ExternalReference, 0>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ConstantOpKind, Float32, ConstantOp, 0>: add(&self, args: ConstantOpKind, args_2: Float32) -> Ptr<ConstantOp> = Self::add_with_2_args::<ConstantOp, ConstantOpKind, Float32, 0>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ConstantOpKind, Float64, ConstantOp, 0>: add(&self, args: ConstantOpKind, args_2: Float64) -> Ptr<ConstantOp> = Self::add_with_2_args::<ConstantOp, ConstantOpKind, Float64, 0>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ConstantOpKind, Handle_2<HeapObject>, ConstantOp, 0>: add(&self, args: ConstantOpKind, args_2: Handle_2<HeapObject>) -> Ptr<ConstantOp> = Self::add_with_2_args::<ConstantOp, ConstantOpKind, Handle_2<HeapObject>, 0>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ConstantOpKind, TaggedSmi, ConstantOp, 0>: add(&self, args: ConstantOpKind, args_2: TaggedSmi) -> Ptr<ConstantOp> = Self::add_with_2_args::<ConstantOp, ConstantOpKind, TaggedSmi, 0>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ConstantOpKind, ConstantOpStorage, ConstantOp, 0>: add(&self, args: ConstantOpKind, args_2: ConstantOpStorage) -> Ptr<ConstantOp> = Self::add_with_2_args::<ConstantOp, ConstantOpKind, ConstantOpStorage, 0>);

impl<T: Copy, U: Copy> AddArgumentsLengthOpKind<ShadowyOpIndex, Ptr<T>, U, 0> for Graph
where
    OperationT<U>: MakeWith2Args<ShadowyOpIndex, Ptr<T>, U> + Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: ShadowyOpIndex, args_2: Ptr<T>) -> Ptr<U> {
        Graph::add_with_2_args::<U, ShadowyOpIndex, Ptr<T>, 1>(self, args, args_2)
    }
}

rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, DoubleArrayMinMaxOpKind, DoubleArrayMinMaxOp, 0>: add(&self, args: ShadowyOpIndex, args_2: DoubleArrayMinMaxOpKind) -> Ptr<DoubleArrayMinMaxOp> = Self::add_with_2_args::<DoubleArrayMinMaxOp, ShadowyOpIndex, DoubleArrayMinMaxOpKind, 1>);

impl<T: Copy, U: Copy, const N: usize> AddArgumentsLengthOpKind<T, bool, U, N> for Graph
where
    OperationT<U>: MakeWith2Args<T, bool, U> + Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: T, args_2: bool) -> Ptr<U> {
        Graph::add_with_2_args::<U, T, bool, N>(self, args, args_2)
    }
}

impl<T: Copy> AddArgumentsLengthOpKind<ShadowyOpIndex, ValueType, T, 0> for Graph
where
    OperationT<T>: MakeWith2Args<ShadowyOpIndex, ValueType, T> + Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: ShadowyOpIndex, args_2: ValueType) -> Ptr<T> {
        Graph::add_with_2_args::<T, ShadowyOpIndex, ValueType, 1>(self, args, args_2)
    }
}

rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, RootIndex, IsRootConstantOp, 0>: add(&self, args: ShadowyOpIndex, args_2: RootIndex) -> Ptr<IsRootConstantOp> = Self::add_with_2_args::<IsRootConstantOp, ShadowyOpIndex, RootIndex, 1>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, ExternalPointerTag, LoadExternalPointerOp, 0>: add(&self, args: ShadowyOpIndex, args_2: ExternalPointerTag) -> Ptr<LoadExternalPointerOp> = Self::add_with_2_args::<LoadExternalPointerOp, ShadowyOpIndex, ExternalPointerTag, 1>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, CppHeapPointerTagRange, LoadExternalPointerOp, 0>: add(&self, args: ShadowyOpIndex, args_2: CppHeapPointerTagRange) -> Ptr<LoadExternalPointerOp> = Self::add_with_2_args::<LoadExternalPointerOp, ShadowyOpIndex, CppHeapPointerTagRange, 1>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, RegisterRepresentation, PendingLoopPhiOp, 0>: add(&self, args: ShadowyOpIndex, args_2: RegisterRepresentation) -> Ptr<PendingLoopPhiOp> = Self::add_with_2_args::<PendingLoopPhiOp, ShadowyOpIndex, RegisterRepresentation, 1>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, FeedbackSource, PrepareForLoopOp, 0>: add(&self, args: ShadowyOpIndex, args_2: FeedbackSource) -> Ptr<PrepareForLoopOp> = Self::add_with_2_args::<PrepareForLoopOp, ShadowyOpIndex, FeedbackSource, 1>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, ModuleTypeIndex, RttCanonOp, 0>: add(&self, args: ShadowyOpIndex, args_2: ModuleTypeIndex) -> Ptr<RttCanonOp> = Self::add_with_2_args::<RttCanonOp, ShadowyOpIndex, ModuleTypeIndex, 1>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, Simd128ReduceOpKind, Simd128ReduceOp, 0>: add(&self, args: ShadowyOpIndex, args_2: Simd128ReduceOpKind) -> Ptr<Simd128ReduceOp> = Self::add_with_2_args::<Simd128ReduceOp, ShadowyOpIndex, Simd128ReduceOpKind, 1>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, Simd128SplatOpKind, Simd128SplatOp, 0>: add(&self, args: ShadowyOpIndex, args_2: Simd128SplatOpKind) -> Ptr<Simd128SplatOp> = Self::add_with_2_args::<Simd128SplatOp, ShadowyOpIndex, Simd128SplatOpKind, 1>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, Simd128TestOpKind, Simd128TestOp, 0>: add(&self, args: ShadowyOpIndex, args_2: Simd128TestOpKind) -> Ptr<Simd128TestOp> = Self::add_with_2_args::<Simd128TestOp, ShadowyOpIndex, Simd128TestOpKind, 1>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, Simd128UnaryOpKind, Simd128UnaryOp, 0>: add(&self, args: ShadowyOpIndex, args_2: Simd128UnaryOpKind) -> Ptr<Simd128UnaryOp> = Self::add_with_2_args::<Simd128UnaryOp, ShadowyOpIndex, Simd128UnaryOpKind, 1>);

impl<T: Copy> AddArgumentsLengthOpKind<ShadowyOpIndex, u8, T, 0> for Graph
where
    OperationT<T>: MakeWith2Args<ShadowyOpIndex, u8, T> + Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: ShadowyOpIndex, args_2: u8) -> Ptr<T> {
        Graph::add_with_2_args::<T, ShadowyOpIndex, u8, 1>(self, args, args_2)
    }
}

rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, Simd256SplatOpKind, Simd256SplatOp, 0>: add(&self, args: ShadowyOpIndex, args_2: Simd256SplatOpKind) -> Ptr<Simd256SplatOp> = Self::add_with_2_args::<Simd256SplatOp, ShadowyOpIndex, Simd256SplatOpKind, 1>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, Simd256UnaryOpKind, Simd256UnaryOp, 0>: add(&self, args: ShadowyOpIndex, args_2: Simd256UnaryOpKind) -> Ptr<Simd256UnaryOp> = Self::add_with_2_args::<Simd256UnaryOp, ShadowyOpIndex, Simd256UnaryOpKind, 1>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, StackCheckKind, StackPointerGreaterThanOp, 0>: add(&self, args: ShadowyOpIndex, args_2: StackCheckKind) -> Ptr<StackPointerGreaterThanOp> = Self::add_with_2_args::<StackPointerGreaterThanOp, ShadowyOpIndex, StackCheckKind, 1>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, ElementsTransition, TransitionElementsKindOp, 0>: add(&self, args: ShadowyOpIndex, args_2: ElementsTransition) -> Ptr<TransitionElementsKindOp> = Self::add_with_2_args::<TransitionElementsKindOp, ShadowyOpIndex, ElementsTransition, 1>);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, ElementsKind, TypedArrayLengthOp, 0>: add(&self, args: ShadowyOpIndex, args_2: ElementsKind) -> Ptr<TypedArrayLengthOp> = Self::add_with_2_args::<TypedArrayLengthOp, ShadowyOpIndex, ElementsKind, 1>);
rt::forward!(Graph as AddWith7Args<ShadowyOpIndex, ShadowyOpIndex, OptionalOpIndex, AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder, ArrayAtomicRMWOp, ()>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: OptionalOpIndex, args_5: AtomicRMWOpBinOp, args_6: ValueType, args_7: SharedFlag, args_8: AtomicMemoryOrder) -> Ptr<ArrayAtomicRMWOp> = Self::add_array_atomic_rmw_op_optional_op_index);
rt::forward!(Graph as AddWith7Args<ShadowyOpIndex, ShadowyOpIndex, OptionalV<Any>, AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder, ArrayAtomicRMWOp, ()>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: OptionalV<Any>, args_5: AtomicRMWOpBinOp, args_6: ValueType, args_7: SharedFlag, args_8: AtomicMemoryOrder) -> Ptr<ArrayAtomicRMWOp> = Self::add_array_atomic_rmw_op_any);
rt::forward!(Graph as AddWith5Args<Ptr<ArrayType>, bool, optional_2<u8>, SharedFlag, ArrayGetOp, 0>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: Ptr<ArrayType>, args_4: bool, args_5: optional_2<u8>, args_6: SharedFlag) -> Ptr<ArrayGetOp> = Self::add_2::<ArrayGetOp, Ptr<ArrayType>, bool, optional_2<u8>, SharedFlag, 2>);
rt::forward!(Graph as AddWith5Args<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, CheckForMinusZeroMode, FeedbackSource, ConvertJSPrimitiveToUntaggedOrDeoptOp, 0>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, args_5: CheckForMinusZeroMode, args_6: FeedbackSource) -> Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOp> = Self::add_2::<ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, CheckForMinusZeroMode, FeedbackSource, 2>);

impl<T: Copy, U: Copy, V: Copy, const N: usize> AddWith5Args<ShadowyOpIndex, ShadowyOpIndex, T, U, V, N> for Graph
where
    OperationT<V>: MakeWith6Args<ShadowyOpIndex, ShadowyOpIndex, T, U, V> + Inputs,
{
    #[inline(always)]
    unsafe fn add(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: T,
        args_6: U,
    ) -> Ptr<V> {
        Graph::add_2::<V, ShadowyOpIndex, ShadowyOpIndex, T, U, N>(self, args, args_2, args_3, args_4, args_5, args_6)
    }
}

rt::forward!(Graph as AddWith5Args<ShadowyOpIndex, RegisterRepresentation, BranchHint, SelectOpImplementation, SelectOp, 0>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: RegisterRepresentation, args_5: BranchHint, args_6: SelectOpImplementation) -> Ptr<SelectOp> = Self::add_2::<SelectOp, ShadowyOpIndex, RegisterRepresentation, BranchHint, SelectOpImplementation, 3>);
rt::forward!(Graph as AddWith5Args<ShadowyOpIndex, TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>, TransitionAndStoreArrayElementOp, 0>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: TransitionAndStoreArrayElementOpKind, args_5: MaybeHandle<Map>, args_6: MaybeHandle<Map>) -> Ptr<TransitionAndStoreArrayElementOp> = Self::add_2::<TransitionAndStoreArrayElementOp, ShadowyOpIndex, TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>, 3>);
rt::forward!(Graph as AddWith3Args<OptionalOpIndex, CheckForNull, SharedFlag, ArrayLengthOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: CheckForNull, args_4: SharedFlag) -> Ptr<ArrayLengthOp> = Self::add_optional_op_index::<ArrayLengthOp, CheckForNull, SharedFlag, Union<WasmArray, WasmNull>>);

impl<T: Copy, U: Copy, V: Copy> AddWith3Args<OptionalOpIndex, T, TrapId, U, 0, V> for Graph
where
    U: MakeWithObject<V, EagerFrameState, T, TrapId>,
    OperationT<U>: Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: T, args_4: TrapId) -> Ptr<U> {
        Graph::add_optional_op_index::<U, T, TrapId, V>(self, args, args_2, args_3, args_4)
    }
}

impl<T: Copy, Args2: Copy, Args3: Copy, Op: Copy, U: Copy> AddWith3Args<OptionalV<T>, Args2, Args3, Op, 0, U> for Graph
where
    Op: MakeWithObject<U, T, Args2, Args3>,
    OperationT<Op>: Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: ShadowyOpIndex, args_2: OptionalV<T>, args_3: Args2, args_4: Args3) -> Ptr<Op> {
        Graph::add_optional_v_3::<Op, Args2, Args3, T, U>(self, args, args_2, args_3, args_4)
    }
}

rt::forward!(Graph as AddWith7Args<ShadowyOpIndex, ShadowyOpIndex, ValueType, SharedFlag, optional_2<u8>, WriteBarrierKind, ArraySetOpKind, ArraySetOp, ()>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: ValueType, args_5: SharedFlag, args_6: optional_2<u8>, args_7: WriteBarrierKind, args_8: ArraySetOpKind) -> Ptr<ArraySetOp> = Self::add_shadowy_op_index::<ArraySetOp, ValueType, SharedFlag, optional_2<u8>, WriteBarrierKind, ArraySetOpKind>);
rt::forward!(Graph as AddWith7Args<ShadowyOpIndex, ShadowyOpIndex, Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32, Simd128LaneMemoryOp, ()>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: Simd128LaneMemoryOpMode, args_5: LoadOpKind, args_6: LaneKind, args_7: u8, args_8: i32) -> Ptr<Simd128LaneMemoryOp> = Self::add_shadowy_op_index::<Simd128LaneMemoryOp, Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>);
rt::forward!(Graph as AddWith8Args<ShadowyOpIndex, OptionalOpIndex, AtomicRMWOpBinOp, RegisterRepresentation, MemoryRepresentation, MemoryAccessKind, RegisterRepresentation, AtomicRMWOp>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: OptionalOpIndex, args_5: AtomicRMWOpBinOp, args_6: RegisterRepresentation, args_7: MemoryRepresentation, args_8: MemoryAccessKind, args_9: RegisterRepresentation) -> Ptr<AtomicRMWOp> = Self::add_atomic_rmw_op_optional_op_index);
rt::forward!(Graph as AddWith8Args<ShadowyOpIndex, ShadowyOpIndex, AtomicRMWOpBinOp, RegisterRepresentation, MemoryRepresentation, MemoryAccessKind, RegisterRepresentation, AtomicRMWOp>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: ShadowyOpIndex, args_5: AtomicRMWOpBinOp, args_6: RegisterRepresentation, args_7: MemoryRepresentation, args_8: MemoryAccessKind, args_9: RegisterRepresentation) -> Ptr<AtomicRMWOp> = Self::add_atomic_rmw_op_shadowy_op_index);
rt::forward!(Graph as AddWith7Args<OptionalOpIndex, OptionalOpIndex, OptionalOpIndex, OptionalOpIndex, OptionalOpIndex, AtomicWord32PairOpKind, i32, AtomicWord32PairOp, ()>: add(&self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: OptionalOpIndex, args_4: OptionalOpIndex, args_5: OptionalOpIndex, args_6: OptionalOpIndex, args_7: AtomicWord32PairOpKind, args_8: i32) -> Ptr<AtomicWord32PairOp> = Self::add_atomic_word32_pair_op);

impl<T: Copy, Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy, Args6: Copy, Args7: Copy, Op: Copy, U: Copy>
    AddWith7Args<OptionalV<T>, Args2, Args3, Args4, Args5, Args6, Args7, Op, U> for Graph
where
    Op: MakeWithBase<U, T, Args2, Args3, Args4, Args5, Args6, Args7>,
    OperationT<Op>: Inputs,
{
    #[inline(always)]
    unsafe fn add(
        &self,
        args: ShadowyOpIndex,
        args_2: OptionalV<T>,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
        args_8: Args7,
    ) -> Ptr<Op> {
        Graph::add_optional_v::<Op, Args2, Args3, Args4, Args5, Args6, Args7, T, U>(
            self, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, const N: usize> AddWith3Args<ShadowyOpIndex, T, U, V, N, ()> for Graph
where
    OperationT<V>: MakeWith4Args<ShadowyOpIndex, T, U, V> + Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: T, args_4: U) -> Ptr<V> {
        Graph::add_4::<V, ShadowyOpIndex, T, U, N>(self, args, args_2, args_3, args_4)
    }
}

impl<T: Copy, U: Copy> AddWith3Args<Ptr<Block>, Ptr<Block>, T, U, 0, ()> for Graph
where
    OperationT<U>: MakeWith4Args<Ptr<Block>, Ptr<Block>, T, U> + Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: ShadowyOpIndex, args_2: Ptr<Block>, args_3: Ptr<Block>, args_4: T) -> Ptr<U> {
        Graph::add_4::<U, Ptr<Block>, Ptr<Block>, T, 1>(self, args, args_2, args_3, args_4)
    }
}

impl<T: Copy, U: Copy, V: Copy> AddWith3Args<RegisterRepresentation, T, U, V, 0, ()> for Graph
where
    OperationT<V>: MakeWith4Args<RegisterRepresentation, T, U, V> + Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: ShadowyOpIndex, args_2: RegisterRepresentation, args_3: T, args_4: U) -> Ptr<V> {
        Graph::add_4::<V, RegisterRepresentation, T, U, 1>(self, args, args_2, args_3, args_4)
    }
}

impl AddWith3Args<bool, Ptr<Vector<RegisterRepresentation>>, OpEffects, DidntThrowOp, 0, ()> for Graph {
    #[inline(always)]
    unsafe fn add(
        &self,
        args: ShadowyOpIndex,
        args_2: bool,
        args_3: Ptr<Vector<RegisterRepresentation>>,
        args_4: OpEffects,
    ) -> Ptr<DidntThrowOp> {
        Graph::add_4::<DidntThrowOp, bool, Ptr<Vector<RegisterRepresentation>>, OpEffects, 1>(
            self, args, args_2, args_3, args_4,
        )
    }
}

rt::forward!(Graph as AddWith3Args<Vector<SwitchOpCase>, Ptr<Block>, BranchHint, SwitchOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: Vector<SwitchOpCase>, args_3: Ptr<Block>, args_4: BranchHint) -> Ptr<SwitchOp> = Self::add_4::<SwitchOp, Vector<SwitchOpCase>, Ptr<Block>, BranchHint, 1>);
rt::forward!(Graph as AddWith3Args<TryChangeOpKind, FloatRepresentation, WordRepresentation, TryChangeOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: TryChangeOpKind, args_3: FloatRepresentation, args_4: WordRepresentation) -> Ptr<TryChangeOp> = Self::add_4::<TryChangeOp, TryChangeOpKind, FloatRepresentation, WordRepresentation, 1>);
rt::forward!(Graph as AddWith4Args<OptionalV<LazyFrameState>, ShadowyOpIndexVectorWrapper, Ptr<TSCallDescriptor>, OpEffects, CallOp, 0>: add(&self, args: ShadowyOpIndex, args_2: OptionalV<LazyFrameState>, args_3: ShadowyOpIndexVectorWrapper, args_4: Ptr<TSCallDescriptor>, args_5: OpEffects) -> Ptr<CallOp> = Self::add_call_op);

impl<T: Copy, U: Copy> AddWith4Args<ChangeOpKind, ChangeOpAssumption, T, U, ChangeOp, 0> for Graph
where
    OperationT<ChangeOp>: MakeWith5Args<ChangeOpKind, ChangeOpAssumption, T, U, ChangeOp>,
{
    #[inline(always)]
    unsafe fn add(
        &self,
        args: ShadowyOpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: T,
        args_5: U,
    ) -> Ptr<ChangeOp> {
        Graph::add_shadowy_op_index_2::<ChangeOp, ChangeOpKind, ChangeOpAssumption, T, U, 1>(
            self, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize> AddWith4Args<ShadowyOpIndex, T, U, V, W, N> for Graph
where
    OperationT<W>: MakeWith5Args<ShadowyOpIndex, T, U, V, W> + Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: T, args_4: U, args_5: V) -> Ptr<W> {
        Graph::add_shadowy_op_index_2::<W, ShadowyOpIndex, T, U, V, N>(self, args, args_2, args_3, args_4, args_5)
    }
}

rt::forward!(Graph as AddWith4Args<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, RegisterRepresentation, ConvertUntaggedToJSPrimitiveOpInputInterpretation, CheckForMinusZeroMode, ConvertUntaggedToJSPrimitiveOp, 0>: add(&self, args: ShadowyOpIndex, args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, args_3: RegisterRepresentation, args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation, args_5: CheckForMinusZeroMode) -> Ptr<ConvertUntaggedToJSPrimitiveOp> = Self::add_shadowy_op_index_2::<ConvertUntaggedToJSPrimitiveOp, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, RegisterRepresentation, ConvertUntaggedToJSPrimitiveOpInputInterpretation, CheckForMinusZeroMode, 1>);

impl<Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy, Args6: Copy, Op: Copy, const N: usize>
    AddWith6Args<ShadowyOpIndex, Args2, Args3, Args4, Args5, Args6, Op, N> for Graph
where
    OperationT<Op>: MakeWith7Args<Args2, Args3, Args4, Args5, Args6, Op> + Inputs,
{
    #[inline(always)]
    unsafe fn add(
        &self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
    ) -> Ptr<Op> {
        Graph::add_3::<Op, Args2, Args3, Args4, Args5, Args6, N>(
            self, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

rt::forward!(Graph as AddWith5Args<OptionalOpIndex, ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource, CheckMapsOp, 0>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: OptionalOpIndex, args_4: ZoneCompactSet<MapRef>, args_5: CheckMapsFlags, args_6: FeedbackSource) -> Ptr<CheckMapsOp> = Self::add_check_maps_op_optional_op_index);
rt::forward!(Graph as AddWith5Args<OptionalV<Map>, ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource, CheckMapsOp, 0>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: OptionalV<Map>, args_4: ZoneCompactSet<MapRef>, args_5: CheckMapsFlags, args_6: FeedbackSource) -> Ptr<CheckMapsOp> = Self::add_check_maps_op_map);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, OptionalOpIndex, ZoneCompactSet<MapRef>, CompareMapsOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: ZoneCompactSet<MapRef>) -> Ptr<CompareMapsOp> = Self::add_optional_op_index_2::<CompareMapsOp, ZoneCompactSet<MapRef>, HeapObject, Map>);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, OptionalOpIndex, JSStackCheckOpKind, JSStackCheckOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: JSStackCheckOpKind) -> Ptr<JSStackCheckOp> = Self::add_optional_op_index_2::<JSStackCheckOp, JSStackCheckOpKind, Context, LazyFrameState>);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, OptionalOpIndex, WasmTypeCheckConfig, WasmTypeCheckOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: WasmTypeCheckConfig) -> Ptr<WasmTypeCheckOp> = Self::add_optional_op_index_2::<WasmTypeCheckOp, WasmTypeCheckConfig, Object, Map>);

impl<T: Copy, Args2: Copy, Op: Copy, U: Copy> AddWith2Args<ShadowyOpIndex, OptionalV<T>, Args2, Op, 0, U> for Graph
where
    Op: Make<U, T, Args2>,
    OperationT<Op>: Inputs,
{
    #[inline(always)]
    unsafe fn add(&self, args: ShadowyOpIndex, args_2: OptionalV<T>, args_3: Args2) -> Ptr<Op> {
        Graph::add_optional_v_2::<Op, Args2, T, U>(self, args, args_2, args_3)
    }
}

rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, OptionalOpIndex, RegisterRepresentation, DebugPrintOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: RegisterRepresentation) -> Ptr<DebugPrintOp> = Self::add_debug_print_op);
rt::forward!(Graph as AddWith5Args<ShadowyOpIndex, ShadowyOpIndexVectorWrapper, Ptr<FastApiCallParameters>, Vector<RegisterRepresentation>, FastApiCallOp, 0>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: ShadowyOpIndexVectorWrapper, args_5: Ptr<FastApiCallParameters>, args_6: Vector<RegisterRepresentation>) -> Ptr<FastApiCallOp> = Self::add_fast_api_call_op);
rt::forward!(Graph as AddWith2Args<Vector<OpIndex>, bool, Ptr<FrameStateData>, FrameStateOp, 0, ()>: add(&self, args: Vector<OpIndex>, args_2: bool, args_3: Ptr<FrameStateData>) -> Ptr<FrameStateOp> = Self::add_frame_state_op_op_index);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndexVectorWrapper, bool, Ptr<FrameStateData>, FrameStateOp, 0, ()>: add(&self, args: ShadowyOpIndexVectorWrapper, args_2: bool, args_3: Ptr<FrameStateData>) -> Ptr<FrameStateOp> = Self::add_frame_state_op_shadowy_op_index_vector_wrapper);
rt::forward!(Graph as AddWith8Args<ShadowyOpIndex, ShadowyOpIndex, usize, NameRef, FeedbackSource, bool, LazyDeoptOnThrow, LoadDictionaryFieldOp>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: ShadowyOpIndex, args_5: usize, args_6: NameRef, args_7: FeedbackSource, args_8: bool, args_9: LazyDeoptOnThrow) -> Ptr<LoadDictionaryFieldOp> = Self::add_load_dictionary_field_op);
rt::forward!(Graph as AddWith6Args<OptionalOpIndex, LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8, LoadOp, 0>: add(&self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: LoadOpKind, args_4: MemoryRepresentation, args_5: RegisterRepresentation, args_6: i32, args_7: u8) -> Ptr<LoadOp> = Self::add_load_op);
rt::forward!(Graph as Add<Vector<OpIndex>, MakeTupleOp>: add(&self, args: Vector<OpIndex>) -> Ptr<MakeTupleOp> = Self::add_make_tuple_op_op_index);
rt::forward!(Graph as Add<ShadowyOpIndexVectorWrapper, MakeTupleOp>: add(&self, args: ShadowyOpIndexVectorWrapper) -> Ptr<MakeTupleOp> = Self::add_make_tuple_op_shadowy_op_index_vector_wrapper);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndexVectorWrapper, RegisterRepresentation, PhiOp, 0>: add(&self, args: ShadowyOpIndexVectorWrapper, args_2: RegisterRepresentation) -> Ptr<PhiOp> = Self::add_phi_op);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, Vector<OpIndex>, ReturnOp, 0>: add(&self, args: ShadowyOpIndex, args_2: Vector<OpIndex>) -> Ptr<ReturnOp> = Self::add_return_op_op_index);
rt::forward!(Graph as AddArgumentsLengthOpKind<ShadowyOpIndex, ShadowyOpIndexVectorWrapper, ReturnOp, 0>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndexVectorWrapper) -> Ptr<ReturnOp> = Self::add_return_op_shadowy_op_index_vector_wrapper);
rt::forward!(Graph as AddWith8Args<OptionalOpIndex, AtomicRMWOpBinOp, Ptr<StructType>, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder, StructAtomicRMWOp>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: OptionalOpIndex, args_4: AtomicRMWOpBinOp, args_5: Ptr<StructType>, args_6: ModuleTypeIndex, args_7: i32, args_8: CheckForNull, args_9: AtomicMemoryOrder) -> Ptr<StructAtomicRMWOp> = Self::add_struct_atomic_rmw_op_optional_op_index);
rt::forward!(Graph as AddWith8Args<OptionalV<Any>, AtomicRMWOpBinOp, Ptr<StructType>, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder, StructAtomicRMWOp>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: OptionalV<Any>, args_4: AtomicRMWOpBinOp, args_5: Ptr<StructType>, args_6: ModuleTypeIndex, args_7: i32, args_8: CheckForNull, args_9: AtomicMemoryOrder) -> Ptr<StructAtomicRMWOp> = Self::add_struct_atomic_rmw_op_any);
rt::forward!(Graph as AddWith7Args<OptionalOpIndex, Ptr<StructType>, ModuleTypeIndex, i32, bool, CheckForNull, optional_2<u8>, StructGetOp, ()>: add(&self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: Ptr<StructType>, args_4: ModuleTypeIndex, args_5: i32, args_6: bool, args_7: CheckForNull, args_8: optional_2<u8>) -> Ptr<StructGetOp> = Self::add_struct_get_op);
rt::forward!(Graph as AddWith9Args<OptionalOpIndex>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: OptionalOpIndex, args_4: Ptr<StructType>, args_5: ModuleTypeIndex, args_6: i32, args_7: CheckForNull, args_8: optional_2<u8>, args_9: WriteBarrierKind, args_10: StructSetOpKind) -> Ptr<StructSetOp> = Self::add_struct_set_op_optional_op_index);
rt::forward!(Graph as AddWith9Args<OptionalV<EagerFrameState>>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: OptionalV<EagerFrameState>, args_4: Ptr<StructType>, args_5: ModuleTypeIndex, args_6: i32, args_7: CheckForNull, args_8: optional_2<u8>, args_9: WriteBarrierKind, args_10: StructSetOpKind) -> Ptr<StructSetOp> = Self::add_struct_set_op_eager_frame_state);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, Vector<OpIndex>, Ptr<TSCallDescriptor>, TailCallOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: Vector<OpIndex>, args_3: Ptr<TSCallDescriptor>) -> Ptr<TailCallOp> = Self::add_tail_call_op_op_index);
rt::forward!(Graph as AddWith2Args<ShadowyOpIndex, ShadowyOpIndexVectorWrapper, Ptr<TSCallDescriptor>, TailCallOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: ShadowyOpIndexVectorWrapper, args_3: Ptr<TSCallDescriptor>) -> Ptr<TailCallOp> = Self::add_tail_call_op_shadowy_op_index_vector_wrapper);
rt::forward!(Graph as AddArgumentsLengthOpKind<OptionalOpIndex, TrapId, WasmTrapOp, 0>: add(&self, args: OptionalOpIndex, args_2: TrapId) -> Ptr<WasmTrapOp> = Self::add_wasm_trap_op_optional_op_index);
rt::forward!(Graph as AddArgumentsLengthOpKind<OptionalV<EagerFrameState>, TrapId, WasmTrapOp, 0>: add(&self, args: OptionalV<EagerFrameState>, args_2: TrapId) -> Ptr<WasmTrapOp> = Self::add_wasm_trap_op_eager_frame_state);
rt::forward!(Graph as AddWith3Args<OptionalOpIndex, OptionalOpIndex, WasmTypeCheckConfig, WasmTypeCastOp, 0, ()>: add(&self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: OptionalOpIndex, args_4: WasmTypeCheckConfig) -> Ptr<WasmTypeCastOp> = Self::add_wasm_type_cast_op);

pub trait Inputs: Sized {
    unsafe fn inputs(&self) -> Vector<OpIndex>;
}

#[inline(always)]
pub unsafe fn allocate_op_storage(graph: Ptr<Graph>, slot_count: usize) -> Ptr<usize> { graph.allocate(slot_count) }

impl Block {
    #[inline(always)]
    // DCHECK_EQ(graph_generation, graph.generation());
    // DCHECK(begin.valid());
    // DCHECK(end.valid());
    pub unsafe fn first_operation(&self, graph: Ptr<Graph>) -> Ptr<Operation> { graph.get(self.begin) }

    #[inline(always)]
    // DCHECK_EQ(graph_generation, graph.generation());
    pub unsafe fn last_operation(&self, graph: Ptr<Graph>) -> Ptr<Operation> {
        graph.get(graph.previous_index(self.end()))
    }

    #[inline(always)]
    // DCHECK_EQ(graph_generation, graph.generation());
    pub unsafe fn last_operation_mut(&self, graph: Ptr<Graph>) -> Ptr<Operation> {
        graph.get_mut(graph.previous_index(self.end()))
    }

    #[inline(always)]
    pub unsafe fn has_phis(&self, graph: Ptr<Graph>) -> bool {
        // TODO(dmercadier): consider re-introducing the invariant that Phis are
        // always at the begining of a block to speed up such functions. Currently,
        // in practice, Phis do not appear after the first non-FrameState non-Constant
        // operation, but this is not enforced.
        // DCHECK_EQ(graph_generation, graph.generation());
        let range = graph.operations(self.p());
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let op = begin.deref_const();
            if op.is::<{ OperationT::<PhiOp>::OPCODE as u8 }>() {
                return true;
            }
            begin.inc();
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintAsBlockHeader {
    pub block: Ptr<Block>,
    pub block_id: BlockIndex,
    pub has_profile: bool,
}

impl PrintAsBlockHeader {
    #[inline]
    pub unsafe fn new(block: Ptr<Block>, has_profile: bool) -> Self {
        Self { block, block_id: block.index(), has_profile }
    }
}

impl Block {
    /// Computes the dominators of the this block, assuming that the dominators of
    /// its predecessors are already computed. Returns the depth of the current
    /// block in the dominator tree.
    #[inline]
    pub unsafe fn compute_dominator(&self) -> u32 {
        if self.last_predecessor().is_null() {
            // If the block has no predecessors, then it's the start block. We create a
            // jmp edge to itself, so that the set_dominator algorithm does not need a
            // special case for when the start block is reached.
            self.set_as_dominator_root();
        } else {
            // If the block has one or more predecessors, the dominator is the lowest
            // common ancestor (LCA) of all of the predecessors.

            // Note that for BranchTarget, there is a single predecessor. This doesn't
            // change the logic: the loop won't be entered, and the first (and only)
            // predecessor is set as the dominator.
            // Similarly, since we compute dominators on the fly, when we reach a
            // LoopHeader, we haven't visited its body yet, and it should only have one
            // predecessor (the backedge is not here yet), which is its dominator.
            rt::dcheck!(!matches!(self.kind, BlockKind::LoopHeader) || self.predecessor_count() == 1);
            let mut dominator = self.last_predecessor();
            let mut pred = dominator.neighboring_predecessor();
            while !pred.is_null() {
                dominator = dominator.get_common_dominator(pred.cast());
                pred = pred.neighboring_predecessor();
            }
            self.set_dominator(dominator);
        }
        // DCHECK_NE(jmp, nullptr);
        // DCHECK_IMPLIES(nxt == nullptr, last_predecessor() == nullptr);
        // DCHECK_IMPLIES(len == 0, last_predecessor() == nullptr);
        self.depth() as u32
    }

    /// print_dominator_tree prints the dominator tree in a format that looks like:
    ///
    ///    0
    ///    ╠ 1
    ///    ╠ 2
    ///    ╠ 3
    ///    ║ ╠ 4
    ///    ║ ║ ╠ 5
    ///    ║ ║ ╚ 6
    ///    ║ ╚ 7
    ///    ║   ╠ 8
    ///    ║   ╚ 16
    ///    ╚ 17
    ///
    /// Where the numbers are the IDs of the Blocks.
    /// Doing so is mostly straight forward, with the subtelty that we need to know
    /// where to put "║" symbols (eg, in from of "╠ 5" above). The logic to do this
    /// is basically: "if the current node is not the last of its siblings, then,
    /// when going down to print its content, we add a "║" in front of each of its
    /// children; otherwise (current node is the last of its siblings), we add a
    /// blank space " " in front of its children". We maintain this information
    /// using a stack (implemented with a std::vector).
    pub unsafe fn print_dominator_tree(&self, tree_symbols: Ptr<vector<Ptr<i8>, allocator<Ptr<i8>>>>, has_next: bool) {
        // Printing the current node.
        if tree_symbols.empty() {
            // This node is the root of the tree.
            printf(c"B%d\n".p(), rt::va!(self.index().id()));
            tree_symbols.push_back_move(Ptr::new(rt::EMPTY.as_ptr()));
        } else {
            // This node is not the root of the tree; we start by printing the
            // connectors of the previous levels.
            for s in rt::values(tree_symbols.begin_mut().__i, tree_symbols.end_mut().__i) {
                printf(c"%s".p(), rt::va!(s));
            }
            // Then, we print the node id, preceeded by a ╠ or ╚ connector.
            let tree_connector_symbol =
                (if has_next { c"╠".p().cast::<[i8; 4]>() } else { c"╚".p().cast::<[i8; 4]>() }).cast::<i8>();
            printf(c"%s B%d\n".p(), rt::va!(tree_connector_symbol, self.index().id()));
            // And we add to the stack a connector to continue this path (if needed)
            // while printing the current node's children.
            let tree_cont_symbol: Ptr<i8> = if has_next { c"║ ".p() } else { c"  ".p() };
            tree_symbols.push_back_copy(tree_cont_symbol);
        }
        // Recursively printing the children of this node.
        rt::object!(SmallVector<Ptr<Self>, 8>, mut children = self.children());
        for child in rt::values(children.begin_mut(), children.end_mut()) {
            child.print_dominator_tree(
                Ptr::to(&mut rt::scoped(vector::new_copy(tree_symbols)).0),
                child != *children.back_mut(),
            );
        }
        // Removing from the stack the "║" or " " corresponding to this node.
        tree_symbols.pop_back();
    }
}

pub unsafe fn print_print_as_block_header(os: Ptr<ostream>, block_header: PrintAsBlockHeader) -> Ptr<ostream> {
    let block = block_header.block;
    print_block_index(print_str(print_block_kind(os, Ptr::to(&mut block.kind())), c" ".p()), block_header.block_id);
    if block_header.has_profile {
        print_str(os, c" PGO Execution Count:".p()).shl_usize(block.pgo_execution_count());
    }
    if {
        rt::object!(SmallVector<Ptr<Block>, 8>, t = block.predecessors());
        !t.empty()
    } {
        print_str(os, c" <- ".p());
        let mut first = true;
        rt::object!(SmallVector<Ptr<Block>, 8>, mut range = block.predecessors());
        for at_1 in rt::each(range.begin_mut(), range.end_mut()) {
            let pred = *at_1;
            if !first {
                print_str(os, c", ".p());
            }
            print_block_index(os, pred.index());
            first = false;
        }
    }
    os
}

pub unsafe fn print_graph(os: Ptr<ostream>, graph: Ptr<Graph>) -> Ptr<ostream> {
    let range = graph.blocks();
    let begin = range.begin_2();
    let end = range.end_2();
    while !begin.eq(end) {
        let block = begin.deref();
        print_str(
            print_print_as_block_header(print_str(os, c"\n".p()), PrintAsBlockHeader::new(block, graph.has_profile())),
            c"\n".p(),
        );
        let range_2 = graph.operations(block);
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            let op = begin_2.deref_const();
            print_str(
                print_operation(print_str(print___iom_t6(os, setw(5)).shl_u32(graph.index(op).id()), c": ".p()), op),
                c"\n".p(),
            );
            begin_2.inc();
        }
        begin.inc();
    }
    os
}

pub unsafe fn print_block_kind(os: Ptr<ostream>, kind: Ptr<BlockKind>) -> Ptr<ostream> {
    match *kind {
        BlockKind::LoopHeader => print_str(os, c"LOOP".p()),
        BlockKind::Merge => print_str(os, c"MERGE".p()),
        BlockKind::BranchTarget => print_str(os, c"BLOCK".p()),
    }
}
