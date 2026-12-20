// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/graph.cc, src/compiler/turboshaft/graph.h

use crate::experimental::redline::core_::tunable::Call;
use crate::include::v8_internal::{ExternalPointerTag, TagRange};
use crate::lib::algorithm::{copy, reverse, upper_bound_with_comp};
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::iterator::prev;
use crate::lib::new::launder;
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::utility::{swap_ref, swap_ref_6};
use crate::lib::vector::VectorStrAllocator;
use crate::opaque::{LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::flags::Flags;
use crate::src::base::iterator::{Dec, DerefPtrIterator, iterator_range};
use crate::src::base::logging::check_lt_3;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector, vector_of_initializer_list};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint, CreateArgumentsType, ExternalArrayType};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{MapRef, NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::simplified_operator::{CheckMapsFlag, ElementsTransition, GrowFastElementsMode};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::index::{
    Any, BlockIndex, EagerFrameState, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV, SLOTS_PER_ID,
    ShadowyOpIndex, ShadowyOpIndexVectorWrapper, WordWithBits,
};
use crate::src::compiler::turboshaft::loop_unrolling_reducer::LoopUnrollingAnalyzer;
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArgumentsLengthOpKind, ArrayAtomicRMWOp,
    ArrayGetOp, ArrayLengthOp, ArraySetOp, ArraySetOpKind, AssertNotNullOp, AssumeMapOp, AtomicRMWOp, AtomicRMWOpBinOp,
    AtomicWord32PairOp, AtomicWord32PairOpKind, BigIntComparisonOp, BigIntComparisonOpKind, BigIntUnaryOp,
    BigIntUnaryOpKind, CallOp, ChangeOp, ChangeOpAssumption, ChangeOpKind, CheckHomomorphicOp, CheckMapsOp,
    CheckTurboshaftTypeOfOp, CheckedClosureOp, CompareMapsOp, ComparisonOp, ComparisonOpKind, ConstantOp,
    ConstantOpKind, ConstantOpStorage, Construct, Construct_10, Construct_16, Construct_20, Construct_21, Construct_4,
    Construct_5, Construct_6, Construct_9, ConvertJSPrimitiveToUntaggedOp,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOp, ConvertOpKind, ConvertUntaggedToJSPrimitiveOp,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, DeadOp,
    DebugPrintOp, DeoptimizeIfOp, DidntThrowOp, DoubleArrayMinMaxOp, DoubleArrayMinMaxOpKind, ExternConvertAnyOp,
    FastApiCallOp, FastApiCallParameters, FindOrderedHashEntryOp, FindOrderedHashEntryOpKind, FixedArityOperationT,
    FloatBinopOp, FloatBinopOpKind, FrameConstantOp, FrameConstantOpKind, FrameStateOp, GenericBinopOp,
    GenericBinopOpKind, GotoOp, InputCount, InputCount_2, InputCount_3, InputCount_4, InputCount_5, InputCount_6,
    IsRootConstantOp, JSStackCheckOp, JSStackCheckOpKind, LaneKind, LoadDictionaryFieldOp, LoadExternalPointerOp,
    LoadMessageOp, LoadOp, LoadOpKind, Make, MakeTupleOp, Make_2, Make_3, Make_4, Make_5, Make_7, Make_8, Make_9,
    MaybeGrowFastElementsOp, MemoryBarrierOp, NewArgumentsElementsOp, NewArrayOp, NewArrayOpKind, NullOp, ObjectIsOp,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, Operation, OperationT, OsrValueOp, OverflowCheckedBinopOp,
    OverflowCheckedBinopOpKind, ParameterOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProjectionOp, RetainOp,
    ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp, SameValueOp, SameValueOpMode, SaturatedUint8, SelectOp,
    SelectOpImplementation, SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, ShiftOpKind,
    Simd128BinopOp, Simd128BinopOpKind, Simd128ConstantOp, Simd128ExtractLaneOp, Simd128ExtractLaneOpKind,
    Simd128LaneMemoryOp, Simd128LaneMemoryOpMode, Simd128LoadPairDeinterleaveOp, Simd128LoadPairDeinterleaveOpKind,
    Simd128MoveLaneOp, Simd128ReduceOp, Simd128ReduceOpKind, Simd128ReplaceLaneOp, Simd128ReplaceLaneOpKind,
    Simd128ShiftOp, Simd128ShiftOpKind, Simd128ShuffleOp, Simd128ShuffleOpKind, Simd128SplatOp, Simd128SplatOpKind,
    Simd128TestOp, Simd128TestOpKind, Simd128UnaryOp, Simd128UnaryOpKind, Simd256BinopOp, Simd256BinopOpKind,
    Simd256ConstantOp, Simd256ShiftOp, Simd256ShiftOpKind, Simd256ShufpsOp, Simd256SplatOp, Simd256SplatOpKind,
    Simd256UnaryOp, Simd256UnaryOpKind, Simd256UnpackOp, Simd256UnpackOpKind, StackPointerGreaterThanOp, StackSlotOp,
    StoreOp, StringAsWtf16Op, StringAtOp, StringAtOpKind, StringComparisonOp, StringComparisonOpKind, StringLengthOp,
    StringLocaleCompareIntlOp, StringPrepareForGetCodeUnitOp, StructAtomicRMWOp, StructGetOp, StructSetOp,
    StructSetOpKind, TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOpKind, TailCallOp,
    TransitionAndStoreArrayElementOp, TransitionAndStoreArrayElementOpKind, TransitionElementsKindOp, TrapIfOp,
    TruncateJSPrimitiveToUntaggedOp, TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOpKind,
    TypedArrayLengthOp, WasmAllocateStructOp, WasmIncCoverageCounterOp, WasmStackCheckOp, WasmTrapOp, WasmTypeCastOp,
    WasmTypeCheckOp, Word32PairBinopOp, Word32PairBinopOpKind, Word64AddSub128BinopOp, Word64AddSub128BinopOpKind,
    Word64MulWideOp, Word64MulWideOpKind, WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOpKind, WordBinopOp,
    WordBinopOpKind, print_block_index, print_operation,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{GrowingOpIndexSidetable, GrowingSidetable};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::print_f;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashSetU32, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetU32ZoneAllocator;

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
    pub zone: *mut Zone,
    pub begin: *mut usize,
    pub end: *mut usize,
    pub end_cap: *mut usize,
    pub operation_sizes: *mut u16,
}

/// A `ReplaceScope` is to overwrite an existing operation.
/// It moves the end-pointer temporarily so that the next emitted operation
/// overwrites an old one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplaceScope {
    pub buffer: *mut OperationBuffer,
    pub replaced: OpIndex,
    pub old_end: *mut usize,
    pub old_slot_count: u16,
}

impl ReplaceScope {
    #[inline]
    pub unsafe fn new(buffer: *mut OperationBuffer, replaced: OpIndex) -> Self {
        let this = Self {
            buffer,
            replaced,
            old_end: (*buffer).end,
            old_slot_count: OperationBuffer::slot_count(buffer, replaced),
        };
        (*this.buffer).end = OperationBuffer::get(this.buffer, replaced);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).buffer).end = (*this).old_end;
        // Preserve the original operation size in case it has become smaller.
        *(*(*this).buffer).operation_sizes.offset((*this).replaced.id() as isize) = (*this).old_slot_count;
        *(*(*this).buffer).operation_sizes.offset(
            OpIndex::with_offset(
                (*this)
                    .replaced
                    .offset()
                    .wrapping_add(((*this).old_slot_count as u32).wrapping_mul(size_of::<usize>() as u32)),
            )
            .id()
            .wrapping_sub(1) as isize,
        ) = (*this).old_slot_count;
    }
}

impl rt::Destroy for ReplaceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReplaceScope) { ReplaceScope::destroy(this) }
}

impl OperationBuffer {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, initial_capacity: usize) -> Self {
        let mut this = Self {
            zone,
            begin: std::ptr::null_mut::<usize>(),
            end: std::ptr::null_mut::<usize>(),
            end_cap: std::ptr::null_mut::<usize>(),
            operation_sizes: std::ptr::null_mut::<u16>(),
        };
        this.end = Zone::allocate_array::<usize>(this.zone, initial_capacity);
        this.begin = this.end;
        this.operation_sizes = Zone::allocate_array::<u16>(this.zone, initial_capacity.wrapping_add(1) / SLOTS_PER_ID);
        this.end_cap = this.begin.add(initial_capacity);
        this
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, slot_count: usize) -> *mut usize {
        if (rt::ptr_diff((*this).end_cap, (*this).end) as usize) < slot_count {
            Self::grow(this, (Self::capacity(this) as usize).wrapping_add(slot_count));
        }
        let result = (*this).end;
        (*this).end = (*this).end.add(slot_count);
        let idx = Self::index_usize(this, result);
        // Store the size in both for the first and last id corresponding to the new
        // operation. This enables iteration in both directions. The two id's are
        // the same if the operation is small.
        *(*this).operation_sizes.offset(idx.id() as isize) = slot_count as u16;
        *(*this).operation_sizes.offset(
            OpIndex::with_offset(idx.offset().wrapping_add((slot_count as u32).wrapping_mul(size_of::<usize>() as u32)))
                .id()
                .wrapping_sub(1) as isize,
        ) = slot_count as u16;
        result
    }

    #[inline]
    pub unsafe fn remove_last(this: *mut Self) {
        let slot_count = *(*this).operation_sizes.offset(Self::end_index(this).id().wrapping_sub(1) as isize) as usize;
        (*this).end = (*this).end.offset((slot_count as isize).wrapping_neg());
    }

    #[inline]
    pub unsafe fn index(this: *const Self, op: *const Operation) -> OpIndex {
        Self::index_usize(this, op as *const usize)
    }

    #[inline]
    pub unsafe fn index_usize(this: *const Self, ptr: *const usize) -> OpIndex {
        OpIndex::with_offset((ptr as usize).wrapping_sub((*this).begin as usize) as u32)
    }

    #[inline]
    pub unsafe fn get(this: *mut Self, idx: OpIndex) -> *mut usize {
        ((*this).begin as usize).wrapping_add(idx.offset() as usize) as *mut usize
    }

    #[inline]
    pub unsafe fn slot_count(this: *mut Self, idx: OpIndex) -> u16 {
        *(*this).operation_sizes.offset(idx.id() as isize)
    }

    #[inline]
    pub unsafe fn get_const(this: *const Self, idx: OpIndex) -> *const usize {
        ((*this).begin as usize).wrapping_add(idx.offset() as usize) as *const usize
    }

    #[inline]
    pub unsafe fn next(this: *const Self, idx: OpIndex) -> OpIndex {
        let result = OpIndex::with_offset(idx.offset().wrapping_add(
            (*(*this).operation_sizes.offset(idx.id() as isize) as u32).wrapping_mul(size_of::<usize>() as u32),
        ));
        result
    }

    #[inline]
    pub unsafe fn previous(this: *const Self, idx: OpIndex) -> OpIndex {
        let result = OpIndex::with_offset(
            idx.offset().wrapping_sub(
                (*(*this).operation_sizes.offset(idx.id().wrapping_sub(1) as isize) as u32)
                    .wrapping_mul(size_of::<usize>() as u32),
            ),
        );
        result
    }

    /// Offset of the first operation.
    #[inline]
    pub unsafe fn begin_index(this: *const Self) -> OpIndex { OpIndex::with_offset(0) }

    /// One-past-the-end offset.
    #[inline]
    pub unsafe fn end_index(this: *const Self) -> OpIndex { Self::index_usize(this, (*this).end) }

    #[inline]
    pub unsafe fn size(this: *const Self) -> u32 { rt::ptr_diff((*this).end, (*this).begin) as u32 }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { rt::ptr_diff((*this).end_cap, (*this).begin) as u32 }

    #[inline]
    pub unsafe fn grow(this: *mut Self, min_capacity: usize) {
        let size = Self::size(this) as usize;
        let capacity = Self::capacity(this) as usize;
        let mut new_capacity: usize = 2 * capacity;
        while new_capacity < min_capacity {
            new_capacity = new_capacity.wrapping_mul(2);
        }
        check_lt_3!(
            new_capacity,
            u32::MAX as usize / size_of::<usize>(),
            c"new_capacity < std::numeric_limits<uint32_t>::max() / sizeof(OperationStorageSlot)"
        );
        let new_buffer = Zone::allocate_array::<usize>((*this).zone, new_capacity);
        rt::memcpy(new_buffer as *mut rt::c_void, (*this).begin as *const rt::c_void, size * size_of::<usize>());
        let new_operation_sizes = Zone::allocate_array::<u16>((*this).zone, new_capacity / SLOTS_PER_ID);
        rt::memcpy(
            new_operation_sizes as *mut rt::c_void,
            (*this).operation_sizes as *const rt::c_void,
            size / SLOTS_PER_ID * size_of::<u16>(),
        );
        (*this).begin = new_buffer;
        (*this).end = new_buffer.add(size);
        (*this).end_cap = new_buffer.add(new_capacity);
        (*this).operation_sizes = new_operation_sizes;
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) { (*this).end = (*this).begin; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DominatorForwardTreeNode {
    pub neighboring_child: *mut Block,
    pub last_child: *mut Block,
}

impl DominatorForwardTreeNode {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { neighboring_child: std::ptr::null_mut::<Block>(), last_child: std::ptr::null_mut::<Block>() }
    }

    // A class storing a forward representation of the dominator tree, since the
    // regular dominator tree is represented as pointers from the children to
    // parents rather than parents to children.

    #[inline]
    pub unsafe fn add_child(this: *mut Self, next: *mut Block) {
        (*(next as *mut Self)).neighboring_child = (*this).last_child;
        (*this).last_child = next;
    }

    #[inline]
    pub unsafe fn last_child(self) -> *mut Block { self.last_child }

    #[inline]
    pub unsafe fn neighboring_child(self) -> *mut Block { self.neighboring_child }

    #[inline]
    pub unsafe fn children(ret: *mut SmallVector<*mut Block, 8>, this: Self) {
        <SmallVector<*mut Block, 8>>::construct_3(ret);
        let _result = rt::guard(ret);
        let mut child = this.last_child;
        while !child.is_null() {
            <SmallVector<*mut Block, 8>>::push_back(ret, child);
            child = (*(child as *mut Self)).neighboring_child;
        }
        reverse::<*mut *mut Block, 0>(<SmallVector<*mut Block, 8>>::begin(ret), <SmallVector<*mut Block, 8>>::end(ret));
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
    pub nxt: *mut Block,
    pub jmp: *mut Block,
}

impl RandomAccessStackDominatorNode {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: DominatorForwardTreeNode::new(),
            jmp_len: 0,
            len: 0,
            nxt: std::ptr::null_mut::<Block>(),
            jmp: std::ptr::null_mut::<Block>(),
        }
    }

    #[inline]
    pub unsafe fn get_dominator(this: *const Self) -> *mut Block { (*this).nxt }

    #[inline]
    pub unsafe fn depth(this: *const Self) -> i32 { (*this).len }

    #[inline]
    pub unsafe fn set_as_dominator_root(this: *mut Self) {
        (*this).jmp = this as *mut Block;
        (*this).nxt = std::ptr::null_mut::<Block>();
        (*this).len = 0;
        (*this).jmp_len = 0;
    }

    // This class represents a node of a dominator tree implemented using Myers'
    // Random-Access Stack (see
    // https://publications.mpi-cbg.de/Myers_1983_6328.pdf). This datastructure
    // enables searching for a predecessor of a node in log(h) time, where h is
    // the height of the dominator tree.

    #[inline]
    pub unsafe fn set_dominator(this: *mut Self, dominator: *mut Block) {
        // Determining the jmp pointer
        let mut t = (*(dominator as *mut Self)).jmp;
        if (*(dominator as *mut Self)).len.wrapping_sub((*(t as *mut Self)).len)
            == (*(t as *mut Self)).len.wrapping_sub((*(t as *mut Self)).jmp_len)
        {
            t = (*(t as *mut Self)).jmp;
        } else {
            t = dominator;
        }
        // Initializing fields
        (*this).nxt = dominator;
        (*this).jmp = t;
        (*this).len = (*(dominator as *mut Self)).len.wrapping_add(1);
        (*this).jmp_len = (*((*this).jmp as *mut Self)).len;
        DominatorForwardTreeNode::add_child(dominator as *mut DominatorForwardTreeNode, this as *mut Block);
    }

    /// Returns the lowest common dominator of {this} and {other}.
    #[inline]
    pub unsafe fn get_common_dominator(this: *const Self, other: *mut Self) -> *mut Block {
        let mut a = this;
        let mut b = other as *const Self;
        if (*b).len > (*a).len {
            // Swapping |a| and |b| so that |a| always has a greater length.
            swap_ref::<*const Self>(&raw mut a, &raw mut b);
        }
        // Going up the dominators of |a| in order to reach the level of |b|.
        while (*a).len != (*b).len {
            if (*a).jmp_len >= (*b).len {
                a = (*a).jmp as *const Self;
            } else {
                a = (*a).nxt as *const Self;
            }
        }
        // Going up the dominators of |a| and |b| simultaneously until |a| == |b|
        while a != b {
            if (*a).jmp == (*b).jmp {
                // We found a common dominator, but we actually want to find the smallest
                // one, so we go down in the current subtree.
                a = (*a).nxt as *const Self;
                b = (*b).nxt as *const Self;
            } else {
                a = (*a).jmp as *const Self;
                b = (*b).jmp as *const Self;
            }
        }
        a as *mut Block
    }
}

/// A simple iterator to walk over the predecessors of a block. Note that the
/// iteration order is reversed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredecessorIterator {
    pub current: *const Block,
}

impl PredecessorIterator {
    #[inline]
    pub unsafe fn new(block: *const Block) -> Self { Self { current: block } }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.current == other.current }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn deref(self) -> *const Block { self.current }
}

/// An iterable wrapper for the predecessors of a block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NeighboringPredecessorIterable {
    pub begin: *const Block,
}

impl NeighboringPredecessorIterable {
    #[inline]
    pub unsafe fn new(begin: *const Block) -> Self { Self { begin } }

    #[inline]
    pub unsafe fn begin(self) -> PredecessorIterator { PredecessorIterator::new(self.begin) }

    #[inline]
    pub unsafe fn end(self) -> PredecessorIterator { PredecessorIterator::new(std::ptr::null::<Block>()) }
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
    pub last_predecessor: *mut Block,
    pub neighboring_predecessor: *mut Block,
    pub single_loop_predecessor: *mut Block,
    pub predecessor_count: u32,
    pub origin: *const Block,
    /// The {custom_data} field can be used by algorithms to temporarily store
    /// block-specific data. This field is not preserved when constructing a new
    /// output graph and algorithms cannot rely on this field being properly reset
    /// after previous uses.
    pub custom_data: u32,
    pub pgo_execution_count: usize,
}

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
            last_predecessor: std::ptr::null_mut::<Self>(),
            neighboring_predecessor: std::ptr::null_mut::<Self>(),
            single_loop_predecessor: std::ptr::null_mut::<Self>(),
            predecessor_count: 0,
            origin: std::ptr::null::<Self>(),
            custom_data: 0,
            pgo_execution_count: 0,
        }
    }

    #[inline]
    pub unsafe fn is_loop(this: *const Self) -> bool { matches!((*this).kind, BlockKind::LoopHeader) }

    #[inline]
    pub unsafe fn is_merge(this: *const Self) -> bool { matches!((*this).kind, BlockKind::Merge) }

    #[inline]
    pub unsafe fn is_branch_target(this: *const Self) -> bool { matches!((*this).kind, BlockKind::BranchTarget) }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> BlockKind { (*this).kind }

    #[inline]
    pub unsafe fn set_kind(this: *mut Self, kind: BlockKind) { (*this).kind = kind; }

    #[inline]
    pub unsafe fn index(this: *const Self) -> BlockIndex { (*this).index }

    #[inline]
    pub unsafe fn contains(this: *const Self, op_idx: OpIndex) -> bool {
        (*this).begin.le(op_idx) && op_idx.lt((*this).end)
    }

    #[inline]
    pub unsafe fn is_bound(this: *const Self) -> bool { (*this).index.ne(BlockIndex::invalid()) }

    #[inline]
    pub unsafe fn predecessors(ret: *mut SmallVector<*mut Self, 8>, this: *const Self) {
        <SmallVector<*mut Self, 8>>::construct_3(ret);
        let _result = rt::guard(ret);
        let mut pred = (*this).last_predecessor;
        while !pred.is_null() {
            <SmallVector<*mut Self, 8>>::push_back(ret, pred);
            pred = (*pred).neighboring_predecessor;
        }
        reverse::<*mut *mut Self, 0>(<SmallVector<*mut Self, 8>>::begin(ret), <SmallVector<*mut Self, 8>>::end(ret));
        core::mem::forget(_result);
    }

    /// Returns an iterable object (defining begin() and end()) to iterate over the
    /// block's predecessors.
    #[inline]
    pub unsafe fn predecessors_iterable(this: *const Self) -> NeighboringPredecessorIterable {
        NeighboringPredecessorIterable::new((*this).last_predecessor)
    }

    #[inline]
    pub unsafe fn predecessor_count(this: *const Self) -> i32 { (*this).predecessor_count as i32 }

    pub const INVALID_PREDECESSOR_INDEX: i32 = -1;
}

pub static INVALID_PREDECESSOR_INDEX_STATIC: rt::Const<i32> = rt::Const::new(Block::INVALID_PREDECESSOR_INDEX);

impl Block {
    /// Returns the index of {target} in the predecessors of the current Block.
    /// If {target} is not a direct predecessor, returns -1.
    #[inline]
    pub unsafe fn get_predecessor_index(this: *const Self, target: *const Self) -> i32 {
        let mut pred_count: i32 = 0;
        let mut pred_reverse_index: i32 = -1;
        let mut pred = (*this).last_predecessor;
        while !pred.is_null() {
            if pred as *const Self == target {
                pred_reverse_index = pred_count;
            }
            pred_count = pred_count.wrapping_add(1);
            pred = (*pred).neighboring_predecessor;
        }
        if pred_reverse_index == -1 {
            return Self::INVALID_PREDECESSOR_INDEX;
        }
        pred_count.wrapping_sub(pred_reverse_index).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn last_predecessor(this: *const Self) -> *mut Self { (*this).last_predecessor }

    #[inline]
    pub unsafe fn neighboring_predecessor(this: *const Self) -> *mut Self { (*this).neighboring_predecessor }

    #[inline]
    pub unsafe fn has_predecessors(this: *const Self) -> bool { !(*this).last_predecessor.is_null() }

    #[inline]
    pub unsafe fn reset_last_predecessor(this: *mut Self) {
        (*this).last_predecessor = std::ptr::null_mut::<Self>();
        (*this).predecessor_count = 0;
    }

    #[inline]
    pub unsafe fn reset_all_predecessors(this: *mut Self) {
        let mut pred = (*this).last_predecessor;
        (*this).last_predecessor = std::ptr::null_mut::<Self>();
        while !(*pred).neighboring_predecessor.is_null() {
            let tmp = (*pred).neighboring_predecessor;
            (*pred).neighboring_predecessor = std::ptr::null_mut::<Self>();
            pred = tmp;
        }
        (*this).predecessor_count = 0;
    }

    #[inline]
    pub unsafe fn single_loop_predecessor(this: *const Self) -> *mut Self { (*this).single_loop_predecessor }

    #[inline]
    pub unsafe fn set_single_loop_predecessor(this: *mut Self, single_loop_predecessor: *mut Self) {
        (*this).single_loop_predecessor = single_loop_predecessor;
    }

    /// The block from the previous graph which produced the current block. This
    /// has to be updated to be the last block that contributed operations to the
    /// current block to ensure that phi nodes are created correctly.
    #[inline]
    pub unsafe fn set_origin(this: *mut Self, origin: *const Self) { (*this).origin = origin; }

    /// The block from the input graph that is equivalent as a predecessor. It is
    /// only available for bound blocks and it does *not* refer to an equivalent
    /// block as a branch destination.
    #[inline]
    pub unsafe fn origin_for_block_end(this: *const Self) -> *const Self { (*this).origin }

    #[inline]
    pub unsafe fn origin_for_loop_header(this: *const Self) -> *const Self { (*this).origin }

    #[inline]
    pub unsafe fn is_complete(this: *const Self) -> bool { (*this).end.valid() }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> OpIndex { (*this).begin }

    #[inline]
    pub unsafe fn end(this: *const Self) -> OpIndex { (*this).end }

    /// Returns an approximation of the number of operations contained in this
    /// block, by counting how many slots it contains. Depending on the size of the
    /// operations it contains, this could be exactly how many operations it
    /// contains, or it could be less.
    #[inline]
    pub unsafe fn op_count_upper_bound(this: *const Self) -> i32 {
        Self::end(this).id().wrapping_sub(Self::begin(this).id()) as i32
    }

    #[inline]
    pub unsafe fn set_custom_data(this: *mut Self, data: u32, kind_for_debug_check: CustomDataKind) {
        (*this).custom_data = data;
    }

    #[inline]
    pub unsafe fn get_custom_data(this: *const Self, kind_for_debug_check: CustomDataKind) -> u32 {
        (*this).custom_data
    }

    #[inline]
    pub unsafe fn set_pgo_execution_count(this: *mut Self, count: usize) { (*this).pgo_execution_count = count; }

    #[inline]
    pub unsafe fn pgo_execution_count(this: *const Self) -> usize { (*this).pgo_execution_count }

    /// AddPredecessor should never be called directly except from Assembler's
    /// AddPredecessor and split_edge methods, which takes care of maintaining
    /// split-edge form.
    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, predecessor: *mut Self) {
        (*predecessor).neighboring_predecessor = (*this).last_predecessor;
        (*this).last_predecessor = predecessor;
        (*this).predecessor_count = (*this).predecessor_count.wrapping_add(1);
    }
}

impl PredecessorIterator {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).current = Block::neighboring_predecessor((*this).current);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph {
    pub origin: GraphOrigin,
    pub operations: OperationBuffer,
    pub bound_blocks: ZoneVector<*mut Block>,
    /// The next two fields essentially form a `ZoneVector` but with pointer
    /// stability for the `Block` elements. That is, `all_blocks` contains
    /// pointers to (potentially non-contiguous) Zone-allocated `Block`s.
    /// Each pointer in `all_blocks` points to already allocated space, but they
    /// are only properly value-initialized up to index `next_block`.
    pub all_blocks: Vector<*mut Block>,
    pub next_block: usize,
    pub op_to_block: GrowingOpIndexSidetable<BlockIndex>,
    /// When `reorder_blocks` is called, `block_permutation` contains the original
    /// order of blocks in order to provide a proper OpIndex->Block mapping for
    /// `block_of`. In non-reordered graphs, this vector is empty.
    pub block_permutation: ZoneVector<*mut Block>,
    pub graph_zone: *mut Zone,
    pub source_positions: GrowingOpIndexSidetable<SourcePosition>,
    pub operation_origins: GrowingOpIndexSidetable<OpIndex>,
    pub dominator_tree_depth: u32,
    /// {max_merge_pred_count} stores the maximum number of predecessors that any
    /// Merge in the graph has.
    pub max_merge_pred_count: u32,
    pub operation_types: GrowingOpIndexSidetable<Type>,
    pub companion: *mut Graph,
    pub has_profile: bool,
    // Phase specific data.
    // For some reducers/phases, we use the graph to pass data around. These data
    // should always be invalidated at the end of the graph copy.
    pub loop_unrolling_analyzer: *mut LoopUnrollingAnalyzer,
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
    pub graph: *const Graph,
}

impl OpIndexIterator {
    #[inline]
    pub unsafe fn new(index: OpIndex, graph: *const Graph) -> Self { Self { index, graph } }

    #[inline]
    pub unsafe fn deref(self) -> OpIndex { self.index }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).index = Graph::next_index((*this).graph, (*this).index);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).index = Graph::previous_index((*this).graph, (*this).index);
        this
    }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.index.ne(other.index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationIterator<T> {
    pub index: OpIndex,
    pub graph: T,
}

impl<T: Copy> OperationIterator<T> {
    #[inline]
    pub unsafe fn new(index: OpIndex, graph: T) -> Self { Self { index, graph } }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.index.ne(other.index) }
}

impl OperationIterator<*const Graph> {
    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *const Operation { Graph::get((*this).graph, (*this).index) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).index = Graph::next_index((*this).graph, (*this).index);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).index = Graph::previous_index((*this).graph, (*this).index);
        this
    }
}

impl OperationIterator<*mut Graph> {
    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut Operation { Graph::get_mut((*this).graph, (*this).index) }

    #[inline]
    pub unsafe fn arrow(this: *mut Self) -> *mut Operation { Graph::get_mut((*this).graph, (*this).index) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).index = Graph::next_index((*this).graph, (*this).index);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).index = Graph::previous_index((*this).graph, (*this).index);
        this
    }
}

impl Graph {
    /// A big initial capacity prevents many growing steps. It also makes sense
    /// because the graph and its memory is recycled for following phases.
    #[inline]
    pub unsafe fn construct(this: *mut Self, graph_zone: *mut Zone, origin: GraphOrigin, initial_capacity: usize) {
        (*this).origin = origin;
        (*this).operations = OperationBuffer::new(graph_zone, initial_capacity);
        (*this).bound_blocks = ZoneVector::<*mut Block>::new(graph_zone);
        (*this).all_blocks = Vector::<*mut Block>::new();
        (*this).next_block = 0;
        (*this).op_to_block = GrowingOpIndexSidetable::<BlockIndex>::new(graph_zone, this);
        (*this).block_permutation = ZoneVector::<*mut Block>::new(graph_zone);
        (*this).graph_zone = graph_zone;
        (*this).source_positions = GrowingOpIndexSidetable::<SourcePosition>::new(graph_zone, this);
        (*this).operation_origins = GrowingOpIndexSidetable::<OpIndex>::new(graph_zone, this);
        (*this).dominator_tree_depth = 0;
        (*this).max_merge_pred_count = 0;
        (*this).operation_types = GrowingOpIndexSidetable::<Type>::new(graph_zone, this);
        (*this).companion = std::ptr::null_mut::<Self>();
        (*this).has_profile = false;
        (*this).loop_unrolling_analyzer = std::ptr::null_mut::<LoopUnrollingAnalyzer>();
        ZoneAbslFlatHashSetU32::construct(&raw mut (*this).stack_checks_to_remove, graph_zone, 0);
    }

    /// Reset the graph to recycle its memory.
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        OperationBuffer::reset(&raw mut (*this).operations);
        ZoneVector::<*mut Block>::clear(&raw mut (*this).bound_blocks);
        // No need to explicitly reset `all_blocks`, since we will placement-new
        // new blocks into it, reusing the already allocated backing storage.
        (*this).next_block = 0;
        GrowingSidetable::<BlockIndex, OpIndex>::reset(&raw mut (*this).op_to_block.base);
        ZoneVector::<*mut Block>::clear(&raw mut (*this).block_permutation);
        GrowingSidetable::<SourcePosition, OpIndex>::reset_source_position(&raw mut (*this).source_positions.base);
        GrowingSidetable::<OpIndex, OpIndex>::reset(&raw mut (*this).operation_origins.base);
        GrowingSidetable::<Type, OpIndex>::reset_type(&raw mut (*this).operation_types.base);
        (*this).dominator_tree_depth = 0;
        (*this).max_merge_pred_count = 0;
        // Do not reset of graph_kind as it is propagated along
        // the phases.
    }

    #[inline(always)]
    pub unsafe fn get(this: *const Self, i: OpIndex) -> *const Operation {
        // `Operation` contains const fields and can be overwritten with placement
        // new. Therefore, std::launder is necessary to avoid undefined behavior.
        let ptr = launder::<*const Operation>(
            OperationBuffer::get_const(&raw const (*this).operations, i) as *const Operation
        );
        // Detect invalid memory by checking if opcode is valid.
        ptr
    }

    #[inline(always)]
    pub unsafe fn get_mut(this: *mut Self, i: OpIndex) -> *mut Operation {
        // `Operation` contains const fields and can be overwritten with placement
        // new. Therefore, std::launder is necessary to avoid undefined behavior.
        let ptr = launder::<*mut Operation>(OperationBuffer::get(&raw mut (*this).operations, i) as *mut Operation);
        // Detect invalid memory by checking if opcode is valid.
        ptr
    }

    #[inline]
    pub unsafe fn kill_operation(this: *mut Self, i: OpIndex) { Self::replace_dead_op(this, i); }

    #[inline]
    pub unsafe fn start_block(this: *mut Self) -> *mut Block { Self::get_block_index(this, BlockIndex::with_id(0)) }

    #[inline]
    pub unsafe fn start_block_const(this: *const Self) -> *const Block {
        Self::get_block_index_const(this, BlockIndex::with_id(0))
    }

    #[inline]
    pub unsafe fn get_block_index(this: *mut Self, i: BlockIndex) -> *mut Block {
        *ZoneVector::<*mut Block>::index(&raw mut (*this).bound_blocks, i.id() as usize)
    }

    #[inline]
    pub unsafe fn get_block_index_const(this: *const Self, i: BlockIndex) -> *const Block {
        *ZoneVector::<*mut Block>::index_const(&raw const (*this).bound_blocks, i.id() as usize)
    }

    #[inline]
    pub unsafe fn index(this: *const Self, op: *const Operation) -> OpIndex {
        let result = OperationBuffer::index(&raw const (*this).operations, op);
        result
    }

    #[inline]
    pub unsafe fn block_of(this: *const Self, index: OpIndex) -> BlockIndex {
        let mut it: *const *mut Block = if ZoneVector::<*mut Block>::empty(&raw const (*this).block_permutation) {
            upper_bound_with_comp::<*const *mut Block, OpIndex, GraphBlockOfClosure>(
                ZoneVector::<*mut Block>::begin_const(&raw const (*this).bound_blocks),
                ZoneVector::<*mut Block>::end_const(&raw const (*this).bound_blocks),
                &raw const index,
                GraphBlockOfClosure { _empty: 0 },
            )
        } else {
            upper_bound_with_comp::<*const *mut Block, OpIndex, GraphBlockOfClosure_2>(
                ZoneVector::<*mut Block>::begin_const(&raw const (*this).block_permutation),
                ZoneVector::<*mut Block>::end_const(&raw const (*this).block_permutation),
                &raw const index,
                GraphBlockOfClosure_2 { _empty: 0 },
            )
        };
        it = prev::<*const *mut Block>(it);
        Block::index(*it)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBlockOfClosure {
    pub _empty: u8,
}

impl GraphBlockOfClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, value: OpIndex, b: *const Block) -> bool { value.lt((*b).begin) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBlockOfClosure_2 {
    pub _empty: u8,
}

impl GraphBlockOfClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: OpIndex, b: *const Block) -> bool { value.lt((*b).begin) }
}

impl Graph {
    #[inline]
    pub unsafe fn set_block_of(this: *mut Self, block: BlockIndex, op: OpIndex) {
        *GrowingOpIndexSidetable::<BlockIndex>::index(&raw mut (*this).op_to_block, op) = block;
    }

    #[inline]
    pub unsafe fn block_index_of(this: *const Self, op: OpIndex) -> BlockIndex {
        *GrowingOpIndexSidetable::<BlockIndex>::index_const(&raw const (*this).op_to_block, op)
    }

    #[inline]
    pub unsafe fn block_index_of_operation(this: *const Self, op: *const Operation) -> BlockIndex {
        *GrowingOpIndexSidetable::<BlockIndex>::index_const(&raw const (*this).op_to_block, Self::index(this, op))
    }

    #[inline]
    pub unsafe fn next_index(this: *const Self, idx: OpIndex) -> OpIndex {
        let next = OperationBuffer::next(&raw const (*this).operations, idx);
        next
    }

    #[inline]
    pub unsafe fn previous_index(this: *const Self, idx: OpIndex) -> OpIndex {
        let prev = OperationBuffer::previous(&raw const (*this).operations, idx);
        prev
    }

    #[inline]
    pub unsafe fn last_operation(this: *const Self) -> OpIndex {
        Self::previous_index(this, Self::next_operation_index(this))
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, slot_count: usize) -> *mut usize {
        OperationBuffer::allocate(&raw mut (*this).operations, slot_count)
    }

    #[inline]
    pub unsafe fn remove_last(this: *mut Self) {
        Self::decrement_input_uses(
            this,
            iterator_range::<OperationIterator<*mut Self>>::rbegin(&Self::all_operations(this))
                .deref_7::<*mut Operation>(),
        );
        OperationBuffer::remove_last(&raw mut (*this).operations);
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index<Op: Copy>(this: *mut Self, args: ShadowyOpIndex) -> *mut Op
    where
        Op: Construct_5<String>,
        FixedArityOperationT<1, Op>: InputCount_2,
    {
        let op = FixedArityOperationT::<1, Op>::make_shadowy_op_index_2(this, args);
        Self::increment_input_uses_2::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_9<Args1: Copy, Args2: Copy, Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Args1,
        args_3: Args2,
    ) -> *mut Op
    where
        OperationT<Op>: Make_2<ShadowyOpIndex, Args1, Args2, Op>,
        FixedArityOperationT<1, Op>: InputCount_2,
    {
        let op = FixedArityOperationT::<1, Op>::make_4::<ShadowyOpIndex, Args1, Args2>(this, args, args_2, args_3);
        Self::increment_input_uses_2::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_2<Args0: Copy, Args1: Copy, Op: Copy>(this: *mut Self, args: Args0, args_2: Args1) -> *mut Op
    where
        OperationT<Op>: Make<Args0, Args1, Op>,
        FixedArityOperationT<0, Op>: InputCount,
    {
        let op = FixedArityOperationT::<0, Op>::make::<Args0, Args1>(this, args, args_2);
        Self::increment_input_uses_3::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_5<Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy, Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
    ) -> *mut Op
    where
        OperationT<Op>: Make_5<Args2, Args3, Args4, Args5, Op>,
        FixedArityOperationT<2, Op>: InputCount_3,
    {
        let op = FixedArityOperationT::<2, Op>::make_graph::<Args2, Args3, Args4, Args5>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::increment_input_uses_4::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_4<Args3: Copy, Args4: Copy, Args5: Copy, Args6: Copy, Args7: Copy, Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
        args_8: Args7,
    ) -> *mut Op
    where
        OperationT<Op>: Make_7<Args3, Args4, Args5, Args6, Args7, Op>,
        FixedArityOperationT<3, Op>: InputCount_4,
    {
        let op = FixedArityOperationT::<3, Op>::make_shadowy_op_index_4::<Args3, Args4, Args5, Args6, Args7>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        );
        Self::increment_input_uses_5::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_optional_v<T: Copy, Args2: Copy, Args3: Copy, Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<T>,
        args_3: Args2,
        args_4: Args3,
    ) -> *mut Op
    where
        Op: Make_9<T, Args2, Args3>,
    {
        let op = <Op as Make_9<T, Args2, Args3>>::make(this, args.to_object_v(), args_2, args_3, args_4);
        Self::increment_input_uses::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_3<Args1: Copy, Op: Copy>(this: *mut Self, args: ShadowyOpIndex, args_2: Args1) -> *mut Op
    where
        OperationT<Op>: Make<ShadowyOpIndex, Args1, Op>,
        FixedArityOperationT<1, Op>: InputCount_2,
    {
        let op = FixedArityOperationT::<1, Op>::make::<ShadowyOpIndex, Args1>(this, args, args_2);
        Self::increment_input_uses_2::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_shadowy_op_index<Args3: Copy, Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Args3,
    ) -> *mut Op
    where
        OperationT<Op>: Make_3<ShadowyOpIndex, ShadowyOpIndex, Args3, Op>,
        FixedArityOperationT<3, Op>: InputCount_4,
    {
        let op = FixedArityOperationT::<3, Op>::make_shadowy_op_index::<ShadowyOpIndex, ShadowyOpIndex, Args3>(
            this, args, args_2, args_3, args_4,
        );
        Self::increment_input_uses_5::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_10<Args2: Copy, Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Args2,
    ) -> *mut Op
    where
        OperationT<Op>: Make_2<ShadowyOpIndex, ShadowyOpIndex, Args2, Op>,
        FixedArityOperationT<2, Op>: InputCount_3,
    {
        let op =
            FixedArityOperationT::<2, Op>::make_4::<ShadowyOpIndex, ShadowyOpIndex, Args2>(this, args, args_2, args_3);
        Self::increment_input_uses_4::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_2<Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
    ) -> *mut Op
    where
        OperationT<Op>: Make<ShadowyOpIndex, ShadowyOpIndex, Op>,
        FixedArityOperationT<2, Op>: InputCount_3,
    {
        let op = FixedArityOperationT::<2, Op>::make::<ShadowyOpIndex, ShadowyOpIndex>(this, args, args_2);
        Self::increment_input_uses_4::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_6<Args1: Copy, Args2: Copy, Args3: Copy, Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
    ) -> *mut Op
    where
        OperationT<Op>: Make_3<Args1, Args2, Args3, Op>,
        FixedArityOperationT<1, Op>: InputCount_2,
    {
        let op = FixedArityOperationT::<1, Op>::make_shadowy_op_index::<Args1, Args2, Args3>(
            this, args, args_2, args_3, args_4,
        );
        Self::increment_input_uses_2::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add<Op: Copy>(this: *mut Self) -> *mut Op
    where
        Op: Construct,
        FixedArityOperationT<0, Op>: InputCount,
    {
        let op = FixedArityOperationT::<0, Op>::make_2(this);
        Self::increment_input_uses_3::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_6<Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy, Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
    ) -> *mut Op
    where
        OperationT<Op>: Make_4<Args1, Args2, Args3, Args4, Op>,
        FixedArityOperationT<1, Op>: InputCount_2,
    {
        let op = FixedArityOperationT::<1, Op>::make_graph_2::<Args1, Args2, Args3, Args4>(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::increment_input_uses_2::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_7<Args2: Copy, Args3: Copy, Args4: Copy, Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
    ) -> *mut Op
    where
        OperationT<Op>: Make_4<ShadowyOpIndex, Args2, Args3, Args4, Op>,
        FixedArityOperationT<2, Op>: InputCount_3,
    {
        let op = FixedArityOperationT::<2, Op>::make_graph_2::<ShadowyOpIndex, Args2, Args3, Args4>(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::increment_input_uses_4::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_shadowy_op_index_2<Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut Op
    where
        OperationT<Op>: Make_2<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, Op>,
        FixedArityOperationT<3, Op>: InputCount_4,
    {
        let op = FixedArityOperationT::<3, Op>::make_4::<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex>(
            this, args, args_2, args_3,
        );
        Self::increment_input_uses_5::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_4<Args0: Copy, Op: Copy>(this: *mut Self, args: Args0) -> *mut Op
    where
        Op: Construct_4<Args0>,
        FixedArityOperationT<0, Op>: InputCount,
    {
        let op = FixedArityOperationT::<0, Op>::make_5::<Args0>(this, args);
        Self::increment_input_uses_3::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_shadowy_op_index_3<Args2: Copy, Args3: Copy, Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Args2,
        args_4: Args3,
    ) -> *mut Op
    where
        OperationT<Op>: Make_3<ShadowyOpIndex, Args2, Args3, Op>,
        FixedArityOperationT<2, Op>: InputCount_3,
    {
        let op = FixedArityOperationT::<2, Op>::make_shadowy_op_index::<ShadowyOpIndex, Args2, Args3>(
            this, args, args_2, args_3, args_4,
        );
        Self::increment_input_uses_4::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_lazy_deopt_on_throw<Args3: Copy, Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Args3,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> *mut Op
    where
        OperationT<Op>: Make_4<ShadowyOpIndex, ShadowyOpIndex, Args3, StrongAlias<LazyDeoptOnThrowTag, bool>, Op>,
        FixedArityOperationT<3, Op>: InputCount_4,
    {
        let op = FixedArityOperationT::<3, Op>::make_graph_2::<
            ShadowyOpIndex,
            ShadowyOpIndex,
            Args3,
            StrongAlias<LazyDeoptOnThrowTag, bool>,
        >(this, args, args_2, args_3, args_4, args_5);
        Self::increment_input_uses_5::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_8<Args4: Copy, Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: Args4,
    ) -> *mut Op
    where
        OperationT<Op>: Make_4<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, Args4, Op>,
        FixedArityOperationT<4, Op>: InputCount_5,
    {
        let op = FixedArityOperationT::<4, Op>::make_graph_2::<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, Args4>(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::increment_input_uses_6::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_i32<Args1: Copy, Args2: Copy, Op: Copy>(
        this: *mut Self,
        args: i32,
        args_2: Args1,
        args_3: Args2,
    ) -> *mut Op
    where
        Op: Construct_6<i32, Args1, Args2>,
        FixedArityOperationT<0, Op>: InputCount,
    {
        let op = FixedArityOperationT::<0, Op>::make_4::<i32, Args1, Args2>(this, args, args_2, args_3);
        Self::increment_input_uses_3::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_3<Op: Copy>(this: *mut Self, args: ShadowyOpIndex) -> *mut Op
    where
        Op: Construct_5<Object>,
        FixedArityOperationT<1, Op>: InputCount_2,
    {
        let op = FixedArityOperationT::<1, Op>::make_shadowy_op_index_3(this, args);
        Self::increment_input_uses_2::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_5<Args3: Copy, Args4: Copy, Args5: Copy, Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
    ) -> *mut Op
    where
        OperationT<Op>: Make_5<ShadowyOpIndex, Args3, Args4, Args5, Op>,
        FixedArityOperationT<3, Op>: InputCount_4,
    {
        let op = FixedArityOperationT::<3, Op>::make_graph::<ShadowyOpIndex, Args3, Args4, Args5>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::increment_input_uses_5::<Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_external_array_type<Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ShadowyOpIndex,
        args_6: ExternalArrayType,
    ) -> *mut Op
    where
        Op: Construct_16,
        FixedArityOperationT<5, Op>: InputCount_6,
    {
        let op = FixedArityOperationT::<5, Op>::make_graph::<
            ShadowyOpIndex,
            ShadowyOpIndex,
            ShadowyOpIndex,
            ExternalArrayType,
        >(this, args, args_2, args_3, args_4, args_5, args_6);
        Self::increment_input_uses_7::<Op>(this, op);
        op
    }

    #[inline]
    pub unsafe fn replace<Args1: Copy>(this: *mut Self, replaced: OpIndex, args: ConstVector<OpIndex>, args_3: Args1)
    where
        OperationT<PhiOp>: Make_8<Args1>,
    {
        let old_op = Self::get_mut(this, replaced) as *const Operation;
        Self::decrement_input_uses(this, old_op);
        let old_uses = (*old_op).saturated_use_count;
        let new_op: *mut PhiOp = {
            let _replace_scope = rt::scoped(ReplaceScope::new(&raw mut (*this).operations, replaced));
            OperationT::<PhiOp>::make_shadowy_op_index_vector_wrapper::<Args1>(
                this,
                ShadowyOpIndexVectorWrapper::from_op_index(args),
                args_3,
            )
        };
        (*(new_op as *mut Operation)).saturated_use_count = old_uses;
        Self::increment_input_uses::<PhiOp>(this, new_op);
    }

    #[inline]
    pub unsafe fn increment_input_uses_2<Op: Copy>(this: *mut Self, op: *const Op)
    where
        FixedArityOperationT<1, Op>: InputCount_2,
    {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range = OperationT::<Op>::inputs_const_2(op as *const OperationT<Op>);
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::incr(&raw mut (*Self::get_mut(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn increment_input_uses_3<Op: Copy>(this: *mut Self, op: *const Op)
    where
        FixedArityOperationT<0, Op>: InputCount,
    {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range = OperationT::<Op>::inputs_const_3(op as *const OperationT<Op>);
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::incr(&raw mut (*Self::get_mut(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn increment_input_uses<Op: Copy>(this: *mut Self, op: *const Op) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range = OperationT::<Op>::inputs_const(op as *const OperationT<Op>);
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::incr(&raw mut (*Self::get_mut(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn increment_input_uses_4<Op: Copy>(this: *mut Self, op: *const Op)
    where
        FixedArityOperationT<2, Op>: InputCount_3,
    {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range = OperationT::<Op>::inputs_const_4(op as *const OperationT<Op>);
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::incr(&raw mut (*Self::get_mut(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn increment_input_uses_5<Op: Copy>(this: *mut Self, op: *const Op)
    where
        FixedArityOperationT<3, Op>: InputCount_4,
    {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range = OperationT::<Op>::inputs_const_5(op as *const OperationT<Op>);
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::incr(&raw mut (*Self::get_mut(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn increment_input_uses_6<Op: Copy>(this: *mut Self, op: *const Op)
    where
        FixedArityOperationT<4, Op>: InputCount_5,
    {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range = OperationT::<Op>::inputs_const_6(op as *const OperationT<Op>);
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::incr(&raw mut (*Self::get_mut(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn increment_input_uses_7<Op: Copy>(this: *mut Self, op: *const Op)
    where
        FixedArityOperationT<5, Op>: InputCount_6,
    {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range = OperationT::<Op>::inputs_const_7(op as *const OperationT<Op>);
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::incr(&raw mut (*Self::get_mut(this, input)).saturated_use_count);
        }
    }

    #[inline(always)]
    pub unsafe fn add_array_atomic_rmw_op_optional_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: StrongAlias<SharedFlagTag, bool>,
        args_8: AtomicMemoryOrder,
    ) -> *mut ArrayAtomicRMWOp {
        let op = ArrayAtomicRMWOp::make(
            this,
            args.to_wasm_array_union_v(),
            args_2.to_word32_v(),
            args_3.base,
            OptionalV::<Any>::from_index(args_4),
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::increment_input_uses::<ArrayAtomicRMWOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_array_atomic_rmw_op_any(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: OptionalV<Any>,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: StrongAlias<SharedFlagTag, bool>,
        args_8: AtomicMemoryOrder,
    ) -> *mut ArrayAtomicRMWOp {
        let op = ArrayAtomicRMWOp::make(
            this,
            args.to_wasm_array_union_v(),
            args_2.to_word32_v(),
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::increment_input_uses::<ArrayAtomicRMWOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_array_length_op_optional_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: StrongAlias<SharedFlagTag, bool>,
    ) -> *mut ArrayLengthOp {
        let op = ArrayLengthOp::make(
            this,
            args.to_wasm_array_union_v(),
            OptionalV::<EagerFrameState>::from_index(args_2),
            args_3,
            args_4,
        );
        Self::increment_input_uses::<ArrayLengthOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_array_length_op_eager_frame_state(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<EagerFrameState>,
        args_3: CheckForNull,
        args_4: StrongAlias<SharedFlagTag, bool>,
    ) -> *mut ArrayLengthOp {
        let op = ArrayLengthOp::make(this, args.to_wasm_array_union_v(), args_2, args_3, args_4);
        Self::increment_input_uses::<ArrayLengthOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_assert_not_null_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> *mut AssertNotNullOp {
        let op = AssertNotNullOp::make(
            this,
            args.to_object_v(),
            OptionalV::<EagerFrameState>::from_index(args_2),
            args_3,
            args_4,
        );
        Self::increment_input_uses::<AssertNotNullOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_atomic_rmw_op_optional_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> *mut AtomicRMWOp {
        let op = AtomicRMWOp::make(
            this,
            args.base,
            args_2.to_word64_v(),
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::increment_input_uses::<AtomicRMWOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_atomic_rmw_op_shadowy_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> *mut AtomicRMWOp {
        let op = AtomicRMWOp::make(
            this,
            args.base,
            args_2.to_word64_v(),
            args_3.base,
            OptionalOpIndex::from_op_index(args_4.base),
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::increment_input_uses::<AtomicRMWOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_atomic_word32_pair_op_optional_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> *mut AtomicWord32PairOp {
        let op = AtomicWord32PairOp::make(
            this,
            args.to_word64_v(),
            OptionalV::<WordWithBits<64>>::from_index(args_2),
            OptionalV::<WordWithBits<32>>::from_index(args_3),
            OptionalV::<WordWithBits<32>>::from_index(args_4),
            OptionalV::<WordWithBits<32>>::from_index(args_5),
            OptionalV::<WordWithBits<32>>::from_index(args_6),
            args_7,
            args_8,
        );
        Self::increment_input_uses::<AtomicWord32PairOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_atomic_word32_pair_op_word64(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<WordWithBits<64>>,
        args_3: OptionalV<WordWithBits<32>>,
        args_4: OptionalV<WordWithBits<32>>,
        args_5: OptionalV<WordWithBits<32>>,
        args_6: OptionalV<WordWithBits<32>>,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> *mut AtomicWord32PairOp {
        let op =
            AtomicWord32PairOp::make(this, args.to_word64_v(), args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        Self::increment_input_uses::<AtomicWord32PairOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_call_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<LazyFrameState>,
        args_3: ShadowyOpIndexVectorWrapper,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> *mut CallOp {
        let op = CallOp::make(this, args.to_call_target_v(), args_2, args_3.to_op_index_vector(), args_4, args_5);
        Self::increment_input_uses::<CallOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_check_homomorphic_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> *mut CheckHomomorphicOp {
        let op = FixedArityOperationT::<2, CheckHomomorphicOp>::make_3::<
            NameRef,
            WeakHomomorphicFixedArrayRef,
            i32,
            bool,
            FeedbackSource,
        >(this, args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::increment_input_uses_4::<CheckHomomorphicOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_check_maps_op_optional_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<CheckMapsFlag, u8>,
        args_6: FeedbackSource,
    ) -> *mut CheckMapsOp {
        let op = CheckMapsOp::make(
            this,
            args.to_heap_object_v(),
            args_2.to_eager_frame_state_v(),
            OptionalV::<Map>::from_index(args_3),
            args_4,
            args_5,
            args_6,
        );
        Self::increment_input_uses::<CheckMapsOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_check_maps_op_map(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV<Map>,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<CheckMapsFlag, u8>,
        args_6: FeedbackSource,
    ) -> *mut CheckMapsOp {
        let op = CheckMapsOp::make(
            this,
            args.to_heap_object_v(),
            args_2.to_eager_frame_state_v(),
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::increment_input_uses::<CheckMapsOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_compare_maps_op_optional_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> *mut CompareMapsOp {
        let op = CompareMapsOp::make(this, args.to_heap_object_v(), OptionalV::<Map>::from_index(args_2), args_3);
        Self::increment_input_uses::<CompareMapsOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_compare_maps_op_map(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<Map>,
        args_3: ZoneCompactSet<MapRef>,
    ) -> *mut CompareMapsOp {
        let op = CompareMapsOp::make(this, args.to_heap_object_v(), args_2, args_3);
        Self::increment_input_uses::<CompareMapsOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_debug_print_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> *mut DebugPrintOp {
        let op = DebugPrintOp::make(this, args.base, OptionalV::<String>::from_index(args_2), args_3);
        Self::increment_input_uses::<DebugPrintOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_fast_api_call_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndexVectorWrapper,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> *mut FastApiCallOp {
        let op = FastApiCallOp::make(
            this,
            args.to_lazy_frame_state_v(),
            args_2.to_object_v(),
            args_3.to_context_v(),
            args_4.to_op_index_vector(),
            args_5,
            args_6,
        );
        Self::increment_input_uses::<FastApiCallOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_frame_state_op_op_index(
        this: *mut Self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> *mut FrameStateOp {
        let op = OperationT::<FrameStateOp>::make_shadowy_op_index_vector_wrapper(
            this,
            ShadowyOpIndexVectorWrapper::from_op_index_2(args),
            args_2,
            args_3,
        );
        Self::increment_input_uses::<FrameStateOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_frame_state_op_shadowy_op_index_vector_wrapper(
        this: *mut Self,
        args: ShadowyOpIndexVectorWrapper,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> *mut FrameStateOp {
        let op = OperationT::<FrameStateOp>::make_shadowy_op_index_vector_wrapper(this, args, args_2, args_3);
        Self::increment_input_uses::<FrameStateOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_generic_binop_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: GenericBinopOpKind,
        args_6: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> *mut GenericBinopOp {
        let op = FixedArityOperationT::<4, GenericBinopOp>::make_graph::<
            ShadowyOpIndex,
            ShadowyOpIndex,
            GenericBinopOpKind,
            StrongAlias<LazyDeoptOnThrowTag, bool>,
        >(this, args, args_2, args_3, args_4, args_5, args_6);
        Self::increment_input_uses_6::<GenericBinopOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_js_stack_check_op_optional_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> *mut JSStackCheckOp {
        let op =
            JSStackCheckOp::make(this, args.to_context_v(), OptionalV::<LazyFrameState>::from_index(args_2), args_3);
        Self::increment_input_uses::<JSStackCheckOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_js_stack_check_op_lazy_frame_state(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<LazyFrameState>,
        args_3: JSStackCheckOpKind,
    ) -> *mut JSStackCheckOp {
        let op = JSStackCheckOp::make(this, args.to_context_v(), args_2, args_3);
        Self::increment_input_uses::<JSStackCheckOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_load_dictionary_field_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> *mut LoadDictionaryFieldOp {
        let op = FixedArityOperationT::<4, LoadDictionaryFieldOp>::make_shadowy_op_index_shadowy_op_index(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        );
        Self::increment_input_uses_6::<LoadDictionaryFieldOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_load_message_op(this: *mut Self, args: ShadowyOpIndex) -> *mut LoadMessageOp {
        let op = FixedArityOperationT::<1, LoadMessageOp>::make_load_message_op(this, args);
        Self::increment_input_uses_2::<LoadMessageOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_load_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> *mut LoadOp {
        let op = LoadOp::make(this, args.base, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::increment_input_uses::<LoadOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_make_tuple_op_op_index(this: *mut Self, args: Vector<OpIndex>) -> *mut MakeTupleOp {
        let op = OperationT::<MakeTupleOp>::make_shadowy_op_index_vector_wrapper(
            this,
            ShadowyOpIndexVectorWrapper::from_op_index_2(args),
        );
        Self::increment_input_uses_make_tuple_op(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_make_tuple_op_shadowy_op_index_vector_wrapper(
        this: *mut Self,
        args: ShadowyOpIndexVectorWrapper,
    ) -> *mut MakeTupleOp {
        let op = OperationT::<MakeTupleOp>::make_shadowy_op_index_vector_wrapper(this, args);
        Self::increment_input_uses_make_tuple_op(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_maybe_grow_fast_elements_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ShadowyOpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> *mut MaybeGrowFastElementsOp {
        let op = FixedArityOperationT::<5, MaybeGrowFastElementsOp>::make_3::<
            ShadowyOpIndex,
            ShadowyOpIndex,
            ShadowyOpIndex,
            GrowFastElementsMode,
            FeedbackSource,
        >(this, args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::increment_input_uses_7::<MaybeGrowFastElementsOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_phi_op(
        this: *mut Self,
        args: ShadowyOpIndexVectorWrapper,
        args_2: RegisterRepresentation,
    ) -> *mut PhiOp {
        let op =
            OperationT::<PhiOp>::make_shadowy_op_index_vector_wrapper::<RegisterRepresentation>(this, args, args_2);
        Self::increment_input_uses::<PhiOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_return_op_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Vector<OpIndex>,
    ) -> *mut ReturnOp {
        let op = ReturnOp::make(this, args.to_word32_v(), args_2.to_op_index_vector());
        Self::increment_input_uses::<ReturnOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_return_op_shadowy_op_index_vector_wrapper(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndexVectorWrapper,
    ) -> *mut ReturnOp {
        let op = ReturnOp::make(this, args.to_word32_v(), args_2.to_op_index_vector());
        Self::increment_input_uses::<ReturnOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_set_stack_pointer_op(this: *mut Self, args: ShadowyOpIndex) -> *mut SetStackPointerOp {
        let op = FixedArityOperationT::<1, SetStackPointerOp>::make_set_stack_pointer_op(this, args);
        Self::increment_input_uses_2::<SetStackPointerOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_simd256_constant_op(this: *mut Self, args: array<u8, 32>) -> *mut Simd256ConstantOp {
        let op = FixedArityOperationT::<0, Simd256ConstantOp>::make_simd256_constant_op(this, args);
        Self::increment_input_uses_3::<Simd256ConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_store_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: ShadowyOpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> *mut StoreOp {
        let op = StoreOp::make(
            this,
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
        Self::increment_input_uses::<StoreOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_string_locale_compare_intl_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ShadowyOpIndex,
        args_6: ShadowyOpIndex,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> *mut StringLocaleCompareIntlOp {
        let op = FixedArityOperationT::<6, StringLocaleCompareIntlOp>::make_3::<
            ShadowyOpIndex,
            ShadowyOpIndex,
            ShadowyOpIndex,
            ShadowyOpIndex,
            StrongAlias<LazyDeoptOnThrowTag, bool>,
        >(this, args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::increment_input_uses_string_locale_compare_intl_op(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_struct_atomic_rmw_op_optional_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: AtomicRMWOpBinOp,
        args_5: *const StructType,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> *mut StructAtomicRMWOp {
        let op = StructAtomicRMWOp::make(
            this,
            args.to_wasm_struct_union_v(),
            args_2.to_any_v(),
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::increment_input_uses::<StructAtomicRMWOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_struct_atomic_rmw_op_any(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV<Any>,
        args_4: AtomicRMWOpBinOp,
        args_5: *const StructType,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> *mut StructAtomicRMWOp {
        let op = StructAtomicRMWOp::make(
            this,
            args.to_wasm_struct_union_v(),
            args_2.to_any_v(),
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::increment_input_uses::<StructAtomicRMWOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_struct_get_op_optional_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional<u8>,
    ) -> *mut StructGetOp {
        let op = StructGetOp::make(
            this,
            args.to_wasm_struct_union_v(),
            OptionalV::<EagerFrameState>::from_index(args_2),
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::increment_input_uses::<StructGetOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_struct_get_op_eager_frame_state(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<EagerFrameState>,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional<u8>,
    ) -> *mut StructGetOp {
        let op = StructGetOp::make(
            this,
            args.to_wasm_struct_union_v(),
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::increment_input_uses::<StructGetOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_struct_set_op_optional_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> *mut StructSetOp {
        let op = StructSetOp::make(
            this,
            args.to_wasm_struct_union_v(),
            args_2.to_any_v(),
            OptionalV::<EagerFrameState>::from_index(args_3),
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
        Self::increment_input_uses::<StructSetOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_struct_set_op_eager_frame_state(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV<EagerFrameState>,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> *mut StructSetOp {
        let op = StructSetOp::make(
            this,
            args.to_wasm_struct_union_v(),
            args_2.to_any_v(),
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
        Self::increment_input_uses::<StructSetOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_tail_call_op_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> *mut TailCallOp {
        let op = TailCallOp::make(this, args.base, args_2.to_op_index_vector(), args_3);
        Self::increment_input_uses::<TailCallOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_tail_call_op_shadowy_op_index_vector_wrapper(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndexVectorWrapper,
        args_3: *const TSCallDescriptor,
    ) -> *mut TailCallOp {
        let op = TailCallOp::make(this, args.base, args_2.to_op_index_vector(), args_3);
        Self::increment_input_uses::<TailCallOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_trap_if_op_optional_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> *mut TrapIfOp {
        let op =
            TrapIfOp::make(this, args.to_word32_v(), OptionalV::<EagerFrameState>::from_index(args_2), args_3, args_4);
        Self::increment_input_uses::<TrapIfOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_trap_if_op_eager_frame_state(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<EagerFrameState>,
        args_3: bool,
        args_4: TrapId,
    ) -> *mut TrapIfOp {
        let op = TrapIfOp::make(this, args.to_word32_v(), args_2, args_3, args_4);
        Self::increment_input_uses::<TrapIfOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_wasm_trap_op_optional_op_index(
        this: *mut Self,
        args: OptionalOpIndex,
        args_2: TrapId,
    ) -> *mut WasmTrapOp {
        let op = WasmTrapOp::make(this, OptionalV::<EagerFrameState>::from_index(args), args_2);
        Self::increment_input_uses::<WasmTrapOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_wasm_trap_op_eager_frame_state(
        this: *mut Self,
        args: OptionalV<EagerFrameState>,
        args_2: TrapId,
    ) -> *mut WasmTrapOp {
        let op = WasmTrapOp::make(this, args, args_2);
        Self::increment_input_uses::<WasmTrapOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_wasm_type_cast_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> *mut WasmTypeCastOp {
        let op = WasmTypeCastOp::make(
            this,
            args.to_object_v(),
            OptionalV::<Map>::from_index(args_2),
            OptionalV::<EagerFrameState>::from_index(args_3),
            args_4,
        );
        Self::increment_input_uses::<WasmTypeCastOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_wasm_type_check_op_optional_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> *mut WasmTypeCheckOp {
        let op = WasmTypeCheckOp::make(this, args.to_object_v(), OptionalV::<Map>::from_index(args_2), args_3);
        Self::increment_input_uses::<WasmTypeCheckOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_wasm_type_check_op_map(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<Map>,
        args_3: WasmTypeCheckConfig,
    ) -> *mut WasmTypeCheckOp {
        let op = WasmTypeCheckOp::make(this, args.to_object_v(), args_2, args_3);
        Self::increment_input_uses::<WasmTypeCheckOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn add_word_binop_deopt_on_overflow_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> *mut WordBinopDeoptOnOverflowOp {
        let op = FixedArityOperationT::<3, WordBinopDeoptOnOverflowOp>::make_3::<
            ShadowyOpIndex,
            WordBinopDeoptOnOverflowOpKind,
            WordRepresentation,
            FeedbackSource,
            CheckForMinusZeroMode,
        >(this, args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::increment_input_uses_5::<WordBinopDeoptOnOverflowOp>(this, op);
        op
    }

    #[inline]
    pub unsafe fn replace_dead_op(this: *mut Self, replaced: OpIndex) {
        let old_op = Self::get_mut(this, replaced) as *const Operation;
        Self::decrement_input_uses(this, old_op);
        let new_op: *mut DeadOp = {
            let _replace_scope = rt::scoped(ReplaceScope::new(&raw mut (*this).operations, replaced));
            FixedArityOperationT::<0, DeadOp>::make_2(this)
        };
        Self::increment_input_uses_3::<DeadOp>(this, new_op);
    }

    #[inline]
    pub unsafe fn replace_goto_op(this: *mut Self, replaced: OpIndex, args: *mut Block, args_3: bool) {
        let old_op = Self::get_mut(this, replaced) as *const Operation;
        Self::decrement_input_uses(this, old_op);
        let old_uses = (*old_op).saturated_use_count;
        let new_op: *mut GotoOp = {
            let _replace_scope = rt::scoped(ReplaceScope::new(&raw mut (*this).operations, replaced));
            FixedArityOperationT::<0, GotoOp>::make::<*mut Block, bool>(this, args, args_3)
        };
        (*(new_op as *mut Operation)).saturated_use_count = old_uses;
        Self::increment_input_uses_3::<GotoOp>(this, new_op);
    }

    #[inline(always)]
    pub unsafe fn new_loop_header(this: *mut Self, origin: *const Block) -> *mut Block {
        Self::new_block_block_kind(this, BlockKind::LoopHeader, origin)
    }

    #[inline(always)]
    pub unsafe fn new_block(this: *mut Self, origin: *const Block) -> *mut Block {
        Self::new_block_block_kind(this, BlockKind::Merge, origin)
    }

    #[inline(always)]
    pub unsafe fn new_block_unchecked(this: *mut Self, kind: BlockKind, origin: *const Block) -> *mut Block {
        let v = (*this).next_block;
        (*this).next_block = v.wrapping_add(1);
        let result = *(*this).all_blocks.index(v);
        rt::new_at(result, Block::new(kind));
        if !origin.is_null() {
            Block::set_pgo_execution_count(result, Block::pgo_execution_count(origin));
        }
        Block::set_origin(result, origin);
        result
    }

    #[inline(always)]
    pub unsafe fn new_block_block_kind(this: *mut Self, kind: BlockKind, origin: *const Block) -> *mut Block {
        if (*this).next_block == (*this).all_blocks.size() {
            return Self::grow_and_new_block(this, kind, origin);
        }
        Self::new_block_unchecked(this, kind, origin)
    }

    #[inline(always)]
    pub unsafe fn add_with_block(this: *mut Self, block: *mut Block) -> bool {
        if !ZoneVector::<*mut Block>::empty(&raw const (*this).bound_blocks) && !Block::has_predecessors(block) {
            return false;
        }
        (*block).begin = Self::next_operation_index(this);
        (*block).index = Self::next_block_index(this);
        ZoneVector::<*mut Block>::push_back(&raw mut (*this).bound_blocks, &raw const block);
        let depth = Block::compute_dominator(block);
        (*this).dominator_tree_depth = (*this).dominator_tree_depth.max(depth);
        (*this).max_merge_pred_count = (*this).max_merge_pred_count.max(Block::predecessor_count(block) as u32);
        true
    }

    #[inline]
    pub unsafe fn finalize(this: *mut Self, block: *mut Block) {
        (*block).end = Self::next_operation_index(this);
        // Upading mapping from Operations to Blocks for the Operations in {block}.
        let range = Self::operations(this, block);
        let mut begin = iterator_range::<OperationIterator<*mut Self>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*mut Self>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*mut Self>::deref(&raw mut begin) as *const Operation;
            Self::set_block_of(this, Block::index(block), Self::index(this, op));
            OperationIterator::<*mut Self>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn turn_loop_into_merge(this: *mut Self, loop_: *mut Block) {
        (*loop_).kind = BlockKind::Merge;
        let range = Self::operations(this, loop_);
        let mut begin = iterator_range::<OperationIterator<*mut Self>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*mut Self>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*mut Self>::deref(&raw mut begin);
            let pending_phi =
                Operation::try_cast_mut::<PendingLoopPhiOp, { OperationT::<PendingLoopPhiOp>::OPCODE as u8 }>(op);
            if !pending_phi.is_null() {
                Self::replace::<RegisterRepresentation>(
                    this,
                    Self::index(this, &raw const (*pending_phi).base.base.base),
                    vector_of_initializer_list::<OpIndex>(initializer_list::<OpIndex> {
                        __begin: &[PendingLoopPhiOp::first(pending_phi)] as *const [OpIndex; 1] as *const OpIndex,
                        __size: 1,
                    }),
                    (*pending_phi).rep,
                );
            }
            OperationIterator::<*mut Self>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn next_operation_index(this: *const Self) -> OpIndex { Self::end_index(this) }

    #[inline]
    pub unsafe fn next_block_index(this: *const Self) -> BlockIndex {
        BlockIndex::with_id(ZoneVector::<*mut Block>::size(&raw const (*this).bound_blocks) as u32)
    }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { (*this).graph_zone }

    #[inline]
    pub unsafe fn block_count(this: *const Self) -> u32 {
        ZoneVector::<*mut Block>::size(&raw const (*this).bound_blocks) as u32
    }

    #[inline]
    pub unsafe fn op_id_count(this: *const Self) -> u32 {
        ((OperationBuffer::size(&raw const (*this).operations) as usize + (SLOTS_PER_ID - 1)) / SLOTS_PER_ID) as u32
    }

    #[inline]
    pub unsafe fn number_of_operations_for_debugging(this: *const Self) -> u32 {
        let mut number_of_operations: u32 = 0;
        let range = Self::all_operations_const(this);
        let mut begin = iterator_range::<OperationIterator<*const Self>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Self>>::end_2(&raw const range);
        while begin.ne(end) {
            number_of_operations = number_of_operations.wrapping_add(1);
            OperationIterator::<*const Self>::inc(&raw mut begin);
        }
        number_of_operations
    }

    #[inline]
    pub unsafe fn op_id_capacity(this: *const Self) -> u32 {
        (OperationBuffer::capacity(&raw const (*this).operations) as usize / SLOTS_PER_ID) as u32
    }

    #[inline]
    pub unsafe fn begin_index(this: *const Self) -> OpIndex {
        let begin = OperationBuffer::begin_index(&raw const (*this).operations);
        begin
    }

    #[inline]
    pub unsafe fn end_index(this: *const Self) -> OpIndex {
        let end = OperationBuffer::end_index(&raw const (*this).operations);
        end
    }

    #[inline]
    pub unsafe fn all_operations(this: *mut Self) -> iterator_range<OperationIterator<*mut Self>> {
        Self::operations_op_index_mut(this, Self::begin_index(this), Self::end_index(this))
    }

    #[inline]
    pub unsafe fn all_operations_const(this: *const Self) -> iterator_range<OperationIterator<*const Self>> {
        Self::operations_op_index(this, Self::begin_index(this), Self::end_index(this))
    }

    #[inline]
    pub unsafe fn all_operation_indices(this: *const Self) -> iterator_range<OpIndexIterator> {
        Self::operation_indices_op_index(this, Self::begin_index(this), Self::end_index(this))
    }

    #[inline]
    pub unsafe fn operations(this: *mut Self, block: *const Block) -> iterator_range<OperationIterator<*mut Self>> {
        Self::operations_op_index_mut(this, (*block).begin, (*block).end)
    }

    #[inline]
    pub unsafe fn operations_const(
        this: *const Self,
        block: *const Block,
    ) -> iterator_range<OperationIterator<*const Self>> {
        Self::operations_op_index(this, (*block).begin, (*block).end)
    }

    #[inline]
    pub unsafe fn operation_indices(this: *const Self, block: *const Block) -> iterator_range<OpIndexIterator> {
        Self::operation_indices_op_index(this, (*block).begin, (*block).end)
    }

    #[inline]
    pub unsafe fn operations_op_index(
        this: *const Self,
        begin: OpIndex,
        end: OpIndex,
    ) -> iterator_range<OperationIterator<*const Self>> {
        iterator_range::<OperationIterator<*const Self>>::with_begin(
            OperationIterator::<*const Self>::new(begin, this),
            OperationIterator::<*const Self>::new(end, this),
        )
    }

    #[inline]
    pub unsafe fn operations_op_index_mut(
        this: *mut Self,
        begin: OpIndex,
        end: OpIndex,
    ) -> iterator_range<OperationIterator<*mut Self>> {
        iterator_range::<OperationIterator<*mut Self>>::with_begin(
            OperationIterator::<*mut Self>::new(begin, this),
            OperationIterator::<*mut Self>::new(end, this),
        )
    }

    #[inline]
    pub unsafe fn operation_indices_op_index(
        this: *const Self,
        begin: OpIndex,
        end: OpIndex,
    ) -> iterator_range<OpIndexIterator> {
        iterator_range::<OpIndexIterator>::with_begin(
            OpIndexIterator::new(begin, this),
            OpIndexIterator::new(end, this),
        )
    }

    #[inline]
    pub unsafe fn blocks(this: *mut Self) -> iterator_range<DerefPtrIterator<*mut Block>> {
        iterator_range::<DerefPtrIterator<*mut Block>>::with_begin(
            DerefPtrIterator::<*mut Block>::new(ZoneVector::<*mut Block>::data(&raw mut (*this).bound_blocks)),
            DerefPtrIterator::<*mut Block>::new(
                ZoneVector::<*mut Block>::data(&raw mut (*this).bound_blocks)
                    .add(ZoneVector::<*mut Block>::size(&raw const (*this).bound_blocks)),
            ),
        )
    }

    #[inline]
    pub unsafe fn blocks_const(this: *const Self) -> iterator_range<DerefPtrIterator<*const Block>> {
        iterator_range::<DerefPtrIterator<*const Block>>::with_begin(
            DerefPtrIterator::<*const Block>::new(
                ZoneVector::<*mut Block>::data_const(&raw const (*this).bound_blocks) as *const *const Block,
            ),
            DerefPtrIterator::<*const Block>::new(
                ZoneVector::<*mut Block>::data_const(&raw const (*this).bound_blocks)
                    .add(ZoneVector::<*mut Block>::size(&raw const (*this).bound_blocks))
                    as *const *const Block,
            ),
        )
    }

    #[inline]
    pub unsafe fn blocks_vector(this: *const Self) -> *const ZoneVector<*mut Block> { &raw const (*this).bound_blocks }

    #[inline]
    pub unsafe fn is_loop_backedge(this: *const Self, op: *const GotoOp) -> bool {
        Block::begin((*op).destination).le(Self::index(this, &raw const (*op).base.base.base))
    }

    #[inline]
    pub unsafe fn source_positions(this: *const Self) -> *const GrowingOpIndexSidetable<SourcePosition> {
        &raw const (*this).source_positions
    }

    #[inline]
    pub unsafe fn source_positions_mut(this: *mut Self) -> *mut GrowingOpIndexSidetable<SourcePosition> {
        &raw mut (*this).source_positions
    }

    #[inline]
    pub unsafe fn operation_origins(this: *mut Self) -> *mut GrowingOpIndexSidetable<OpIndex> {
        &raw mut (*this).operation_origins
    }

    #[inline]
    pub unsafe fn dominator_tree_depth(this: *const Self) -> u32 { (*this).dominator_tree_depth }

    #[inline]
    pub unsafe fn max_merge_pred_count(this: *const Self) -> u32 { (*this).max_merge_pred_count }

    #[inline]
    pub unsafe fn operation_types(this: *const Self) -> *const GrowingOpIndexSidetable<Type> {
        &raw const (*this).operation_types
    }

    #[inline]
    pub unsafe fn operation_types_mut(this: *mut Self) -> *mut GrowingOpIndexSidetable<Type> {
        &raw mut (*this).operation_types
    }

    #[inline]
    pub unsafe fn reorder_blocks(this: *mut Self, permutation: Vector<u32>) {
        ZoneVector::<*mut Block>::resize(
            &raw mut (*this).block_permutation,
            ZoneVector::<*mut Block>::size(&raw const (*this).bound_blocks),
        );
        swap_ref_6::<ZoneVector<*mut Block>>(&raw mut (*this).block_permutation, &raw mut (*this).bound_blocks);
        for i in 0..permutation.size() {
            *ZoneVector::<*mut Block>::index(&raw mut (*this).bound_blocks, i) =
                *ZoneVector::<*mut Block>::index(&raw mut (*this).block_permutation, *permutation.index(i) as usize);
            (**ZoneVector::<*mut Block>::index(&raw mut (*this).bound_blocks, i)).index = BlockIndex::with_id(i as u32);
        }
    }

    #[inline]
    pub unsafe fn get_or_create_companion(this: *mut Self) -> *mut Self {
        if (*this).companion.is_null() {
            (*this).companion = Zone::make_graph_zone(
                (*this).graph_zone,
                (*this).graph_zone,
                (*this).origin,
                OperationBuffer::size(&raw const (*this).operations) as usize,
            );
        }
        (*this).companion
    }

    /// Swap the graph with its companion graph to turn the output of one phase
    /// into the input of the next phase.
    #[inline]
    pub unsafe fn swap_with_companion(this: *mut Self) {
        let companion = Self::get_or_create_companion(this);
        swap_ref::<OperationBuffer>(&raw mut (*this).operations, &raw mut (*companion).operations);
        swap_ref_6::<ZoneVector<*mut Block>>(&raw mut (*this).bound_blocks, &raw mut (*companion).bound_blocks);
        swap_ref::<Vector<*mut Block>>(&raw mut (*this).all_blocks, &raw mut (*companion).all_blocks);
        swap_ref::<usize>(&raw mut (*this).next_block, &raw mut (*companion).next_block);
        swap_ref_6::<ZoneVector<*mut Block>>(
            &raw mut (*this).block_permutation,
            &raw mut (*companion).block_permutation,
        );
        swap_ref::<*mut Zone>(&raw mut (*this).graph_zone, &raw mut (*companion).graph_zone);
        swap_ref::<u32>(&raw mut (*this).max_merge_pred_count, &raw mut (*companion).max_merge_pred_count);
        GrowingOpIndexSidetable::<BlockIndex>::swap_data(
            &raw mut (*this).op_to_block,
            &raw mut (*companion).op_to_block,
        );
        GrowingOpIndexSidetable::<SourcePosition>::swap_data(
            &raw mut (*this).source_positions,
            &raw mut (*companion).source_positions,
        );
        GrowingOpIndexSidetable::<OpIndex>::swap_data(
            &raw mut (*this).operation_origins,
            &raw mut (*companion).operation_origins,
        );
        GrowingOpIndexSidetable::<Type>::swap_data(
            &raw mut (*this).operation_types,
            &raw mut (*companion).operation_types,
        );
        // Reseting phase-specific fields.
        (*this).loop_unrolling_analyzer = std::ptr::null_mut::<LoopUnrollingAnalyzer>();
        RawHashSetU32ZoneAllocator::clear::<true>(&raw mut (*this).stack_checks_to_remove.base.base);
    }

    #[inline]
    pub unsafe fn set_loop_unrolling_analyzer(this: *mut Self, loop_unrolling_analyzer: *mut LoopUnrollingAnalyzer) {
        (*this).loop_unrolling_analyzer = loop_unrolling_analyzer;
    }

    #[inline]
    pub unsafe fn loop_unrolling_analyzer(this: *const Self) -> *mut LoopUnrollingAnalyzer {
        (*this).loop_unrolling_analyzer
    }

    #[inline]
    pub unsafe fn stack_checks_to_remove(this: *mut Self) -> *mut ZoneAbslFlatHashSetU32 {
        &raw mut (*this).stack_checks_to_remove
    }

    #[inline]
    pub unsafe fn stack_checks_to_remove_const(this: *const Self) -> *const ZoneAbslFlatHashSetU32 {
        &raw const (*this).stack_checks_to_remove
    }

    #[inline]
    pub unsafe fn has_profile(this: *const Self) -> bool { (*this).has_profile }

    #[inline]
    pub unsafe fn set_has_profile(this: *mut Self) { (*this).has_profile = true; }

    #[inline]
    pub unsafe fn increment_input_uses_make_tuple_op(this: *mut Self, op: *const MakeTupleOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
    }

    #[inline]
    pub unsafe fn increment_input_uses_string_locale_compare_intl_op(
        this: *mut Self,
        op: *const StringLocaleCompareIntlOp,
    ) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range = OperationT::<StringLocaleCompareIntlOp>::inputs_const_string_locale_compare_intl_op(
            op as *const OperationT<StringLocaleCompareIntlOp>,
        );
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::incr(&raw mut (*Self::get_mut(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn decrement_input_uses(this: *mut Self, op: *const Operation) {
        // Avoid underflow since synthetic MakeTupleOp inputs are not use-counted.
        if Operation::is::<{ OperationT::<MakeTupleOp>::OPCODE as u8 }>(op) {
            return;
        }
        let range = Operation::inputs(op);
        for input in rt::values(range.begin(), range.end()) {
            SaturatedUint8::decr(&raw mut (*Self::get_mut(this, input)).saturated_use_count);
        }
    }

    /// Allocates pointer-stable storage for new blocks, and pushes the pointers
    /// to that storage to `bound_blocks`. Initialization of the blocks is defered
    /// to when they are actually constructed in `NewBlocks`.
    #[inline(never)]
    pub unsafe fn allocate_new_blocks(this: *mut Self) {
        let min_capacity: usize = 32;
        let next_capacity = min_capacity.max((*this).all_blocks.size().wrapping_mul(2));
        let new_block_count = next_capacity.wrapping_sub((*this).all_blocks.size());
        let block_storage = Zone::allocate_vector::<Block>((*this).graph_zone, new_block_count);
        let new_all_blocks = Zone::allocate_vector::<*mut Block>((*this).graph_zone, next_capacity);
        copy::<*mut *mut Block, *mut *mut Block, *mut *mut Block>(
            (*this).all_blocks.begin(),
            (*this).all_blocks.end(),
            new_all_blocks.begin(),
        );
        let insert_begin = new_all_blocks.begin().add((*this).all_blocks.size());
        for i in 0..new_block_count {
            *insert_begin.add(i) = block_storage.index(i);
        }
        let old_all_blocks = (*this).all_blocks;
        (*this).all_blocks = new_all_blocks;
        if !old_all_blocks.empty() {
            Zone::delete_array((*this).graph_zone, old_all_blocks.data(), old_all_blocks.length() as usize);
        }
        // Eventually most new blocks will be bound anyway, so pre-allocate as well.
        ZoneVector::<*mut Block>::reserve(&raw mut (*this).bound_blocks, (*this).all_blocks.size());
    }

    #[inline(never)]
    pub unsafe fn grow_and_new_block(this: *mut Self, kind: BlockKind, origin: *const Block) -> *mut Block {
        Self::allocate_new_blocks(this);
        Self::new_block_unchecked(this, kind, origin)
    }
}

impl Call<OpIndex, *const Block, bool> for GraphBlockOfClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: OpIndex, b: *const Block) -> bool {
        GraphBlockOfClosure::call(this, value, b)
    }
}

impl Call<OpIndex, *const Block, bool> for GraphBlockOfClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: OpIndex, b: *const Block) -> bool {
        GraphBlockOfClosure_2::call(this, value, b)
    }
}

pub trait Add_5<Args0, Op>: Sized {
    unsafe fn add(this: *mut Graph, args: Args0) -> *mut Op;
}

pub trait Add_2<Args0, Args1, Args2, Op>: Sized {
    unsafe fn add(this: *mut Graph, args: Args0, args_2: Args1, args_3: Args2) -> *mut Op;
}

pub trait Add<Args0, Args1, Op>: Sized {
    unsafe fn add(this: *mut Graph, args: Args0, args_2: Args1) -> *mut Op;
}

pub trait Add_7<Args1, Args2, Args3, Args4, Args5, Args6, Args7, Op>: Sized {
    unsafe fn add(
        this: *mut Graph,
        args: ShadowyOpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
        args_8: Args7,
    ) -> *mut Op;
}

pub trait Add_6<Args2, Args3, Args4, Args5, Op>: Sized {
    unsafe fn add(
        this: *mut Graph,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
    ) -> *mut Op;
}

pub trait Add_4<Args1, Args2, Args3, Op>: Sized {
    unsafe fn add(this: *mut Graph, args: ShadowyOpIndex, args_2: Args1, args_3: Args2, args_4: Args3) -> *mut Op;
}

pub trait Add_8<Args2, Args3, Args4, Args5, Args6, Args7, Args8, Op>: Sized {
    unsafe fn add(
        this: *mut Graph,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
        args_8: Args7,
        args_9: Args8,
    ) -> *mut Op;
}

pub trait Add_3<Args1, Args2, Args3, Args4, Op>: Sized {
    unsafe fn add(
        this: *mut Graph,
        args: ShadowyOpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
    ) -> *mut Op;
}

pub trait Add_9<Args1, Args2, Args3, Args4, Args5, Args6, Op>: Sized {
    unsafe fn add(
        this: *mut Graph,
        args: ShadowyOpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
    ) -> *mut Op;
}

pub trait Add_10<Args2>: Sized {
    unsafe fn add(
        this: *mut Graph,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Args2,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> *mut StructSetOp;
}

impl Add_5<ShadowyOpIndex, AbortCSADcheckOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex) -> *mut AbortCSADcheckOp {
        Graph::add_shadowy_op_index::<AbortCSADcheckOp>(this, args)
    }
}

impl Add_5<ShadowyOpIndex, StringAsWtf16Op> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex) -> *mut StringAsWtf16Op {
        Graph::add_shadowy_op_index::<StringAsWtf16Op>(this, args)
    }
}

impl Add_5<ShadowyOpIndex, StringLengthOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex) -> *mut StringLengthOp {
        Graph::add_shadowy_op_index::<StringLengthOp>(this, args)
    }
}

impl Add_2<ShadowyOpIndex, AllocationType, AllocationAlignment, AllocateOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> *mut AllocateOp {
        Graph::add_shadowy_op_index_9::<AllocationType, AllocationAlignment, AllocateOp>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, StrongAlias<SharedFlagTag, bool>, bool, AnyConvertExternOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: StrongAlias<SharedFlagTag, bool>,
        args_3: bool,
    ) -> *mut AnyConvertExternOp {
        Graph::add_shadowy_op_index_9::<StrongAlias<SharedFlagTag, bool>, bool, AnyConvertExternOp>(
            this, args, args_2, args_3,
        )
    }
}

impl
    Add_2<
        ShadowyOpIndex,
        ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        ConvertJSPrimitiveToUntaggedOpInputAssumptions,
        ConvertJSPrimitiveToUntaggedOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> *mut ConvertJSPrimitiveToUntaggedOp {
        Graph::add_shadowy_op_index_9::<
            ConvertJSPrimitiveToUntaggedOpUntaggedKind,
            ConvertJSPrimitiveToUntaggedOpInputAssumptions,
            ConvertJSPrimitiveToUntaggedOp,
        >(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, ConvertOpKind, ConvertOpKind, ConvertOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> *mut ConvertOp {
        Graph::add_shadowy_op_index_9::<ConvertOpKind, ConvertOpKind, ConvertOp>(this, args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy> Add_2<ShadowyOpIndex, T, FloatRepresentation, U> for Graph
where
    OperationT<U>: Make_2<ShadowyOpIndex, T, FloatRepresentation, U>,
    FixedArityOperationT<1, U>: InputCount_2,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: T, args_3: FloatRepresentation) -> *mut U {
        Graph::add_shadowy_op_index_9::<T, FloatRepresentation, U>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, CreateArgumentsType, i32, NewArgumentsElementsOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> *mut NewArgumentsElementsOp {
        Graph::add_shadowy_op_index_9::<CreateArgumentsType, i32, NewArgumentsElementsOp>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, NewArrayOpKind, AllocationType, NewArrayOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> *mut NewArrayOp {
        Graph::add_shadowy_op_index_9::<NewArrayOpKind, AllocationType, NewArrayOp>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, ObjectIsOpKind, ObjectIsOpInputAssumptions, ObjectIsOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> *mut ObjectIsOp {
        Graph::add_shadowy_op_index_9::<ObjectIsOpKind, ObjectIsOpInputAssumptions, ObjectIsOp>(
            this, args, args_2, args_3,
        )
    }
}

impl<T: Copy, U: Copy> Add_2<ShadowyOpIndex, T, WordRepresentation, U> for Graph
where
    U: Construct_10<T>,
    FixedArityOperationT<1, U>: InputCount_2,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: T, args_3: WordRepresentation) -> *mut U {
        Graph::add_shadowy_op_index_9::<T, WordRepresentation, U>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, u16, RegisterRepresentation, ProjectionOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> *mut ProjectionOp {
        Graph::add_shadowy_op_index_9::<u16, RegisterRepresentation, ProjectionOp>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, Simd128ExtractLaneOpKind, u8, Simd128ExtractLaneOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> *mut Simd128ExtractLaneOp {
        Graph::add_shadowy_op_index_9::<Simd128ExtractLaneOpKind, u8, Simd128ExtractLaneOp>(this, args, args_2, args_3)
    }
}

impl
    Add_2<
        ShadowyOpIndex,
        TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        TruncateJSPrimitiveToUntaggedOpInputAssumptions,
        TruncateJSPrimitiveToUntaggedOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> *mut TruncateJSPrimitiveToUntaggedOp {
        Graph::add_shadowy_op_index_9::<
            TruncateJSPrimitiveToUntaggedOpUntaggedKind,
            TruncateJSPrimitiveToUntaggedOpInputAssumptions,
            TruncateJSPrimitiveToUntaggedOp,
        >(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, *const StructType, ModuleTypeIndex, WasmAllocateStructOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> *mut WasmAllocateStructOp {
        Graph::add_shadowy_op_index_9::<*const StructType, ModuleTypeIndex, WasmAllocateStructOp>(
            this, args, args_2, args_3,
        )
    }
}

impl Add<ArgumentsLengthOpKind, i32, ArgumentsLengthOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ArgumentsLengthOpKind, args_2: i32) -> *mut ArgumentsLengthOp {
        Graph::add_2::<ArgumentsLengthOpKind, i32, ArgumentsLengthOp>(this, args, args_2)
    }
}

impl Add<ConstantOpKind, u32, ConstantOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ConstantOpKind, args_2: u32) -> *mut ConstantOp {
        Graph::add_2::<ConstantOpKind, u32, ConstantOp>(this, args, args_2)
    }
}

impl Add<ConstantOpKind, usize, ConstantOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ConstantOpKind, args_2: usize) -> *mut ConstantOp {
        Graph::add_2::<ConstantOpKind, usize, ConstantOp>(this, args, args_2)
    }
}

impl Add<ConstantOpKind, ExternalReference, ConstantOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ConstantOpKind, args_2: ExternalReference) -> *mut ConstantOp {
        Graph::add_2::<ConstantOpKind, ExternalReference, ConstantOp>(this, args, args_2)
    }
}

impl Add<ConstantOpKind, Float32, ConstantOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ConstantOpKind, args_2: Float32) -> *mut ConstantOp {
        Graph::add_2::<ConstantOpKind, Float32, ConstantOp>(this, args, args_2)
    }
}

impl Add<ConstantOpKind, Float64, ConstantOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ConstantOpKind, args_2: Float64) -> *mut ConstantOp {
        Graph::add_2::<ConstantOpKind, Float64, ConstantOp>(this, args, args_2)
    }
}

impl Add<ConstantOpKind, Handle<HeapObject>, ConstantOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ConstantOpKind, args_2: Handle<HeapObject>) -> *mut ConstantOp {
        Graph::add_2::<ConstantOpKind, Handle<HeapObject>, ConstantOp>(this, args, args_2)
    }
}

impl Add<ConstantOpKind, TaggedSmi, ConstantOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ConstantOpKind, args_2: TaggedSmi) -> *mut ConstantOp {
        Graph::add_2::<ConstantOpKind, TaggedSmi, ConstantOp>(this, args, args_2)
    }
}

impl Add<ConstantOpKind, ConstantOpStorage, ConstantOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ConstantOpKind, args_2: ConstantOpStorage) -> *mut ConstantOp {
        Graph::add_2::<ConstantOpKind, ConstantOpStorage, ConstantOp>(this, args, args_2)
    }
}

impl Add<*mut Block, bool, GotoOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: *mut Block, args_2: bool) -> *mut GotoOp {
        Graph::add_2::<*mut Block, bool, GotoOp>(this, args, args_2)
    }
}

impl
    Add_7<
        ShadowyOpIndex,
        ShadowyOpIndex,
        OptionalOpIndex,
        AtomicRMWOpBinOp,
        ValueType,
        StrongAlias<SharedFlagTag, bool>,
        AtomicMemoryOrder,
        ArrayAtomicRMWOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: StrongAlias<SharedFlagTag, bool>,
        args_8: AtomicMemoryOrder,
    ) -> *mut ArrayAtomicRMWOp {
        Graph::add_array_atomic_rmw_op_optional_op_index(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl
    Add_7<
        ShadowyOpIndex,
        ShadowyOpIndex,
        OptionalV<Any>,
        AtomicRMWOpBinOp,
        ValueType,
        StrongAlias<SharedFlagTag, bool>,
        AtomicMemoryOrder,
        ArrayAtomicRMWOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: OptionalV<Any>,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: StrongAlias<SharedFlagTag, bool>,
        args_8: AtomicMemoryOrder,
    ) -> *mut ArrayAtomicRMWOp {
        Graph::add_array_atomic_rmw_op_any(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl Add_6<*const ArrayType, bool, optional<u8>, StrongAlias<SharedFlagTag, bool>, ArrayGetOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional<u8>,
        args_6: StrongAlias<SharedFlagTag, bool>,
    ) -> *mut ArrayGetOp {
        Graph::add_5::<*const ArrayType, bool, optional<u8>, StrongAlias<SharedFlagTag, bool>, ArrayGetOp>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl
    Add_6<
        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        CheckForMinusZeroMode,
        FeedbackSource,
        ConvertJSPrimitiveToUntaggedOrDeoptOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> *mut ConvertJSPrimitiveToUntaggedOrDeoptOp {
        Graph::add_5::<
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
            CheckForMinusZeroMode,
            FeedbackSource,
            ConvertJSPrimitiveToUntaggedOrDeoptOp,
        >(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl Add_4<OptionalOpIndex, CheckForNull, StrongAlias<SharedFlagTag, bool>, ArrayLengthOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: StrongAlias<SharedFlagTag, bool>,
    ) -> *mut ArrayLengthOp {
        Graph::add_array_length_op_optional_op_index(this, args, args_2, args_3, args_4)
    }
}

impl Add_4<OptionalV<EagerFrameState>, CheckForNull, StrongAlias<SharedFlagTag, bool>, ArrayLengthOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<EagerFrameState>,
        args_3: CheckForNull,
        args_4: StrongAlias<SharedFlagTag, bool>,
    ) -> *mut ArrayLengthOp {
        Graph::add_array_length_op_eager_frame_state(this, args, args_2, args_3, args_4)
    }
}

impl
    Add_7<
        ShadowyOpIndex,
        ShadowyOpIndex,
        ValueType,
        StrongAlias<SharedFlagTag, bool>,
        optional<u8>,
        WriteBarrierKind,
        ArraySetOpKind,
        ArraySetOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ValueType,
        args_5: StrongAlias<SharedFlagTag, bool>,
        args_6: optional<u8>,
        args_7: WriteBarrierKind,
        args_8: ArraySetOpKind,
    ) -> *mut ArraySetOp {
        Graph::add_shadowy_op_index_4::<
            ValueType,
            StrongAlias<SharedFlagTag, bool>,
            optional<u8>,
            WriteBarrierKind,
            ArraySetOpKind,
            ArraySetOp,
        >(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl Add_7<ShadowyOpIndex, ShadowyOpIndex, Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32, Simd128LaneMemoryOp>
    for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Simd128LaneMemoryOpMode,
        args_5: LoadOpKind,
        args_6: LaneKind,
        args_7: u8,
        args_8: i32,
    ) -> *mut Simd128LaneMemoryOp {
        Graph::add_shadowy_op_index_4::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32, Simd128LaneMemoryOp>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl Add_4<OptionalOpIndex, ValueType, TrapId, AssertNotNullOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> *mut AssertNotNullOp {
        Graph::add_assert_not_null_op(this, args, args_2, args_3, args_4)
    }
}

impl Add_4<OptionalV<EagerFrameState>, ValueType, TrapId, AssertNotNullOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<EagerFrameState>,
        args_3: ValueType,
        args_4: TrapId,
    ) -> *mut AssertNotNullOp {
        Graph::add_optional_v::<EagerFrameState, ValueType, TrapId, AssertNotNullOp>(this, args, args_2, args_3, args_4)
    }
}

impl Add_4<OptionalV<Map>, OptionalV<EagerFrameState>, WasmTypeCheckConfig, WasmTypeCastOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<Map>,
        args_3: OptionalV<EagerFrameState>,
        args_4: WasmTypeCheckConfig,
    ) -> *mut WasmTypeCastOp {
        Graph::add_optional_v::<Map, OptionalV<EagerFrameState>, WasmTypeCheckConfig, WasmTypeCastOp>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Add<ShadowyOpIndex, ZoneCompactSet<MapRef>, AssumeMapOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: ZoneCompactSet<MapRef>) -> *mut AssumeMapOp {
        Graph::add_3::<ZoneCompactSet<MapRef>, AssumeMapOp>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, BigIntUnaryOpKind, BigIntUnaryOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: BigIntUnaryOpKind) -> *mut BigIntUnaryOp {
        Graph::add_3::<BigIntUnaryOpKind, BigIntUnaryOp>(this, args, args_2)
    }
}

impl<T: Copy> Add<ShadowyOpIndex, u32, T> for Graph
where
    OperationT<T>: Make<ShadowyOpIndex, u32, T>,
    FixedArityOperationT<1, T>: InputCount_2,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: u32) -> *mut T {
        Graph::add_3::<u32, T>(this, args, args_2)
    }
}

impl<T: Copy, U: Copy> Add<ShadowyOpIndex, *const T, U> for Graph
where
    OperationT<U>: Make<ShadowyOpIndex, *const T, U>,
    FixedArityOperationT<1, U>: InputCount_2,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: *const T) -> *mut U {
        Graph::add_3::<*const T, U>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, DoubleArrayMinMaxOpKind, DoubleArrayMinMaxOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: DoubleArrayMinMaxOpKind) -> *mut DoubleArrayMinMaxOp {
        Graph::add_3::<DoubleArrayMinMaxOpKind, DoubleArrayMinMaxOp>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, bool, ExternConvertAnyOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: bool) -> *mut ExternConvertAnyOp {
        Graph::add_3::<bool, ExternConvertAnyOp>(this, args, args_2)
    }
}

impl<T: Copy> Add<ShadowyOpIndex, ValueType, T> for Graph
where
    T: Construct_9<ValueType>,
    FixedArityOperationT<1, T>: InputCount_2,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: ValueType) -> *mut T {
        Graph::add_3::<ValueType, T>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, RootIndex, IsRootConstantOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: RootIndex) -> *mut IsRootConstantOp {
        Graph::add_3::<RootIndex, IsRootConstantOp>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, ExternalPointerTag, LoadExternalPointerOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: ExternalPointerTag) -> *mut LoadExternalPointerOp {
        Graph::add_3::<ExternalPointerTag, LoadExternalPointerOp>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, TagRange, LoadExternalPointerOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: TagRange) -> *mut LoadExternalPointerOp {
        Graph::add_3::<TagRange, LoadExternalPointerOp>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, RegisterRepresentation, PendingLoopPhiOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: RegisterRepresentation) -> *mut PendingLoopPhiOp {
        Graph::add_3::<RegisterRepresentation, PendingLoopPhiOp>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, FeedbackSource, PrepareForLoopOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: FeedbackSource) -> *mut PrepareForLoopOp {
        Graph::add_3::<FeedbackSource, PrepareForLoopOp>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, ModuleTypeIndex, RttCanonOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: ModuleTypeIndex) -> *mut RttCanonOp {
        Graph::add_3::<ModuleTypeIndex, RttCanonOp>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, Simd128ReduceOpKind, Simd128ReduceOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: Simd128ReduceOpKind) -> *mut Simd128ReduceOp {
        Graph::add_3::<Simd128ReduceOpKind, Simd128ReduceOp>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, Simd128SplatOpKind, Simd128SplatOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: Simd128SplatOpKind) -> *mut Simd128SplatOp {
        Graph::add_3::<Simd128SplatOpKind, Simd128SplatOp>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, Simd128TestOpKind, Simd128TestOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: Simd128TestOpKind) -> *mut Simd128TestOp {
        Graph::add_3::<Simd128TestOpKind, Simd128TestOp>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, Simd128UnaryOpKind, Simd128UnaryOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: Simd128UnaryOpKind) -> *mut Simd128UnaryOp {
        Graph::add_3::<Simd128UnaryOpKind, Simd128UnaryOp>(this, args, args_2)
    }
}

impl<T: Copy> Add<ShadowyOpIndex, u8, T> for Graph
where
    T: Construct_21,
    FixedArityOperationT<1, T>: InputCount_2,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: u8) -> *mut T {
        Graph::add_3::<u8, T>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, Simd256SplatOpKind, Simd256SplatOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: Simd256SplatOpKind) -> *mut Simd256SplatOp {
        Graph::add_3::<Simd256SplatOpKind, Simd256SplatOp>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, Simd256UnaryOpKind, Simd256UnaryOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: Simd256UnaryOpKind) -> *mut Simd256UnaryOp {
        Graph::add_3::<Simd256UnaryOpKind, Simd256UnaryOp>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, StackCheckKind, StackPointerGreaterThanOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: StackCheckKind) -> *mut StackPointerGreaterThanOp {
        Graph::add_3::<StackCheckKind, StackPointerGreaterThanOp>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, ElementsTransition, TransitionElementsKindOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: ElementsTransition) -> *mut TransitionElementsKindOp {
        Graph::add_3::<ElementsTransition, TransitionElementsKindOp>(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, ElementsKind, TypedArrayLengthOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: ElementsKind) -> *mut TypedArrayLengthOp {
        Graph::add_3::<ElementsKind, TypedArrayLengthOp>(this, args, args_2)
    }
}

impl
    Add_8<
        ShadowyOpIndex,
        OptionalOpIndex,
        AtomicRMWOpBinOp,
        RegisterRepresentation,
        MemoryRepresentation,
        MemoryAccessKind,
        RegisterRepresentation,
        AtomicRMWOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> *mut AtomicRMWOp {
        Graph::add_atomic_rmw_op_optional_op_index(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl
    Add_8<
        ShadowyOpIndex,
        ShadowyOpIndex,
        AtomicRMWOpBinOp,
        RegisterRepresentation,
        MemoryRepresentation,
        MemoryAccessKind,
        RegisterRepresentation,
        AtomicRMWOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> *mut AtomicRMWOp {
        Graph::add_atomic_rmw_op_shadowy_op_index(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl
    Add_7<
        OptionalOpIndex,
        OptionalOpIndex,
        OptionalOpIndex,
        OptionalOpIndex,
        OptionalOpIndex,
        AtomicWord32PairOpKind,
        i32,
        AtomicWord32PairOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> *mut AtomicWord32PairOp {
        Graph::add_atomic_word32_pair_op_optional_op_index(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl
    Add_7<
        OptionalV<WordWithBits<64>>,
        OptionalV<WordWithBits<32>>,
        OptionalV<WordWithBits<32>>,
        OptionalV<WordWithBits<32>>,
        OptionalV<WordWithBits<32>>,
        AtomicWord32PairOpKind,
        i32,
        AtomicWord32PairOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<WordWithBits<64>>,
        args_3: OptionalV<WordWithBits<32>>,
        args_4: OptionalV<WordWithBits<32>>,
        args_5: OptionalV<WordWithBits<32>>,
        args_6: OptionalV<WordWithBits<32>>,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> *mut AtomicWord32PairOp {
        Graph::add_atomic_word32_pair_op_word64(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl<Args3: Copy, Op: Copy> Add_4<ShadowyOpIndex, ShadowyOpIndex, Args3, Op> for Graph
where
    OperationT<Op>: Make_3<ShadowyOpIndex, ShadowyOpIndex, Args3, Op>,
    FixedArityOperationT<3, Op>: InputCount_4,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Args3,
    ) -> *mut Op {
        Graph::add_shadowy_op_index_shadowy_op_index::<Args3, Op>(this, args, args_2, args_3, args_4)
    }
}

impl Add_2<ShadowyOpIndex, ShadowyOpIndex, BigIntComparisonOpKind, BigIntComparisonOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: BigIntComparisonOpKind,
    ) -> *mut BigIntComparisonOp {
        Graph::add_shadowy_op_index_10::<BigIntComparisonOpKind, BigIntComparisonOp>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, ShadowyOpIndex, Handle<FeedbackCell>, CheckedClosureOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Handle<FeedbackCell>,
    ) -> *mut CheckedClosureOp {
        Graph::add_shadowy_op_index_10::<Handle<FeedbackCell>, CheckedClosureOp>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, ShadowyOpIndex, FindOrderedHashEntryOpKind, FindOrderedHashEntryOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> *mut FindOrderedHashEntryOp {
        Graph::add_shadowy_op_index_10::<FindOrderedHashEntryOpKind, FindOrderedHashEntryOp>(this, args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy> Add_2<ShadowyOpIndex, ShadowyOpIndex, *const T, U> for Graph
where
    OperationT<U>: Make_2<ShadowyOpIndex, ShadowyOpIndex, *const T, U>,
    FixedArityOperationT<2, U>: InputCount_3,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: *const T) -> *mut U {
        Graph::add_shadowy_op_index_10::<*const T, U>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, ShadowyOpIndex, SameValueOpMode, SameValueOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: SameValueOpMode,
    ) -> *mut SameValueOp {
        Graph::add_shadowy_op_index_10::<SameValueOpMode, SameValueOp>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, ShadowyOpIndex, Simd128BinopOpKind, Simd128BinopOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128BinopOpKind,
    ) -> *mut Simd128BinopOp {
        Graph::add_shadowy_op_index_10::<Simd128BinopOpKind, Simd128BinopOp>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, ShadowyOpIndex, Simd128ShiftOpKind, Simd128ShiftOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> *mut Simd128ShiftOp {
        Graph::add_shadowy_op_index_10::<Simd128ShiftOpKind, Simd128ShiftOp>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, ShadowyOpIndex, Simd256BinopOpKind, Simd256BinopOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd256BinopOpKind,
    ) -> *mut Simd256BinopOp {
        Graph::add_shadowy_op_index_10::<Simd256BinopOpKind, Simd256BinopOp>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, ShadowyOpIndex, Simd256ShiftOpKind, Simd256ShiftOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd256ShiftOpKind,
    ) -> *mut Simd256ShiftOp {
        Graph::add_shadowy_op_index_10::<Simd256ShiftOpKind, Simd256ShiftOp>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, ShadowyOpIndex, u8, Simd256ShufpsOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: u8) -> *mut Simd256ShufpsOp {
        Graph::add_shadowy_op_index_10::<u8, Simd256ShufpsOp>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, ShadowyOpIndex, Simd256UnpackOpKind, Simd256UnpackOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> *mut Simd256UnpackOp {
        Graph::add_shadowy_op_index_10::<Simd256UnpackOpKind, Simd256UnpackOp>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, ShadowyOpIndex, StringAtOpKind, StringAtOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: StringAtOpKind,
    ) -> *mut StringAtOp {
        Graph::add_shadowy_op_index_10::<StringAtOpKind, StringAtOp>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, ShadowyOpIndex, StringComparisonOpKind, StringComparisonOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: StringComparisonOpKind,
    ) -> *mut StringComparisonOp {
        Graph::add_shadowy_op_index_10::<StringComparisonOpKind, StringComparisonOp>(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, ShadowyOpIndex, Word64MulWideOpKind, Word64MulWideOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Word64MulWideOpKind,
    ) -> *mut Word64MulWideOp {
        Graph::add_shadowy_op_index_10::<Word64MulWideOpKind, Word64MulWideOp>(this, args, args_2, args_3)
    }
}

impl<Op: Copy> Add<ShadowyOpIndex, ShadowyOpIndex, Op> for Graph
where
    OperationT<Op>: Make<ShadowyOpIndex, ShadowyOpIndex, Op>,
    FixedArityOperationT<2, Op>: InputCount_3,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex) -> *mut Op {
        Graph::add_shadowy_op_index_2::<Op>(this, args, args_2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> Add_4<T, *mut U, V, W> for Graph
where
    OperationT<W>: Make_3<T, *mut U, V, W>,
    FixedArityOperationT<1, W>: InputCount_2,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: T, args_3: *mut U, args_4: V) -> *mut W {
        Graph::add_6::<T, *mut U, V, W>(this, args, args_2, args_3, args_4)
    }
}

impl Add_4<RegisterRepresentation, Type, bool, CheckTurboshaftTypeOfOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> *mut CheckTurboshaftTypeOfOp {
        Graph::add_6::<RegisterRepresentation, Type, bool, CheckTurboshaftTypeOfOp>(this, args, args_2, args_3, args_4)
    }
}

impl Add_4<bool, *const ConstVector<RegisterRepresentation>, OpEffects, DidntThrowOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: bool,
        args_3: *const ConstVector<RegisterRepresentation>,
        args_4: OpEffects,
    ) -> *mut DidntThrowOp {
        Graph::add_6::<bool, *const ConstVector<RegisterRepresentation>, OpEffects, DidntThrowOp>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Add_4<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind, TaggedBitcastOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> *mut TaggedBitcastOp {
        Graph::add_6::<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind, TaggedBitcastOp>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Add_4<TryChangeOpKind, FloatRepresentation, WordRepresentation, TryChangeOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> *mut TryChangeOp {
        Graph::add_6::<TryChangeOpKind, FloatRepresentation, WordRepresentation, TryChangeOp>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Add_3<OptionalV<LazyFrameState>, ShadowyOpIndexVectorWrapper, *const TSCallDescriptor, OpEffects, CallOp>
    for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<LazyFrameState>,
        args_3: ShadowyOpIndexVectorWrapper,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> *mut CallOp {
        Graph::add_call_op(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<T: Copy> Add_3<ChangeOpKind, ChangeOpAssumption, T, FloatRepresentation, ChangeOp> for Graph
where
    OperationT<ChangeOp>: Make_4<ChangeOpKind, ChangeOpAssumption, T, FloatRepresentation, ChangeOp>,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: T,
        args_5: FloatRepresentation,
    ) -> *mut ChangeOp {
        Graph::add_shadowy_op_index_6::<ChangeOpKind, ChangeOpAssumption, T, FloatRepresentation, ChangeOp>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy> Add_3<ChangeOpKind, ChangeOpAssumption, T, WordRepresentation, ChangeOp> for Graph
where
    OperationT<ChangeOp>: Make_4<ChangeOpKind, ChangeOpAssumption, T, WordRepresentation, ChangeOp>,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: T,
        args_5: WordRepresentation,
    ) -> *mut ChangeOp {
        Graph::add_shadowy_op_index_6::<ChangeOpKind, ChangeOpAssumption, T, WordRepresentation, ChangeOp>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl Add_3<ChangeOpKind, ChangeOpAssumption, RegisterRepresentation, RegisterRepresentation, ChangeOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> *mut ChangeOp {
        Graph::add_shadowy_op_index_6::<
            ChangeOpKind,
            ChangeOpAssumption,
            RegisterRepresentation,
            RegisterRepresentation,
            ChangeOp,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    Add_3<
        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        RegisterRepresentation,
        ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        CheckForMinusZeroMode,
        ConvertUntaggedToJSPrimitiveOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> *mut ConvertUntaggedToJSPrimitiveOp {
        Graph::add_shadowy_op_index_6::<
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
            RegisterRepresentation,
            ConvertUntaggedToJSPrimitiveOpInputInterpretation,
            CheckForMinusZeroMode,
            ConvertUntaggedToJSPrimitiveOp,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<T: Copy, U: Copy, V: Copy> Add_3<ShadowyOpIndex, T, U, FeedbackSource, V> for Graph
where
    OperationT<V>: Make_4<ShadowyOpIndex, T, U, FeedbackSource, V>,
    FixedArityOperationT<2, V>: InputCount_3,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: T,
        args_4: U,
        args_5: FeedbackSource,
    ) -> *mut V {
        Graph::add_shadowy_op_index_7::<T, U, FeedbackSource, V>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<T: Copy, U: Copy> Add_3<ShadowyOpIndex, LoadOpKind, T, i32, U> for Graph
where
    OperationT<U>: Make_4<ShadowyOpIndex, LoadOpKind, T, i32, U>,
    FixedArityOperationT<2, U>: InputCount_3,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: LoadOpKind,
        args_4: T,
        args_5: i32,
    ) -> *mut U {
        Graph::add_shadowy_op_index_7::<LoadOpKind, T, i32, U>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl Add_3<ShadowyOpIndex, Simd128ReplaceLaneOpKind, u8, u8, Simd128MoveLaneOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> *mut Simd128MoveLaneOp {
        Graph::add_shadowy_op_index_7::<Simd128ReplaceLaneOpKind, u8, u8, Simd128MoveLaneOp>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Op: Copy> Add_2<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, Op> for Graph
where
    OperationT<Op>: Make_2<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, Op>,
    FixedArityOperationT<3, Op>: InputCount_4,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex) -> *mut Op {
        Graph::add_shadowy_op_index_shadowy_op_index_2::<Op>(this, args, args_2, args_3)
    }
}

impl Add_9<ShadowyOpIndex, NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource, CheckHomomorphicOp>
    for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> *mut CheckHomomorphicOp {
        Graph::add_check_homomorphic_op(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl Add_6<OptionalOpIndex, ZoneCompactSet<MapRef>, Flags<CheckMapsFlag, u8>, FeedbackSource, CheckMapsOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<CheckMapsFlag, u8>,
        args_6: FeedbackSource,
    ) -> *mut CheckMapsOp {
        Graph::add_check_maps_op_optional_op_index(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl Add_6<OptionalV<Map>, ZoneCompactSet<MapRef>, Flags<CheckMapsFlag, u8>, FeedbackSource, CheckMapsOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV<Map>,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<CheckMapsFlag, u8>,
        args_6: FeedbackSource,
    ) -> *mut CheckMapsOp {
        Graph::add_check_maps_op_map(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl<T: Copy, U: Copy> Add_5<*const T, U> for Graph
where
    U: Construct_4<*const T>,
    FixedArityOperationT<0, U>: InputCount,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: *const T) -> *mut U { Graph::add_4::<*const T, U>(this, args) }
}

impl Add_5<FrameConstantOpKind, FrameConstantOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: FrameConstantOpKind) -> *mut FrameConstantOp {
        Graph::add_4::<FrameConstantOpKind, FrameConstantOp>(this, args)
    }
}

impl Add_5<AtomicMemoryOrder, MemoryBarrierOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: AtomicMemoryOrder) -> *mut MemoryBarrierOp {
        Graph::add_4::<AtomicMemoryOrder, MemoryBarrierOp>(this, args)
    }
}

impl Add_5<ValueType, NullOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ValueType) -> *mut NullOp { Graph::add_4::<ValueType, NullOp>(this, args) }
}

impl Add_5<i32, OsrValueOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: i32) -> *mut OsrValueOp { Graph::add_4::<i32, OsrValueOp>(this, args) }
}

impl Add_5<RootIndex, RootConstantOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: RootIndex) -> *mut RootConstantOp {
        Graph::add_4::<RootIndex, RootConstantOp>(this, args)
    }
}

impl Add_5<AbortReason, RuntimeAbortOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: AbortReason) -> *mut RuntimeAbortOp {
        Graph::add_4::<AbortReason, RuntimeAbortOp>(this, args)
    }
}

impl Add_5<array<u8, 16>, Simd128ConstantOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: array<u8, 16>) -> *mut Simd128ConstantOp {
        Graph::add_4::<array<u8, 16>, Simd128ConstantOp>(this, args)
    }
}

impl Add_5<usize, WasmIncCoverageCounterOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: usize) -> *mut WasmIncCoverageCounterOp {
        Graph::add_4::<usize, WasmIncCoverageCounterOp>(this, args)
    }
}

impl Add_5<JSStackCheckOpKind, WasmStackCheckOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: JSStackCheckOpKind) -> *mut WasmStackCheckOp {
        Graph::add_4::<JSStackCheckOpKind, WasmStackCheckOp>(this, args)
    }
}

impl Add_2<ShadowyOpIndex, OptionalOpIndex, ZoneCompactSet<MapRef>, CompareMapsOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> *mut CompareMapsOp {
        Graph::add_compare_maps_op_optional_op_index(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, OptionalV<Map>, ZoneCompactSet<MapRef>, CompareMapsOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<Map>,
        args_3: ZoneCompactSet<MapRef>,
    ) -> *mut CompareMapsOp {
        Graph::add_compare_maps_op_map(this, args, args_2, args_3)
    }
}

impl<T: Copy> Add_4<ShadowyOpIndex, ComparisonOpKind, T, ComparisonOp> for Graph
where
    OperationT<ComparisonOp>: Make_3<ShadowyOpIndex, ComparisonOpKind, T, ComparisonOp>,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ComparisonOpKind,
        args_4: T,
    ) -> *mut ComparisonOp {
        Graph::add_shadowy_op_index_shadowy_op_index_3::<ComparisonOpKind, T, ComparisonOp>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Add_4<ShadowyOpIndex, bool, *const DeoptimizeParameters, DeoptimizeIfOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> *mut DeoptimizeIfOp {
        Graph::add_shadowy_op_index_shadowy_op_index_3::<bool, *const DeoptimizeParameters, DeoptimizeIfOp>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Add_4<ShadowyOpIndex, FloatBinopOpKind, FloatRepresentation, FloatBinopOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> *mut FloatBinopOp {
        Graph::add_shadowy_op_index_shadowy_op_index_3::<FloatBinopOpKind, FloatRepresentation, FloatBinopOp>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Add_4<ShadowyOpIndex, OverflowCheckedBinopOpKind, WordRepresentation, OverflowCheckedBinopOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> *mut OverflowCheckedBinopOp {
        Graph::add_shadowy_op_index_shadowy_op_index_3::<
            OverflowCheckedBinopOpKind,
            WordRepresentation,
            OverflowCheckedBinopOp,
        >(this, args, args_2, args_3, args_4)
    }
}

impl Add_4<ShadowyOpIndex, ShiftOpKind, WordRepresentation, ShiftOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> *mut ShiftOp {
        Graph::add_shadowy_op_index_shadowy_op_index_3::<ShiftOpKind, WordRepresentation, ShiftOp>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Add_4<ShadowyOpIndex, LoadOpKind, Simd128LoadPairDeinterleaveOpKind, Simd128LoadPairDeinterleaveOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> *mut Simd128LoadPairDeinterleaveOp {
        Graph::add_shadowy_op_index_shadowy_op_index_3::<
            LoadOpKind,
            Simd128LoadPairDeinterleaveOpKind,
            Simd128LoadPairDeinterleaveOp,
        >(this, args, args_2, args_3, args_4)
    }
}

impl Add_4<ShadowyOpIndex, Simd128ReplaceLaneOpKind, u8, Simd128ReplaceLaneOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> *mut Simd128ReplaceLaneOp {
        Graph::add_shadowy_op_index_shadowy_op_index_3::<Simd128ReplaceLaneOpKind, u8, Simd128ReplaceLaneOp>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl<T: Copy> Add_4<ShadowyOpIndex, Simd128ShuffleOpKind, T, Simd128ShuffleOp> for Graph
where
    OperationT<Simd128ShuffleOp>: Make_3<ShadowyOpIndex, Simd128ShuffleOpKind, T, Simd128ShuffleOp>,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: T,
    ) -> *mut Simd128ShuffleOp {
        Graph::add_shadowy_op_index_shadowy_op_index_3::<Simd128ShuffleOpKind, T, Simd128ShuffleOp>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl
    Add_4<
        ShadowyOpIndex,
        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        FeedbackSource,
        TruncateJSPrimitiveToWord32OrDeoptOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> *mut TruncateJSPrimitiveToWord32OrDeoptOp {
        Graph::add_shadowy_op_index_shadowy_op_index_3::<
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
            FeedbackSource,
            TruncateJSPrimitiveToWord32OrDeoptOp,
        >(this, args, args_2, args_3, args_4)
    }
}

impl Add_4<ShadowyOpIndex, WordBinopOpKind, WordRepresentation, WordBinopOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> *mut WordBinopOp {
        Graph::add_shadowy_op_index_shadowy_op_index_3::<WordBinopOpKind, WordRepresentation, WordBinopOp>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Add_2<ShadowyOpIndex, OptionalOpIndex, RegisterRepresentation, DebugPrintOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> *mut DebugPrintOp {
        Graph::add_debug_print_op(this, args, args_2, args_3)
    }
}

impl
    Add_6<
        ShadowyOpIndex,
        ShadowyOpIndexVectorWrapper,
        *const FastApiCallParameters,
        ConstVector<RegisterRepresentation>,
        FastApiCallOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndexVectorWrapper,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> *mut FastApiCallOp {
        Graph::add_fast_api_call_op(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl Add_2<Vector<OpIndex>, bool, *const FrameStateData, FrameStateOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> *mut FrameStateOp {
        Graph::add_frame_state_op_op_index(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndexVectorWrapper, bool, *const FrameStateData, FrameStateOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndexVectorWrapper,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> *mut FrameStateOp {
        Graph::add_frame_state_op_shadowy_op_index_vector_wrapper(this, args, args_2, args_3)
    }
}

impl Add_6<ShadowyOpIndex, ShadowyOpIndex, GenericBinopOpKind, StrongAlias<LazyDeoptOnThrowTag, bool>, GenericBinopOp>
    for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: GenericBinopOpKind,
        args_6: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> *mut GenericBinopOp {
        Graph::add_generic_binop_op(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl<Args3: Copy, Op: Copy> Add_3<ShadowyOpIndex, ShadowyOpIndex, Args3, StrongAlias<LazyDeoptOnThrowTag, bool>, Op>
    for Graph
where
    OperationT<Op>: Make_4<ShadowyOpIndex, ShadowyOpIndex, Args3, StrongAlias<LazyDeoptOnThrowTag, bool>, Op>,
    FixedArityOperationT<3, Op>: InputCount_4,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Args3,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> *mut Op {
        Graph::add_shadowy_op_index_lazy_deopt_on_throw::<Args3, Op>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl Add_2<ShadowyOpIndex, OptionalOpIndex, JSStackCheckOpKind, JSStackCheckOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> *mut JSStackCheckOp {
        Graph::add_js_stack_check_op_optional_op_index(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, OptionalV<LazyFrameState>, JSStackCheckOpKind, JSStackCheckOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<LazyFrameState>,
        args_3: JSStackCheckOpKind,
    ) -> *mut JSStackCheckOp {
        Graph::add_js_stack_check_op_lazy_frame_state(this, args, args_2, args_3)
    }
}

impl<T: Copy> Add_3<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, ExternalArrayType, T> for Graph
where
    T: Construct_20,
    FixedArityOperationT<4, T>: InputCount_5,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ExternalArrayType,
    ) -> *mut T {
        Graph::add_shadowy_op_index_8::<ExternalArrayType, T>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl Add_3<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, Word32PairBinopOpKind, Word32PairBinopOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> *mut Word32PairBinopOp {
        Graph::add_shadowy_op_index_8::<Word32PairBinopOpKind, Word32PairBinopOp>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl Add_3<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, Word64AddSub128BinopOpKind, Word64AddSub128BinopOp>
    for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> *mut Word64AddSub128BinopOp {
        Graph::add_shadowy_op_index_8::<Word64AddSub128BinopOpKind, Word64AddSub128BinopOp>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl
    Add_8<
        ShadowyOpIndex,
        ShadowyOpIndex,
        usize,
        NameRef,
        FeedbackSource,
        bool,
        StrongAlias<LazyDeoptOnThrowTag, bool>,
        LoadDictionaryFieldOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> *mut LoadDictionaryFieldOp {
        Graph::add_load_dictionary_field_op(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl Add_5<ShadowyOpIndex, LoadMessageOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex) -> *mut LoadMessageOp {
        Graph::add_load_message_op(this, args)
    }
}

impl Add_9<OptionalOpIndex, LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8, LoadOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> *mut LoadOp {
        Graph::add_load_op(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl Add_5<Vector<OpIndex>, MakeTupleOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: Vector<OpIndex>) -> *mut MakeTupleOp {
        Graph::add_make_tuple_op_op_index(this, args)
    }
}

impl Add_5<ShadowyOpIndexVectorWrapper, MakeTupleOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndexVectorWrapper) -> *mut MakeTupleOp {
        Graph::add_make_tuple_op_shadowy_op_index_vector_wrapper(this, args)
    }
}

impl
    Add_9<
        ShadowyOpIndex,
        ShadowyOpIndex,
        ShadowyOpIndex,
        ShadowyOpIndex,
        GrowFastElementsMode,
        FeedbackSource,
        MaybeGrowFastElementsOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ShadowyOpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> *mut MaybeGrowFastElementsOp {
        Graph::add_maybe_grow_fast_elements_op(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl Add_2<i32, RegisterRepresentation, *const i8, ParameterOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: i32, args_2: RegisterRepresentation, args_3: *const i8) -> *mut ParameterOp {
        Graph::add_i32::<RegisterRepresentation, *const i8, ParameterOp>(this, args, args_2, args_3)
    }
}

impl Add_2<i32, i32, bool, StackSlotOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> *mut StackSlotOp {
        Graph::add_i32::<i32, bool, StackSlotOp>(this, args, args_2, args_3)
    }
}

impl Add<ShadowyOpIndexVectorWrapper, RegisterRepresentation, PhiOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndexVectorWrapper, args_2: RegisterRepresentation) -> *mut PhiOp {
        Graph::add_phi_op(this, args, args_2)
    }
}

impl Add_5<ShadowyOpIndex, RetainOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex) -> *mut RetainOp {
        Graph::add_shadowy_op_index_3::<RetainOp>(this, args)
    }
}

impl Add_5<ShadowyOpIndex, SetContinuationPreservedEmbedderDataOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex) -> *mut SetContinuationPreservedEmbedderDataOp {
        Graph::add_shadowy_op_index_3::<SetContinuationPreservedEmbedderDataOp>(this, args)
    }
}

impl Add_5<ShadowyOpIndex, StringPrepareForGetCodeUnitOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex) -> *mut StringPrepareForGetCodeUnitOp {
        Graph::add_shadowy_op_index_3::<StringPrepareForGetCodeUnitOp>(this, args)
    }
}

impl Add<ShadowyOpIndex, Vector<OpIndex>, ReturnOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: Vector<OpIndex>) -> *mut ReturnOp {
        Graph::add_return_op_op_index(this, args, args_2)
    }
}

impl Add<ShadowyOpIndex, ShadowyOpIndexVectorWrapper, ReturnOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndexVectorWrapper) -> *mut ReturnOp {
        Graph::add_return_op_shadowy_op_index_vector_wrapper(this, args, args_2)
    }
}

impl Add_6<ShadowyOpIndex, RegisterRepresentation, BranchHint, SelectOpImplementation, SelectOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> *mut SelectOp {
        Graph::add_shadowy_op_index_5::<RegisterRepresentation, BranchHint, SelectOpImplementation, SelectOp>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl
    Add_6<
        ShadowyOpIndex,
        TransitionAndStoreArrayElementOpKind,
        MaybeHandle<Map>,
        MaybeHandle<Map>,
        TransitionAndStoreArrayElementOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> *mut TransitionAndStoreArrayElementOp {
        Graph::add_shadowy_op_index_5::<
            TransitionAndStoreArrayElementOpKind,
            MaybeHandle<Map>,
            MaybeHandle<Map>,
            TransitionAndStoreArrayElementOp,
        >(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl Add_5<ShadowyOpIndex, SetStackPointerOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex) -> *mut SetStackPointerOp {
        Graph::add_set_stack_pointer_op(this, args)
    }
}

impl Add_5<array<u8, 32>, Simd256ConstantOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: array<u8, 32>) -> *mut Simd256ConstantOp {
        Graph::add_simd256_constant_op(this, args)
    }
}

impl<Op: Copy> Add_6<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, ExternalArrayType, Op> for Graph
where
    Op: Construct_16,
    FixedArityOperationT<5, Op>: InputCount_6,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ShadowyOpIndex,
        args_6: ExternalArrayType,
    ) -> *mut Op {
        Graph::add_external_array_type::<Op>(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl
    Add_9<
        ShadowyOpIndex,
        ShadowyOpIndex,
        ShadowyOpIndex,
        ShadowyOpIndex,
        ShadowyOpIndex,
        StrongAlias<LazyDeoptOnThrowTag, bool>,
        StringLocaleCompareIntlOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ShadowyOpIndex,
        args_6: ShadowyOpIndex,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> *mut StringLocaleCompareIntlOp {
        Graph::add_string_locale_compare_intl_op(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl
    Add_8<
        OptionalOpIndex,
        AtomicRMWOpBinOp,
        *const StructType,
        ModuleTypeIndex,
        i32,
        CheckForNull,
        AtomicMemoryOrder,
        StructAtomicRMWOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: AtomicRMWOpBinOp,
        args_5: *const StructType,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> *mut StructAtomicRMWOp {
        Graph::add_struct_atomic_rmw_op_optional_op_index(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl
    Add_8<
        OptionalV<Any>,
        AtomicRMWOpBinOp,
        *const StructType,
        ModuleTypeIndex,
        i32,
        CheckForNull,
        AtomicMemoryOrder,
        StructAtomicRMWOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV<Any>,
        args_4: AtomicRMWOpBinOp,
        args_5: *const StructType,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> *mut StructAtomicRMWOp {
        Graph::add_struct_atomic_rmw_op_any(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl Add_7<OptionalOpIndex, *const StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>, StructGetOp>
    for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional<u8>,
    ) -> *mut StructGetOp {
        Graph::add_struct_get_op_optional_op_index(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl
    Add_7<
        OptionalV<EagerFrameState>,
        *const StructType,
        ModuleTypeIndex,
        i32,
        bool,
        CheckForNull,
        optional<u8>,
        StructGetOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<EagerFrameState>,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional<u8>,
    ) -> *mut StructGetOp {
        Graph::add_struct_get_op_eager_frame_state(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl Add_10<OptionalOpIndex> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> *mut StructSetOp {
        Graph::add_struct_set_op_optional_op_index(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

impl Add_10<OptionalV<EagerFrameState>> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV<EagerFrameState>,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> *mut StructSetOp {
        Graph::add_struct_set_op_eager_frame_state(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

impl Add_2<ShadowyOpIndex, Vector<OpIndex>, *const TSCallDescriptor, TailCallOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> *mut TailCallOp {
        Graph::add_tail_call_op_op_index(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, ShadowyOpIndexVectorWrapper, *const TSCallDescriptor, TailCallOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndexVectorWrapper,
        args_3: *const TSCallDescriptor,
    ) -> *mut TailCallOp {
        Graph::add_tail_call_op_shadowy_op_index_vector_wrapper(this, args, args_2, args_3)
    }
}

impl Add_4<OptionalOpIndex, bool, TrapId, TrapIfOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> *mut TrapIfOp {
        Graph::add_trap_if_op_optional_op_index(this, args, args_2, args_3, args_4)
    }
}

impl Add_4<OptionalV<EagerFrameState>, bool, TrapId, TrapIfOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<EagerFrameState>,
        args_3: bool,
        args_4: TrapId,
    ) -> *mut TrapIfOp {
        Graph::add_trap_if_op_eager_frame_state(this, args, args_2, args_3, args_4)
    }
}

impl Add<OptionalOpIndex, TrapId, WasmTrapOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: OptionalOpIndex, args_2: TrapId) -> *mut WasmTrapOp {
        Graph::add_wasm_trap_op_optional_op_index(this, args, args_2)
    }
}

impl Add<OptionalV<EagerFrameState>, TrapId, WasmTrapOp> for Graph {
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: OptionalV<EagerFrameState>, args_2: TrapId) -> *mut WasmTrapOp {
        Graph::add_wasm_trap_op_eager_frame_state(this, args, args_2)
    }
}

impl Add_4<OptionalOpIndex, OptionalOpIndex, WasmTypeCheckConfig, WasmTypeCastOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> *mut WasmTypeCastOp {
        Graph::add_wasm_type_cast_op(this, args, args_2, args_3, args_4)
    }
}

impl Add_2<ShadowyOpIndex, OptionalOpIndex, WasmTypeCheckConfig, WasmTypeCheckOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> *mut WasmTypeCheckOp {
        Graph::add_wasm_type_check_op_optional_op_index(this, args, args_2, args_3)
    }
}

impl Add_2<ShadowyOpIndex, OptionalV<Map>, WasmTypeCheckConfig, WasmTypeCheckOp> for Graph {
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<Map>,
        args_3: WasmTypeCheckConfig,
    ) -> *mut WasmTypeCheckOp {
        Graph::add_wasm_type_check_op_map(this, args, args_2, args_3)
    }
}

impl
    Add_9<
        ShadowyOpIndex,
        ShadowyOpIndex,
        WordBinopDeoptOnOverflowOpKind,
        WordRepresentation,
        FeedbackSource,
        CheckForMinusZeroMode,
        WordBinopDeoptOnOverflowOp,
    > for Graph
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> *mut WordBinopDeoptOnOverflowOp {
        Graph::add_word_binop_deopt_on_overflow_op(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl Dec for OpIndexIterator {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { OpIndexIterator::dec(this) }
}

pub trait Deref<T>: Sized {
    unsafe fn deref(this: *mut Self) -> T;
}

impl Deref<*const Operation> for OperationIterator<*const Graph> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *const Operation { OperationIterator::<*const Graph>::deref(this) }
}

impl Deref<*mut Operation> for OperationIterator<*mut Graph> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut Operation { OperationIterator::<*mut Graph>::deref(this) }
}

impl Dec for OperationIterator<*const Graph> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { OperationIterator::<*const Graph>::dec(this) }
}

impl Dec for OperationIterator<*mut Graph> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { OperationIterator::<*mut Graph>::dec(this) }
}

#[inline(always)]
pub unsafe fn allocate_op_storage(graph: *mut Graph, slot_count: usize) -> *mut usize {
    Graph::allocate(graph, slot_count)
}

impl Block {
    #[inline(always)]
    pub unsafe fn first_operation(this: *const Self, graph: *const Graph) -> *const Operation {
        Graph::get(graph, (*this).begin)
    }

    #[inline(always)]
    pub unsafe fn last_operation(this: *const Self, graph: *const Graph) -> *const Operation {
        Graph::get(graph, Graph::previous_index(graph, Self::end(this)))
    }

    #[inline(always)]
    pub unsafe fn last_operation_ref(this: *const Self, graph: *mut Graph) -> *mut Operation {
        Graph::get_mut(graph, Graph::previous_index(graph, Self::end(this)))
    }

    #[inline(always)]
    pub unsafe fn has_phis(this: *const Self, graph: *const Graph) -> bool {
        // TODO(dmercadier): consider re-introducing the invariant that Phis are
        // always at the begining of a block to speed up such functions. Currently,
        // in practice, Phis do not appear after the first non-FrameState non-Constant
        // operation, but this is not enforced.
        let range = Graph::operations_const(graph, this);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(op) {
                return true;
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintAsBlockHeader {
    pub block: *const Block,
    pub block_id: BlockIndex,
    pub has_profile: bool,
}

impl PrintAsBlockHeader {
    #[inline]
    pub unsafe fn new(block: *const Block, has_profile: bool) -> Self {
        Self { block, block_id: Block::index(block), has_profile }
    }
}

impl Block {
    /// Computes the dominators of the this block, assuming that the dominators of
    /// its predecessors are already computed. Returns the depth of the current
    /// block in the dominator tree.
    #[inline]
    pub unsafe fn compute_dominator(this: *mut Self) -> u32 {
        if Self::last_predecessor(this).is_null() {
            // If the block has no predecessors, then it's the start block. We create a
            // jmp edge to itself, so that the set_dominator algorithm does not need a
            // special case for when the start block is reached.
            RandomAccessStackDominatorNode::set_as_dominator_root(this as *mut RandomAccessStackDominatorNode);
        } else {
            // If the block has one or more predecessors, the dominator is the lowest
            // common ancestor (LCA) of all of the predecessors.

            // Note that for BranchTarget, there is a single predecessor. This doesn't
            // change the logic: the loop won't be entered, and the first (and only)
            // predecessor is set as the dominator.
            // Similarly, since we compute dominators on the fly, when we reach a
            // LoopHeader, we haven't visited its body yet, and it should only have one
            // predecessor (the backedge is not here yet), which is its dominator.
            let mut dominator = Self::last_predecessor(this);
            let mut pred = Self::neighboring_predecessor(dominator);
            while !pred.is_null() {
                dominator = RandomAccessStackDominatorNode::get_common_dominator(
                    dominator as *const RandomAccessStackDominatorNode,
                    pred as *mut RandomAccessStackDominatorNode,
                );
                pred = Self::neighboring_predecessor(pred);
            }
            RandomAccessStackDominatorNode::set_dominator(this as *mut RandomAccessStackDominatorNode, dominator);
        }
        RandomAccessStackDominatorNode::depth(this as *const RandomAccessStackDominatorNode) as u32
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
    pub unsafe fn print_dominator_tree(this: *const Self, tree_symbols: *mut VectorStrAllocator, has_next: bool) {
        // Printing the current node.
        if VectorStrAllocator::empty(tree_symbols) {
            // This node is the root of the tree.
            print_f(c"B%d\n".as_ptr(), rt::va!(Self::index(this).id()));
            VectorStrAllocator::push_back_move_move(tree_symbols, rt::EMPTY.as_ptr());
        } else {
            // This node is not the root of the tree; we start by printing the
            // connectors of the previous levels.
            for s in rt::values(VectorStrAllocator::begin(tree_symbols).__i, VectorStrAllocator::end(tree_symbols).__i)
            {
                print_f(c"%s".as_ptr(), rt::va!(s));
            }
            // Then, we print the node id, preceeded by a ╠ or ╚ connector.
            let tree_connector_symbol =
                if has_next { c"╠".as_ptr() as *const [i8; 4] } else { c"╚".as_ptr() as *const [i8; 4] } as *const i8;
            print_f(c"%s B%d\n".as_ptr(), rt::va!(tree_connector_symbol, Self::index(this).id()));
            // And we add to the stack a connector to continue this path (if needed)
            // while printing the current node's children.
            let tree_cont_symbol: *const i8 = if has_next { c"║ ".as_ptr() } else { c"  ".as_ptr() };
            VectorStrAllocator::push_back(tree_symbols, tree_cont_symbol);
        }
        // Recursively printing the children of this node.
        let mut children = rt::room!(SmallVector<*mut Self, 8>);
        DominatorForwardTreeNode::children(&raw mut children, (*this).base.base);
        let _children = rt::guard(&raw mut children);
        for child in rt::values(
            <SmallVector<*mut Self, 8>>::begin(&raw mut children),
            <SmallVector<*mut Self, 8>>::end(&raw mut children),
        ) {
            {
                rt::temp!(t, VectorStrAllocator);
                VectorStrAllocator::construct_copy(t.p(), tree_symbols);
                Self::print_dominator_tree(
                    child,
                    t.live(),
                    child != *<SmallVector<*mut Self, 8>>::back(&raw mut children),
                );
            }
        }
        // Removing from the stack the "║" or " " corresponding to this node.
        VectorStrAllocator::pop_back(tree_symbols);
    }
}

pub unsafe fn print_print_as_block_header(
    os: *mut basic_ostream,
    block_header: PrintAsBlockHeader,
) -> *mut basic_ostream {
    let block = block_header.block;
    print_block_index(print_str(print_block_kind(os, &Block::kind(block)), c" ".as_ptr()), block_header.block_id);
    if block_header.has_profile {
        basic_ostream::shl_usize(print_str(os, c" PGO Execution Count:".as_ptr()), Block::pgo_execution_count(block));
    }
    if {
        rt::temp!(t, SmallVector<*mut Block, 8>);
        Block::predecessors(t.p(), block);
        !<SmallVector<*mut Block, 8>>::empty(t.live())
    } {
        print_str(os, c" <- ".as_ptr());
        let mut first = true;
        {
            let mut range = rt::room!(SmallVector<*mut Block, 8>);
            Block::predecessors(&raw mut range, block);
            let _range = rt::guard(&raw mut range);
            for at_1 in rt::each(
                <SmallVector<*mut Block, 8>>::begin(&raw mut range),
                <SmallVector<*mut Block, 8>>::end(&raw mut range),
            ) {
                let pred = *at_1 as *const Block;
                if !first {
                    print_str(os, c", ".as_ptr());
                }
                print_block_index(os, Block::index(pred));
                first = false;
            }
        }
    }
    os
}

pub unsafe fn print_graph(os: *mut basic_ostream, graph: *const Graph) -> *mut basic_ostream {
    let range = Graph::blocks_const(graph);
    let mut begin = range.begin();
    let end = range.end();
    while !begin.eq(end) {
        let block = begin.deref();
        print_str(
            print_print_as_block_header(
                print_str(os, c"\n".as_ptr()),
                PrintAsBlockHeader::new(block, Graph::has_profile(graph)),
            ),
            c"\n".as_ptr(),
        );
        let range_2 = Graph::operations_const(graph, block);
        let mut begin_2 = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range_2);
        let end_2 = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range_2);
        while begin_2.ne(end_2) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin_2);
            print_str(
                print_operation(
                    print_str(
                        basic_ostream::shl_u32(print___iom_t6(os, setw(5)), Graph::index(graph, op).id()),
                        c": ".as_ptr(),
                    ),
                    op,
                ),
                c"\n".as_ptr(),
            );
            OperationIterator::<*const Graph>::inc(&raw mut begin_2);
        }
        DerefPtrIterator::<*const Block>::inc(&raw mut begin);
    }
    os
}

pub unsafe fn print_block_kind(os: *mut basic_ostream, kind: *const BlockKind) -> *mut basic_ostream {
    match *kind {
        BlockKind::LoopHeader => print_str(os, c"LOOP".as_ptr()),
        BlockKind::Merge => print_str(os, c"MERGE".as_ptr()),
        BlockKind::BranchTarget => print_str(os, c"BLOCK".as_ptr()),
    }
}
