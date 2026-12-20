// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/graph.cc, src/compiler/turboshaft/graph.h

use std::ptr;
use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::algorithm::{copy, reverse, upper_bound_with_comp};
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::iterator::{Deref_2, Ne, prev};
use crate::lib::memory::allocator;
use crate::lib::new::launder;
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::utility::{swap_mut, swap_mut_2};
use crate::lib::vector::vector;
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::iterator::{Dec, DerefPtrIterator, iterator_range};
use crate::src::base::logging::check_lt_3;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::vector::{ConstVector, Vector, vector_of_initializer_list};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType,
};
use crate::src::compiler::common_operator::TrapId;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind};
use crate::src::compiler::heap_refs::{MapRef, NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::simplified_operator::{
    ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::{index, operations};
use crate::src::compiler::turboshaft::assembler::{
    Add, Add2ShadowyOpIndexes, Add2ShadowyOpIndexesOptionalOpIndex, AddAllocationType, AddChangeOpKind,
    AddShadowyOpIndex, AddShadowyOpIndexArrayType, AddShadowyOpIndexNameRef, AddShadowyOpIndexOptionalOpIndex,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::index::{
    Any, BlockIndex, CallTarget, EagerFrameState, Float, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV,
    SLOTS_PER_ID, ShadowyOpIndex, ShadowyOpIndexVectorWrapper, Simd128, Simd256, V, Word, Word32, Word64, WordWithBits,
};
use crate::src::compiler::turboshaft::loop_unrolling_reducer::LoopUnrollingAnalyzer;
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, AnyConvertExternOp, ArrayAtomicRMWOp, ArrayGetOp, ArrayLengthOp, ArraySetOp, ArraySetOpKind,
    AtomicRMWOp, AtomicRMWOpBinOp, AtomicWord32PairOp, AtomicWord32PairOpKind, BigIntBinopOp, BigIntBinopOpKind,
    BigIntComparisonOp, BigIntComparisonOpKind, CallOp, ChangeOp, ChangeOpAssumption, ChangeOpKind,
    CheckEqualsInternalizedStringOp, CheckHomomorphicOp, CheckMapsOp, CheckedClosureOp, CompareMapsOp, ComparisonOp,
    ComparisonOpKind, ConstantOp, ConstantOpKind, ConstantOpStorage, Construct, ConstructWithBase, ConstructWithBuffer,
    ConstructWithCondition, ConstructWithIncomingValue, ConstructWithInput, ConstructWithInputAndFrameState,
    ConstructWithInputJsPrimitive, ConstructWithInputWord, ConstructWithInputs, ConstructWithInstance,
    ConstructWithLeft, ConstructWithLeftBigint, ConstructWithLeftWord, ConstructWithLength, ConstructWithObject,
    ConstructWithObjectAndStorage, ConstructWithParameterIndex, ConstructWithReceiver, ConstructWithString,
    ConstructWithThrowingOperation, ConstructWithValue, ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOp, ConvertOpKind, ConvertUntaggedToJSPrimitiveOp,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, DeadOp,
    DebugPrintOp, DidntThrowOp, FastApiCallOp, FastApiCallParameters, FindOrderedHashEntryOp,
    FindOrderedHashEntryOpKind, FixedArityOperationT, FloatBinopOp, FloatBinopOpKind, FloatUnaryOp, FloatUnaryOpKind,
    FrameStateOp, GenericBinopOp, GenericBinopOpKind, GotoOp, InputCount, InputCount_2, InputCount_3, InputCount_4,
    InputCount_5, InputCount_6, JSStackCheckOp, JSStackCheckOpKind, LaneKind, LoadDictionaryFieldOp,
    LoadExternalPointerOp, LoadOp, LoadOpKind, Make2ShadowyOpIndexesLoadOpKind, Make3ShadowyOpIndexes,
    Make3ShadowyOpIndexesValueType, MakeTupleOp, MaybeGrowFastElementsOp, MemoryCopyOp, MemoryFillOp, New,
    NewArgumentsElementsOp, NewArrayOp, NewArrayOpKind, NewConsStringOp, NumericKind, ObjectIsOp,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, Operation, OperationT, OverflowCheckedBinopOp,
    OverflowCheckedBinopOpKind, OverflowCheckedUnaryOp, OverflowCheckedUnaryOpKind, ParameterOp, PendingLoopPhiOp,
    PhiOp, ProjectionOp, ReturnOp, SameValueOp, SameValueOpMode, SaturatedUint8, SelectOp, SelectOpImplementation,
    SetStackPointerOp, ShiftOp, ShiftOpKind, Simd128BinopOp, Simd128BinopOpKind, Simd128ExtractLaneOp,
    Simd128ExtractLaneOpKind, Simd128LaneMemoryOp, Simd128LaneMemoryOpMode, Simd128LoadPairDeinterleaveOp,
    Simd128LoadPairDeinterleaveOpKind, Simd128MoveLaneOp, Simd128ReplaceLaneOp, Simd128ReplaceLaneOpKind,
    Simd128ShiftOp, Simd128ShiftOpKind, Simd128ShuffleOp, Simd128ShuffleOpKind, Simd128TernaryOp, Simd128TernaryOpKind,
    Simd256BinopOp, Simd256BinopOpKind, Simd256ConstantOp, Simd256ShiftOp, Simd256ShiftOpKind, Simd256ShufpsOp,
    Simd256TernaryOp, Simd256TernaryOpKind, Simd256UnpackOp, Simd256UnpackOpKind, StackSlotOp, StoreOp, StringAtOp,
    StringAtOpKind, StringComparisonOp, StringComparisonOpKind, StringConcatOp, StringIndexOfOp,
    StringLocaleCompareIntlOp, StringSliceOp, StringSubstringOp, StructAtomicRMWOp, StructGetOp, StructSetOp,
    StructSetOpKind, SwitchOp, SwitchOpCase, TSCallDescriptor, TailCallOp, TransitionAndStoreArrayElementOp,
    TransitionAndStoreArrayElementOpKind, TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp,
    TruncateJSPrimitiveToUntaggedOp, TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOpKind,
    WasmAllocateStructOp, WasmTrapOp, WasmTypeCastOp, WasmTypeCheckOp, Word32PairBinopOp, Word32PairBinopOpKind,
    Word64Add3Op, Word64AddSub128BinopOp, Word64AddSub128BinopOpKind, Word64MulWideOp, Word64MulWideOpKind,
    WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOpKind, WordBinopOp, WordBinopOpKind, WordUnaryOp,
    WordUnaryOpKind, print_block_index, print_operation,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{GrowingOpIndexSidetable, GrowingSidetable};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSGlobalProxy;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::{JSPrimitive, Union, Union3};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::utils::printf;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_objects::{WasmArray, WasmCustomMap, WasmNull, WasmStruct};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashSetU32, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetU32U32FlatHashSetPolicy;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::Deref;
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
        (*this.buffer).end = OperationBuffer::get_mut(this.buffer, replaced);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        rt::dcheck!(OperationBuffer::slot_count((*this).buffer, (*this).replaced) <= (*this).old_slot_count);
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
            begin: ptr::null_mut(),
            end: ptr::null_mut(),
            end_cap: ptr::null_mut(),
            operation_sizes: ptr::null_mut(),
        };
        rt::dcheck!(initial_capacity != 0);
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
            rt::dcheck!(slot_count <= rt::ptr_diff((*this).end_cap, (*this).end) as usize);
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
        rt::dcheck!((*this).end >= (*this).begin);
    }

    #[inline]
    pub unsafe fn index(this: *const Self, op: *const Operation) -> OpIndex {
        Self::index_usize(this, op as *const usize)
    }

    #[inline]
    // DCHECK(begin <= ptr && ptr <= end);
    pub unsafe fn index_usize(this: *const Self, ptr: *const usize) -> OpIndex {
        OpIndex::with_offset((ptr as usize).wrapping_sub((*this).begin as usize) as u32)
    }

    #[inline]
    // DCHECK_LT(idx.offset() / sizeof(OperationStorageSlot), size());
    pub unsafe fn get_mut(this: *mut Self, idx: OpIndex) -> *mut usize {
        ((*this).begin as usize).wrapping_add(idx.offset() as usize) as *mut usize
    }

    #[inline]
    // DCHECK_LT(idx.offset() / sizeof(OperationStorageSlot), size());
    pub unsafe fn slot_count(this: *mut Self, idx: OpIndex) -> u16 {
        *(*this).operation_sizes.offset(idx.id() as isize)
    }

    #[inline]
    // DCHECK_LT(idx.offset(), capacity() * sizeof(OperationStorageSlot));
    pub unsafe fn get(this: *const Self, idx: OpIndex) -> *const usize {
        ((*this).begin as usize).wrapping_add(idx.offset() as usize) as *const usize
    }

    #[inline]
    pub unsafe fn next(this: *const Self, idx: OpIndex) -> OpIndex {
        rt::dcheck!(*(*this).operation_sizes.offset(idx.id() as isize) > 0);
        let result = OpIndex::with_offset(idx.offset().wrapping_add(
            (*(*this).operation_sizes.offset(idx.id() as isize) as u32).wrapping_mul(size_of::<usize>() as u32),
        ));
        rt::dcheck!(0 < result.offset());
        rt::dcheck!(result.offset() as usize <= Self::capacity(this) as usize * size_of::<usize>());
        result
    }

    #[inline]
    pub unsafe fn previous(this: *const Self, idx: OpIndex) -> OpIndex {
        rt::dcheck!(idx.id() > 0);
        rt::dcheck!(*(*this).operation_sizes.offset(idx.id().wrapping_sub(1) as isize) > 0);
        let result = OpIndex::with_offset(
            idx.offset().wrapping_sub(
                (*(*this).operation_sizes.offset(idx.id().wrapping_sub(1) as isize) as u32)
                    .wrapping_mul(size_of::<usize>() as u32),
            ),
        );
        rt::dcheck!(0 <= result.offset());
        rt::dcheck!((result.offset() as usize) < Self::capacity(this) as usize * size_of::<usize>());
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
    pub unsafe fn new() -> Self { Self { neighboring_child: ptr::null_mut(), last_child: ptr::null_mut() } }

    // A class storing a forward representation of the dominator tree, since the
    // regular dominator tree is represented as pointers from the children to
    // parents rather than parents to children.

    #[inline]
    pub unsafe fn add_child(this: *mut Self, next: *mut Block) {
        // DCHECK_EQ(static_cast<Derived*>(this)->len + 1, next->len);
        (*(next as *mut Self)).neighboring_child = (*this).last_child;
        (*this).last_child = next;
    }

    #[inline]
    pub unsafe fn last_child(self) -> *mut Block { self.last_child }

    #[inline]
    pub unsafe fn neighboring_child(self) -> *mut Block { self.neighboring_child }

    #[inline]
    pub unsafe fn children(ret: *mut SmallVector<*mut Block, 8>, this: Self) {
        SmallVector::construct::<{ INLINE_SIZE_8 }>(ret);
        let _result = rt::guard(ret);
        let mut child = this.last_child;
        while !child.is_null() {
            SmallVector::push_back(ret, child);
            child = (*(child as *mut Self)).neighboring_child;
        }
        reverse(SmallVector::begin_mut(ret), SmallVector::end_mut(ret));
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
        Self { base: DominatorForwardTreeNode::new(), jmp_len: 0, len: 0, nxt: ptr::null_mut(), jmp: ptr::null_mut() }
    }

    #[inline]
    pub unsafe fn get_dominator(this: *const Self) -> *mut Block { (*this).nxt }

    #[inline]
    pub unsafe fn depth(this: *const Self) -> i32 { (*this).len }

    #[inline]
    pub unsafe fn set_as_dominator_root(this: *mut Self) {
        (*this).jmp = this as *mut Block;
        (*this).nxt = ptr::null_mut();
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
        // DCHECK_NOT_NULL(dominator);
        // DCHECK_NULL(static_cast<Block*>(this)->neighboring_child);
        // DCHECK_NULL(static_cast<Block*>(this)->last_child);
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
            swap_mut(&raw mut a, &raw mut b);
        }
        // DCHECK_GE(a->len, 0);
        // DCHECK_GE(b->len, 0);
        // Going up the dominators of |a| in order to reach the level of |b|.
        while (*a).len != (*b).len {
            // DCHECK_GE(a->len, 0);
            if (*a).jmp_len >= (*b).len {
                a = (*a).jmp as *const Self;
            } else {
                a = (*a).nxt as *const Self;
            }
        }
        // Going up the dominators of |a| and |b| simultaneously until |a| == |b|
        while a != b {
            // DCHECK_EQ(a->len, b->len);
            // DCHECK_GE(a->len, 0);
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
    pub unsafe fn end(self) -> PredecessorIterator { PredecessorIterator::new(ptr::null()) }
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
            last_predecessor: ptr::null_mut(),
            neighboring_predecessor: ptr::null_mut(),
            single_loop_predecessor: ptr::null_mut(),
            predecessor_count: 0,
            origin: ptr::null(),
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
        SmallVector::construct::<{ INLINE_SIZE_8 }>(ret);
        let _result = rt::guard(ret);
        let mut pred = (*this).last_predecessor;
        while !pred.is_null() {
            SmallVector::push_back(ret, pred);
            pred = (*pred).neighboring_predecessor;
        }
        reverse(SmallVector::begin_mut(ret), SmallVector::end_mut(ret));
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
                rt::dcheck!(pred_reverse_index == -1);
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
    // DCHECK_EQ(predecessor_count == 0, last_predecessor == nullptr);
    pub unsafe fn has_predecessors(this: *const Self) -> bool { !(*this).last_predecessor.is_null() }

    #[inline]
    pub unsafe fn reset_last_predecessor(this: *mut Self) {
        (*this).last_predecessor = ptr::null_mut();
        (*this).predecessor_count = 0;
    }

    #[inline]
    pub unsafe fn reset_all_predecessors(this: *mut Self) {
        let mut pred = (*this).last_predecessor;
        (*this).last_predecessor = ptr::null_mut();
        while !(*pred).neighboring_predecessor.is_null() {
            let tmp = (*pred).neighboring_predecessor;
            (*pred).neighboring_predecessor = ptr::null_mut();
            pred = tmp;
        }
        (*this).predecessor_count = 0;
    }

    #[inline]
    // DCHECK(is_loop());
    pub unsafe fn single_loop_predecessor(this: *const Self) -> *mut Self { (*this).single_loop_predecessor }

    #[inline]
    pub unsafe fn set_single_loop_predecessor(this: *mut Self, single_loop_predecessor: *mut Self) {
        rt::dcheck!(Self::is_loop(this));
        rt::dcheck!((*this).single_loop_predecessor.is_null());
        rt::dcheck!(!single_loop_predecessor.is_null());
        (*this).single_loop_predecessor = single_loop_predecessor;
    }

    /// The block from the previous graph which produced the current block. This
    /// has to be updated to be the last block that contributed operations to the
    /// current block to ensure that phi nodes are created correctly.
    #[inline]
    pub unsafe fn set_origin(this: *mut Self, origin: *const Self) {
        // DCHECK_IMPLIES(origin != nullptr, origin->graph_generation + 1 == graph_generation);
        (*this).origin = origin;
    }

    /// The block from the input graph that is equivalent as a predecessor. It is
    /// only available for bound blocks and it does *not* refer to an equivalent
    /// block as a branch destination.
    #[inline]
    // DCHECK(is_bound());
    pub unsafe fn origin_for_block_end(this: *const Self) -> *const Self { (*this).origin }

    #[inline]
    // DCHECK(is_loop());
    pub unsafe fn origin_for_loop_header(this: *const Self) -> *const Self { (*this).origin }

    #[inline]
    pub unsafe fn is_complete(this: *const Self) -> bool { (*this).end.valid() }

    #[inline]
    // DCHECK(begin.valid());
    pub unsafe fn begin(this: *const Self) -> OpIndex { (*this).begin }

    #[inline]
    // DCHECK(end.valid());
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
    // DCHECK_EQ(custom_data_kind_for_debug_check, kind_for_debug_check);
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
        // DCHECK(!is_bound() || (predecessors().size() == 1 && kind == Kind::LoopHeader));
        rt::dcheck!((*predecessor).neighboring_predecessor.is_null());
        (*predecessor).neighboring_predecessor = (*this).last_predecessor;
        (*this).last_predecessor = predecessor;
        (*this).predecessor_count = (*this).predecessor_count.wrapping_add(1);
    }
}

impl PredecessorIterator {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        rt::dcheck!(!(*this).current.is_null());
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
    // DCHECK_EQ(graph, other.graph);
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
    // DCHECK_EQ(graph, other.graph);
    pub unsafe fn ne(self, other: Self) -> bool { self.index.ne(other.index) }
}

impl OperationIterator<*const Graph> {
    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *const Operation { Graph::get((*this).graph, (*this).index) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        // DCHECK_NE(index, graph->end_index());
        (*this).index = Graph::next_index((*this).graph, (*this).index);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        // DCHECK_NE(index, graph->begin_index());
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
        // DCHECK_NE(index, graph->end_index());
        (*this).index = Graph::next_index((*this).graph, (*this).index);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        // DCHECK_NE(index, graph->begin_index());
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
        (*this).bound_blocks = ZoneVector::new(graph_zone);
        (*this).all_blocks = Vector::new();
        (*this).next_block = 0;
        (*this).op_to_block = GrowingOpIndexSidetable::new(graph_zone, this);
        (*this).block_permutation = ZoneVector::new(graph_zone);
        (*this).graph_zone = graph_zone;
        (*this).source_positions = GrowingOpIndexSidetable::new(graph_zone, this);
        (*this).operation_origins = GrowingOpIndexSidetable::new(graph_zone, this);
        (*this).dominator_tree_depth = 0;
        (*this).max_merge_pred_count = 0;
        (*this).operation_types = GrowingOpIndexSidetable::new(graph_zone, this);
        (*this).companion = ptr::null_mut();
        (*this).has_profile = false;
        (*this).loop_unrolling_analyzer = ptr::null_mut();
        ZoneAbslFlatHashSetU32::construct(&raw mut (*this).stack_checks_to_remove, graph_zone, 0);
    }

    /// Reset the graph to recycle its memory.
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        OperationBuffer::reset(&raw mut (*this).operations);
        ZoneVector::clear(&raw mut (*this).bound_blocks);
        // No need to explicitly reset `all_blocks`, since we will placement-new
        // new blocks into it, reusing the already allocated backing storage.
        (*this).next_block = 0;
        GrowingSidetable::reset(&raw mut (*this).op_to_block.base);
        ZoneVector::clear(&raw mut (*this).block_permutation);
        GrowingSidetable::<SourcePosition, OpIndex>::reset_source_position(&raw mut (*this).source_positions.base);
        GrowingSidetable::reset(&raw mut (*this).operation_origins.base);
        GrowingSidetable::<Type, OpIndex>::reset_type(&raw mut (*this).operation_types.base);
        (*this).dominator_tree_depth = 0;
        (*this).max_merge_pred_count = 0;
        // Do not reset of graph_kind as it is propagated along
        // the phases.
    }

    #[inline(always)]
    pub unsafe fn get(this: *const Self, i: OpIndex) -> *const Operation {
        rt::dcheck!(i.valid());
        // DCHECK(BelongsToThisGraph(i));
        // `Operation` contains const fields and can be overwritten with placement
        // new. Therefore, std::launder is necessary to avoid undefined behavior.
        let ptr = launder(OperationBuffer::get(&raw const (*this).operations, i) as *const Operation);
        // Detect invalid memory by checking if opcode is valid.
        rt::dcheck!((opcode_index((*ptr).opcode) as i32) < NUMBER_OF_OPCODES as i32);
        ptr
    }

    #[inline(always)]
    pub unsafe fn get_mut(this: *mut Self, i: OpIndex) -> *mut Operation {
        rt::dcheck!(i.valid());
        // DCHECK(BelongsToThisGraph(i));
        // `Operation` contains const fields and can be overwritten with placement
        // new. Therefore, std::launder is necessary to avoid undefined behavior.
        let ptr = launder(OperationBuffer::get_mut(&raw mut (*this).operations, i) as *mut Operation);
        // Detect invalid memory by checking if opcode is valid.
        rt::dcheck!((opcode_index((*ptr).opcode) as i32) < NUMBER_OF_OPCODES as i32);
        ptr
    }

    #[inline]
    pub unsafe fn kill_operation(this: *mut Self, i: OpIndex) { Self::replace_dead_op(this, i); }

    #[inline]
    pub unsafe fn start_block_mut(this: *mut Self) -> *mut Block {
        Self::get_block_index_mut(this, BlockIndex::with_id(0))
    }

    #[inline]
    pub unsafe fn start_block(this: *const Self) -> *const Block { Self::get_block_index(this, BlockIndex::with_id(0)) }

    #[inline]
    // DCHECK_LT(i.id(), bound_blocks.size());
    pub unsafe fn get_block_index_mut(this: *mut Self, i: BlockIndex) -> *mut Block {
        *ZoneVector::index_mut(&raw mut (*this).bound_blocks, i.id() as usize)
    }

    #[inline]
    // DCHECK_LT(i.id(), bound_blocks.size());
    pub unsafe fn get_block_index(this: *const Self, i: BlockIndex) -> *const Block {
        *ZoneVector::index(&raw const (*this).bound_blocks, i.id() as usize)
    }

    #[inline]
    pub unsafe fn index(this: *const Self, op: *const Operation) -> OpIndex {
        let result = OperationBuffer::index(&raw const (*this).operations, op);
        result
    }

    #[inline]
    pub unsafe fn block_of(this: *const Self, index: OpIndex) -> BlockIndex {
        let mut it: *const *mut Block = if ZoneVector::empty(&raw const (*this).block_permutation) {
            upper_bound_with_comp::<_, _, *const Block>(
                ZoneVector::begin(&raw const (*this).bound_blocks),
                ZoneVector::end(&raw const (*this).bound_blocks),
                &raw const index,
                |value: OpIndex, b: *const Block| value.lt((*b).begin),
            )
        } else {
            upper_bound_with_comp::<_, _, *const Block>(
                ZoneVector::begin(&raw const (*this).block_permutation),
                ZoneVector::end(&raw const (*this).block_permutation),
                &raw const index,
                |value: OpIndex, b: *const Block| value.lt((*b).begin),
            )
        };
        it = prev(it);
        rt::dcheck!(Block::contains(*it, index));
        Block::index(*it)
    }

    #[inline]
    pub unsafe fn set_block_of(this: *mut Self, block: BlockIndex, op: OpIndex) {
        *GrowingOpIndexSidetable::index_mut(&raw mut (*this).op_to_block, op) = block;
    }

    #[inline]
    pub unsafe fn block_index_of(this: *const Self, op: OpIndex) -> BlockIndex {
        *GrowingOpIndexSidetable::index(&raw const (*this).op_to_block, op)
    }

    #[inline]
    pub unsafe fn block_index_of_operation(this: *const Self, op: *const Operation) -> BlockIndex {
        *GrowingOpIndexSidetable::index(&raw const (*this).op_to_block, Self::index(this, op))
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
            iterator_range::rbegin(&Self::all_operations_mut(this)).deref::<*mut Operation>(),
        );
        OperationBuffer::remove_last(&raw mut (*this).operations);
    }

    #[inline(always)]
    pub unsafe fn add_with_arg<Op: Copy, T: Copy>(this: *mut Self, args: ShadowyOpIndex) -> *mut Op
    where
        Op: ConstructWithValue<T>,
        FixedArityOperationT<1, Op>: InputCount,
    {
        let op = FixedArityOperationT::<1, Op>::make_with_arg::<T>(this, args);
        Self::increment_input_uses_2(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add<Op: Copy, Args1: Copy, Args2: Copy, T: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Args1,
        args_3: Args2,
    ) -> *mut Op
    where
        Op: ConstructWithInput<T, Args1, Args2>,
        FixedArityOperationT<1, Op>: InputCount,
    {
        let op =
            FixedArityOperationT::<1, Op>::make_graph_shadowy_op_index::<Args1, Args2, T>(this, args, args_2, args_3);
        Self::increment_input_uses_2(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_4<Op: Copy, Args0: Copy, Args1: Copy>(this: *mut Self, args: Args0, args_2: Args1) -> *mut Op
    where
        Op: ConstructWithInstance<Args0, Args1>,
        FixedArityOperationT<0, Op>: InputCount_3,
    {
        let op = FixedArityOperationT::<0, Op>::make_5::<Args0, Args1>(this, args, args_2);
        Self::increment_input_uses_4(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_5<Op: Copy, Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
    ) -> *mut Op
    where
        OperationT<Op>: Make3ShadowyOpIndexes<Args2, Args3, Args4, Args5, Op>,
        FixedArityOperationT<2, Op>: InputCount_2,
    {
        let op = FixedArityOperationT::<2, Op>::make_graph_2::<Args2, Args3, Args4, Args5>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::increment_input_uses_3(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_optional_op_index<Op: Copy, Args2: Copy, Args3: Copy, T: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: Args2,
        args_4: Args3,
    ) -> *mut Op
    where
        Op: MakeWithObject<T, EagerFrameState, Args2, Args3>,
    {
        let op = <Op as MakeWithObject<T, EagerFrameState, Args2, Args3>>::make(
            this,
            args.to_v::<T>(),
            OptionalV::<EagerFrameState>::from_index(args_2),
            args_3,
            args_4,
        );
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_optional_v<Op: Copy, Args2: Copy, Args3: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<T>,
        args_3: Args2,
        args_4: Args3,
    ) -> *mut Op
    where
        Op: MakeWithObject<U, T, Args2, Args3>,
    {
        let op = <Op as MakeWithObject<U, T, Args2, Args3>>::make(this, args.to_v::<U>(), args_2, args_3, args_4);
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_6<Op: Copy, Args3: Copy, Args4: Copy, Args5: Copy, Args6: Copy, Args7: Copy>(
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
        OperationT<Op>: Make3ShadowyOpIndexesValueType<Args3, Args4, Args5, Args6, Args7, Op>,
        FixedArityOperationT<3, Op>: InputCount_4,
    {
        let op = FixedArityOperationT::<3, Op>::make_shadowy_op_index::<Args3, Args4, Args5, Args6, Args7>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        );
        Self::increment_input_uses_5(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index<Op: Copy, Args1: Copy, T: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Args1,
    ) -> *mut Op
    where
        Op: ConstructWithInstance<V<T>, Args1>,
        FixedArityOperationT<1, Op>: InputCount,
    {
        let op = FixedArityOperationT::<1, Op>::make::<_, _, T>(this, args, args_2);
        Self::increment_input_uses_2(this, op);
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
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<T>,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
        args_8: Args7,
    ) -> *mut Op
    where
        Op: MakeWithBase<U, T, Args2, Args3, Args4, Args5, Args6, Args7>,
    {
        let op = <Op as MakeWithBase<U, T, Args2, Args3, Args4, Args5, Args6, Args7>>::make(
            this,
            args.to_v::<U>(),
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_shadowy_op_index_2<Op: Copy, Args3: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Args3,
    ) -> *mut Op
    where
        Op: ConstructWithLeftBigint<T, U, V, Args3>,
        FixedArityOperationT<3, Op>: InputCount_4,
    {
        let op = FixedArityOperationT::<3, Op>::make_shadowy_op_index_shadowy_op_index::<Args3, T, U, V>(
            this, args, args_2, args_3, args_4,
        );
        Self::increment_input_uses_5(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_8<Op: Copy, Args2: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Args2,
    ) -> *mut Op
    where
        Op: ConstructWithLeft<T, U, Args2>,
        FixedArityOperationT<2, Op>: InputCount_2,
    {
        let op = FixedArityOperationT::<2, Op>::make_graph_shadowy_op_index_shadowy_op_index::<Args2, T, U>(
            this, args, args_2, args_3,
        );
        Self::increment_input_uses_3(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_with_2_args<Op: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
    ) -> *mut Op
    where
        Op: ConstructWithReceiver<T, U>,
        FixedArityOperationT<2, Op>: InputCount_2,
    {
        let op = FixedArityOperationT::<2, Op>::make_with_2_args::<T, U>(this, args, args_2);
        Self::increment_input_uses_3(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_9<Op: Copy, Args1: Copy, Args2: Copy, Args3: Copy, T: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
    ) -> *mut Op
    where
        Op: ConstructWithCondition<T, Args1, Args2, Args3>,
        FixedArityOperationT<1, Op>: InputCount,
    {
        let op = FixedArityOperationT::<1, Op>::make_2::<Args1, Args2, Args3, T>(this, args, args_2, args_3, args_4);
        Self::increment_input_uses_2(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_2<Op: Copy>(this: *mut Self) -> *mut Op
    where
        Op: Construct,
        FixedArityOperationT<0, Op>: InputCount_3,
    {
        let op = FixedArityOperationT::<0, Op>::make_graph(this);
        Self::increment_input_uses_4(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_5<Op: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
    ) -> *mut Op
    where
        OperationT<Op>: Make2ShadowyOpIndexesLoadOpKind<Args1, Args2, Args3, Args4, Op, (), ()>,
        FixedArityOperationT<1, Op>: InputCount,
    {
        let op = FixedArityOperationT::<1, Op>::make_shadowy_op_index_2::<Args1, Args2, Args3, Args4, (), ()>(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::increment_input_uses_2(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_3<Op: Copy, Args2: Copy, Args3: Copy, Args4: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
    ) -> *mut Op
    where
        OperationT<Op>: Make2ShadowyOpIndexesLoadOpKind<ShadowyOpIndex, Args2, Args3, Args4, Op, T, U>,
        FixedArityOperationT<2, Op>: InputCount_2,
    {
        let op = FixedArityOperationT::<2, Op>::make_shadowy_op_index_2::<ShadowyOpIndex, Args2, Args3, Args4, T, U>(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::increment_input_uses_3(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_with_3_args<Op: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut Op
    where
        Op: ConstructWithString<T, U, V>,
        FixedArityOperationT<3, Op>: InputCount_4,
    {
        let op = FixedArityOperationT::<3, Op>::make_with_3_args::<T, U, V>(this, args, args_2, args_3);
        Self::increment_input_uses_5(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_10<Op: Copy, Args1: Copy, Args2: Copy, Args3: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
    ) -> *mut Op
    where
        Op: ConstructWithThrowingOperation<Args1, Args2, Args3>,
        FixedArityOperationT<1, Op>: InputCount,
    {
        let op = FixedArityOperationT::<1, Op>::make_5::<Args1, Args2, Args3>(this, args, args_2, args_3, args_4);
        Self::increment_input_uses_2(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_3<Op: Copy, Args0: Copy>(this: *mut Self, args: Args0) -> *mut Op
    where
        Op: ConstructWithIncomingValue<Args0>,
        FixedArityOperationT<0, Op>: InputCount_3,
    {
        let op = FixedArityOperationT::<0, Op>::make_2::<Args0>(this, args);
        Self::increment_input_uses_4(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_optional_op_index<Op: Copy, Args2: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: Args2,
    ) -> *mut Op
    where
        Op: Make<T, U, Args2>,
    {
        let op = <Op as Make<T, U, Args2>>::make(this, args.to_v::<T>(), OptionalV::<U>::from_index(args_2), args_3);
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_optional_v_2<Op: Copy, Args2: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<T>,
        args_3: Args2,
    ) -> *mut Op
    where
        Op: Make<U, T, Args2>,
    {
        let op = <Op as Make<U, T, Args2>>::make(this, args.to_v::<U>(), args_2, args_3);
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_shadowy_op_index<Op: Copy, Args2: Copy, Args3: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Args2,
        args_4: Args3,
    ) -> *mut Op
    where
        Op: ConstructWithLeftWord<T, U, Args2, Args3>,
        FixedArityOperationT<2, Op>: InputCount_2,
    {
        let op = FixedArityOperationT::<2, Op>::make_4::<_, _, _, T, U>(this, args, args_2, args_3, args_4);
        Self::increment_input_uses_3(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_constant_op<Args1: Copy>(this: *mut Self, args: ConstantOpKind, args_2: Args1) -> *mut ConstantOp
    where
        ConstantOpStorage: New<Args1>,
    {
        let op = FixedArityOperationT::<0, ConstantOp>::make::<_, _, ()>(this, args, args_2);
        Self::increment_input_uses_4(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_with_2_args_2<Op: Copy>(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex) -> *mut Op
    where
        Op: ConstructWithObject,
        FixedArityOperationT<2, Op>: InputCount_2,
    {
        let op = FixedArityOperationT::<2, Op>::make_with_2_args_2(this, args, args_2);
        Self::increment_input_uses_3(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_lazy_deopt_on_throw<Op: Copy, Args3: Copy, T: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Args3,
        args_5: LazyDeoptOnThrow,
    ) -> *mut Op
    where
        Op: ConstructWithInputAndFrameState<T, Args3>,
        FixedArityOperationT<3, Op>: InputCount_4,
    {
        let op = FixedArityOperationT::<3, Op>::make_shadowy_op_index_2::<_, _, _, _, T, ()>(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::increment_input_uses_5(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_4<Op: Copy, Args4: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: Args4,
    ) -> *mut Op
    where
        OperationT<Op>:
            Make2ShadowyOpIndexesLoadOpKind<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, Args4, Op, (), ()>,
        FixedArityOperationT<4, Op>: InputCount_5,
    {
        let op = FixedArityOperationT::<4, Op>::make_shadowy_op_index_2::<
            ShadowyOpIndex,
            ShadowyOpIndex,
            ShadowyOpIndex,
            Args4,
            (),
            (),
        >(this, args, args_2, args_3, args_4, args_5);
        Self::increment_input_uses_6(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_11<Op: Copy, Args1: Copy, Args2: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Args1,
        args_3: Args2,
    ) -> *mut Op
    where
        Op: ConstructWithLength<Args1, Args2>,
        FixedArityOperationT<1, Op>: InputCount,
    {
        let op =
            FixedArityOperationT::<1, Op>::make_graph_shadowy_op_index_2::<Args1, Args2>(this, args, args_2, args_3);
        Self::increment_input_uses_2(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_i32<Op: Copy, Args1: Copy, Args2: Copy>(
        this: *mut Self,
        args: i32,
        args_2: Args1,
        args_3: Args2,
    ) -> *mut Op
    where
        Op: ConstructWithParameterIndex<i32, Args1, Args2>,
        FixedArityOperationT<0, Op>: InputCount_3,
    {
        let op = FixedArityOperationT::<0, Op>::make_graph_i32::<Args1, Args2>(this, args, args_2, args_3);
        Self::increment_input_uses_4(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_2<Op: Copy, Args1: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Args1,
    ) -> *mut Op
    where
        Op: ConstructWithInputs<OpIndex, Args1>,
        FixedArityOperationT<1, Op>: InputCount,
    {
        let op = FixedArityOperationT::<1, Op>::make_shadowy_op_index::<Args1>(this, args, args_2);
        Self::increment_input_uses_2(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_7<Op: Copy, Args3: Copy, Args4: Copy, Args5: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
    ) -> *mut Op
    where
        OperationT<Op>: Make3ShadowyOpIndexes<ShadowyOpIndex, Args3, Args4, Args5, Op>,
        FixedArityOperationT<3, Op>: InputCount_4,
    {
        let op = FixedArityOperationT::<3, Op>::make_graph_2::<ShadowyOpIndex, Args3, Args4, Args5>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::increment_input_uses_5(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_shadowy_op_index_3<Op: Copy, Args2: Copy, Args3: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Args2,
        args_4: Args3,
    ) -> *mut Op
    where
        Op: ConstructWithInputJsPrimitive<T, U, Args2, Args3>,
        FixedArityOperationT<2, Op>: InputCount_2,
    {
        let op = FixedArityOperationT::<2, Op>::make_shadowy_op_index_shadowy_op_index::<Args2, Args3, T, U>(
            this, args, args_2, args_3, args_4,
        );
        Self::increment_input_uses_3(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_shadowy_op_index_external_array_type<Op: Copy>(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ShadowyOpIndex,
        args_6: ExternalArrayType,
    ) -> *mut Op
    where
        Op: ConstructWithObjectAndStorage,
        FixedArityOperationT<5, Op>: InputCount_6,
    {
        let op = FixedArityOperationT::<5, Op>::make_graph_2(this, args, args_2, args_3, args_4, args_5, args_6);
        Self::increment_input_uses_7(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline]
    pub unsafe fn replace<Args1: Copy>(this: *mut Self, replaced: OpIndex, args: ConstVector<OpIndex>, args_2: Args1)
    where
        OperationT<PhiOp>: operations::Make<Args1>,
    {
        let old_op = Self::get_mut(this, replaced) as *const Operation;
        Self::decrement_input_uses(this, old_op);
        let old_uses = (*old_op).saturated_use_count;
        let new_op: *mut PhiOp = {
            let _replace_scope = rt::scoped(ReplaceScope::new(&raw mut (*this).operations, replaced));
            OperationT::<PhiOp>::make_shadowy_op_index_vector_wrapper::<Args1>(
                this,
                ShadowyOpIndexVectorWrapper::from_op_index(args),
                args_2,
            )
        };
        (*(new_op as *mut Operation)).saturated_use_count = old_uses;
        Self::increment_input_uses(this, new_op);
    }

    #[inline]
    pub unsafe fn increment_input_uses_2<Op: Copy>(this: *mut Self, op: *const Op)
    where
        FixedArityOperationT<1, Op>: InputCount,
    {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range = OperationT::<Op>::inputs_2(op as *const OperationT<Op>);
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            // DCHECK(!Get(input).Is<MakeTupleOp>());
            SaturatedUint8::incr(&raw mut (*Self::get_mut(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn increment_input_uses_4<Op: Copy>(this: *mut Self, op: *const Op)
    where
        FixedArityOperationT<0, Op>: InputCount_3,
    {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range = OperationT::<Op>::inputs_5(op as *const OperationT<Op>);
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            // DCHECK(!Get(input).Is<MakeTupleOp>());
            SaturatedUint8::incr(&raw mut (*Self::get_mut(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn increment_input_uses<Op: Copy>(this: *mut Self, op: *const Op) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range = OperationT::inputs(op as *const OperationT<Op>);
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            // DCHECK(!Get(input).Is<MakeTupleOp>());
            SaturatedUint8::incr(&raw mut (*Self::get_mut(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn increment_input_uses_3<Op: Copy>(this: *mut Self, op: *const Op)
    where
        FixedArityOperationT<2, Op>: InputCount_2,
    {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range = OperationT::<Op>::inputs_3(op as *const OperationT<Op>);
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            // DCHECK(!Get(input).Is<MakeTupleOp>());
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
        let range = OperationT::<Op>::inputs_4(op as *const OperationT<Op>);
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            // DCHECK(!Get(input).Is<MakeTupleOp>());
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
        let range = OperationT::<Op>::inputs_6(op as *const OperationT<Op>);
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            // DCHECK(!Get(input).Is<MakeTupleOp>());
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
        let range = OperationT::<Op>::inputs_7(op as *const OperationT<Op>);
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            // DCHECK(!Get(input).Is<MakeTupleOp>());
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
        args_7: SharedFlag,
        args_8: AtomicMemoryOrder,
    ) -> *mut ArrayAtomicRMWOp {
        let op = ArrayAtomicRMWOp::make(
            this,
            args.to_v::<Union<WasmArray, WasmNull>>(),
            args_2.to_v::<Word32>(),
            args_3.base,
            OptionalV::from_index(args_4),
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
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
        args_7: SharedFlag,
        args_8: AtomicMemoryOrder,
    ) -> *mut ArrayAtomicRMWOp {
        let op = ArrayAtomicRMWOp::make(
            this,
            args.to_v::<Union<WasmArray, WasmNull>>(),
            args_2.to_v::<Word32>(),
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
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
            args_2.to_v::<Word64>(),
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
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
            args_2.to_v::<Word64>(),
            args_3.base,
            OptionalOpIndex::from_op_index(args_4.base),
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_atomic_word32_pair_op(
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
            args.to_v::<Word64>(),
            OptionalV::from_index(args_2),
            OptionalV::from_index(args_3),
            OptionalV::from_index(args_4),
            OptionalV::from_index(args_5),
            OptionalV::from_index(args_6),
            args_7,
            args_8,
        );
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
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
        let op = CallOp::make(this, args.to_v::<CallTarget>(), args_2, args_3.to_op_index_vector(), args_4, args_5);
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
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
        let op = FixedArityOperationT::<2, CheckHomomorphicOp>::make_3(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        );
        Self::increment_input_uses_3(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_check_maps_op_optional_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> *mut CheckMapsOp {
        let op = CheckMapsOp::make(
            this,
            args.to_v::<HeapObject>(),
            args_2.to_v::<EagerFrameState>(),
            OptionalV::from_index(args_3),
            args_4,
            args_5,
            args_6,
        );
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_check_maps_op_map(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV<Map>,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> *mut CheckMapsOp {
        let op = CheckMapsOp::make(
            this,
            args.to_v::<HeapObject>(),
            args_2.to_v::<EagerFrameState>(),
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_comparison_op_float_representation(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ComparisonOpKind,
        args_4: FloatRepresentation,
    ) -> *mut ComparisonOp {
        let op = FixedArityOperationT::<2, ComparisonOp>::make_float_representation(this, args, args_2, args_3, args_4);
        Self::increment_input_uses_3(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_comparison_op_word_representation(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ComparisonOpKind,
        args_4: WordRepresentation,
    ) -> *mut ComparisonOp {
        let op = FixedArityOperationT::<2, ComparisonOp>::make_word_representation(this, args, args_2, args_3, args_4);
        Self::increment_input_uses_3(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_constant_op_u32(this: *mut Self, args: ConstantOpKind, args_2: u32) -> *mut ConstantOp {
        let op = FixedArityOperationT::<0, ConstantOp>::make_constant_op(this, args, args_2);
        Self::increment_input_uses_4(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_debug_print_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> *mut DebugPrintOp {
        let op = DebugPrintOp::make(this, args.base, OptionalV::from_index(args_2), args_3);
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_didnt_throw_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: bool,
        args_3: *mut ConstVector<RegisterRepresentation>,
        args_4: OpEffects,
    ) -> *mut DidntThrowOp {
        let op = FixedArityOperationT::<1, DidntThrowOp>::make_4::<_, _, _, (), ()>(this, args, args_2, args_3, args_4);
        Self::increment_input_uses_2(this, op);
        // DCHECK_EQ(result, Index(op));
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
            args.to_v::<LazyFrameState>(),
            args_2.to_v::<Object>(),
            args_3.to_v::<Context>(),
            args_4.to_op_index_vector(),
            args_5,
            args_6,
        );
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_find_ordered_hash_entry_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> *mut FindOrderedHashEntryOp {
        let op = FixedArityOperationT::<2, FindOrderedHashEntryOp>::make_2(this, args, args_2, args_3);
        Self::increment_input_uses_3(this, op);
        // DCHECK_EQ(result, Index(op));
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
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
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
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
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
        args_6: LazyDeoptOnThrow,
    ) -> *mut GenericBinopOp {
        let op =
            FixedArityOperationT::<4, GenericBinopOp>::make_graph_2(this, args, args_2, args_3, args_4, args_5, args_6);
        Self::increment_input_uses_6(this, op);
        // DCHECK_EQ(result, Index(op));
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
        args_9: LazyDeoptOnThrow,
    ) -> *mut LoadDictionaryFieldOp {
        let op = FixedArityOperationT::<4, LoadDictionaryFieldOp>::make_shadowy_op_index(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        );
        Self::increment_input_uses_6(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_load_external_pointer_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ExternalPointerTag,
    ) -> *mut LoadExternalPointerOp {
        let op = FixedArityOperationT::<1, LoadExternalPointerOp>::make_load_external_pointer_op(this, args, args_2);
        Self::increment_input_uses_2(this, op);
        // DCHECK_EQ(result, Index(op));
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
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_make_tuple_op_op_index(this: *mut Self, args: Vector<OpIndex>) -> *mut MakeTupleOp {
        let op = OperationT::<MakeTupleOp>::make_shadowy_op_index_vector_wrapper_2(
            this,
            ShadowyOpIndexVectorWrapper::from_op_index_2(args),
        );
        Self::increment_input_uses_make_tuple_op(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_make_tuple_op_shadowy_op_index_vector_wrapper(
        this: *mut Self,
        args: ShadowyOpIndexVectorWrapper,
    ) -> *mut MakeTupleOp {
        let op = OperationT::<MakeTupleOp>::make_shadowy_op_index_vector_wrapper_2(this, args);
        Self::increment_input_uses_make_tuple_op(this, op);
        // DCHECK_EQ(result, Index(op));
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
        let op = FixedArityOperationT::<5, MaybeGrowFastElementsOp>::make_3(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        );
        Self::increment_input_uses_7(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_with_3_args_memory_copy_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut MemoryCopyOp {
        let op = FixedArityOperationT::<3, MemoryCopyOp>::make_with_3_args_3(this, args, args_2, args_3);
        Self::increment_input_uses_5(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_phi_op(
        this: *mut Self,
        args: ShadowyOpIndexVectorWrapper,
        args_2: RegisterRepresentation,
    ) -> *mut PhiOp {
        let op = OperationT::<PhiOp>::make_shadowy_op_index_vector_wrapper(this, args, args_2);
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_return_op_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Vector<OpIndex>,
    ) -> *mut ReturnOp {
        let op = ReturnOp::make(this, args.to_v::<Word32>(), args_2.to_vector());
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_return_op_shadowy_op_index_vector_wrapper(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndexVectorWrapper,
    ) -> *mut ReturnOp {
        let op = ReturnOp::make(this, args.to_v::<Word32>(), args_2.to_op_index_vector());
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_with_arg_set_stack_pointer_op(this: *mut Self, args: ShadowyOpIndex) -> *mut SetStackPointerOp {
        let op = FixedArityOperationT::<1, SetStackPointerOp>::make_with_arg_1(this, args);
        Self::increment_input_uses_2(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_simd256_binop_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd256BinopOpKind,
    ) -> *mut Simd256BinopOp {
        let op = FixedArityOperationT::<2, Simd256BinopOp>::make_2(this, args, args_2, args_3);
        Self::increment_input_uses_3(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_simd256_constant_op(this: *mut Self, args: array<u8, 32>) -> *mut Simd256ConstantOp {
        let op = FixedArityOperationT::<0, Simd256ConstantOp>::make_graph_u8(this, args);
        Self::increment_input_uses_4(this, op);
        // DCHECK_EQ(result, Index(op));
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
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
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
        args_7: LazyDeoptOnThrow,
    ) -> *mut StringLocaleCompareIntlOp {
        let op = FixedArityOperationT::<6, StringLocaleCompareIntlOp>::make_3(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        );
        Self::increment_input_uses_string_locale_compare_intl_op(this, op);
        // DCHECK_EQ(result, Index(op));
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
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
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
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_struct_get_op(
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
            args.to_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(),
            OptionalV::from_index(args_2),
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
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
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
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
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_tail_call_op_op_index(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> *mut TailCallOp {
        let op = TailCallOp::make(this, args.base, args_2.to_vector(), args_3);
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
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
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_transition_elements_kind_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ElementsTransition,
    ) -> *mut TransitionElementsKindOp {
        let op =
            FixedArityOperationT::<1, TransitionElementsKindOp>::make_transition_elements_kind_op(this, args, args_2);
        Self::increment_input_uses_2(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_transition_elements_kind_or_check_map_op(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> *mut TransitionElementsKindOrCheckMapOp {
        let op = FixedArityOperationT::<3, TransitionElementsKindOrCheckMapOp>::make_elements_transition_with_multiple_sources(this, args, args_2, args_3, args_4);
        Self::increment_input_uses_5(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_wasm_trap_op_optional_op_index(
        this: *mut Self,
        args: OptionalOpIndex,
        args_2: TrapId,
    ) -> *mut WasmTrapOp {
        let op = WasmTrapOp::make(this, OptionalV::from_index(args), args_2);
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline(always)]
    pub unsafe fn add_wasm_trap_op_eager_frame_state(
        this: *mut Self,
        args: OptionalV<EagerFrameState>,
        args_2: TrapId,
    ) -> *mut WasmTrapOp {
        let op = WasmTrapOp::make(this, args, args_2);
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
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
            args.to_v::<Object>(),
            OptionalV::from_index(args_2),
            OptionalV::from_index(args_3),
            args_4,
        );
        Self::increment_input_uses(this, op);
        // DCHECK_EQ(result, Index(op));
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
        let op = FixedArityOperationT::<3, WordBinopDeoptOnOverflowOp>::make_3(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        );
        Self::increment_input_uses_5(this, op);
        // DCHECK_EQ(result, Index(op));
        op
    }

    #[inline]
    pub unsafe fn replace_dead_op(this: *mut Self, replaced: OpIndex) {
        let old_op = Self::get_mut(this, replaced) as *const Operation;
        Self::decrement_input_uses(this, old_op);
        let new_op: *mut DeadOp = {
            let _replace_scope = rt::scoped(ReplaceScope::new(&raw mut (*this).operations, replaced));
            FixedArityOperationT::<0, DeadOp>::make_graph(this)
        };
        Self::increment_input_uses_4(this, new_op);
    }

    #[inline]
    pub unsafe fn replace_goto_op(this: *mut Self, replaced: OpIndex, args: *mut Block, args_2: bool) {
        let old_op = Self::get_mut(this, replaced) as *const Operation;
        Self::decrement_input_uses(this, old_op);
        let old_uses = (*old_op).saturated_use_count;
        let new_op: *mut GotoOp = {
            let _replace_scope = rt::scoped(ReplaceScope::new(&raw mut (*this).operations, replaced));
            FixedArityOperationT::<0, GotoOp>::make_5(this, args, args_2)
        };
        (*(new_op as *mut Operation)).saturated_use_count = old_uses;
        Self::increment_input_uses_4(this, new_op);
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
        // DCHECK_EQ(block->graph_generation, generation);
        if !ZoneVector::empty(&raw const (*this).bound_blocks) && !Block::has_predecessors(block) {
            return false;
        }
        rt::dcheck!(!(*block).begin.valid());
        (*block).begin = Self::next_operation_index(this);
        rt::dcheck!((*block).index.eq(BlockIndex::invalid()));
        (*block).index = Self::next_block_index(this);
        ZoneVector::push_back_copy(&raw mut (*this).bound_blocks, &raw const block);
        let depth = Block::compute_dominator(block);
        (*this).dominator_tree_depth = (*this).dominator_tree_depth.max(depth);
        (*this).max_merge_pred_count = (*this).max_merge_pred_count.max(Block::predecessor_count(block) as u32);
        true
    }

    #[inline]
    pub unsafe fn finalize(this: *mut Self, block: *mut Block) {
        rt::dcheck!(!(*block).end.valid());
        (*block).end = Self::next_operation_index(this);
        // Upading mapping from Operations to Blocks for the Operations in {block}.
        let range = Self::operations_mut(this, block);
        let mut begin = iterator_range::begin_2(&raw const range);
        let end = iterator_range::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*mut Self>::deref(&raw mut begin) as *const Operation;
            Self::set_block_of(this, Block::index(block), Self::index(this, op));
            OperationIterator::<*mut Self>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn turn_loop_into_merge(this: *mut Self, loop_: *mut Block) {
        rt::dcheck!(Block::is_loop(loop_));
        rt::dcheck!(Block::predecessor_count(loop_) == 1);
        (*loop_).kind = BlockKind::Merge;
        let range = Self::operations_mut(this, loop_);
        let mut begin = iterator_range::begin_2(&raw const range);
        let end = iterator_range::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*mut Self>::deref(&raw mut begin);
            let pending_phi =
                Operation::try_cast_mut::<PendingLoopPhiOp, { OperationT::<PendingLoopPhiOp>::OPCODE as u8 }>(op);
            if !pending_phi.is_null() {
                Self::replace(
                    this,
                    Self::index(this, pending_phi as *const Operation),
                    vector_of_initializer_list(initializer_list::of(&[PendingLoopPhiOp::first(pending_phi)])),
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
        BlockIndex::with_id(ZoneVector::size(&raw const (*this).bound_blocks) as u32)
    }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { (*this).graph_zone }

    #[inline]
    pub unsafe fn block_count(this: *const Self) -> u32 { ZoneVector::size(&raw const (*this).bound_blocks) as u32 }

    #[inline]
    pub unsafe fn op_id_count(this: *const Self) -> u32 {
        ((OperationBuffer::size(&raw const (*this).operations) as usize + (SLOTS_PER_ID - 1)) / SLOTS_PER_ID) as u32
    }

    #[inline]
    pub unsafe fn number_of_operations_for_debugging(this: *const Self) -> u32 {
        let mut number_of_operations: u32 = 0;
        let range = Self::all_operations(this);
        let mut begin = iterator_range::begin_2(&raw const range);
        let end = iterator_range::end_2(&raw const range);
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
    pub unsafe fn all_operations_mut(this: *mut Self) -> iterator_range<OperationIterator<*mut Self>> {
        Self::operations_op_index_mut(this, Self::begin_index(this), Self::end_index(this))
    }

    #[inline]
    pub unsafe fn all_operations(this: *const Self) -> iterator_range<OperationIterator<*const Self>> {
        Self::operations_op_index(this, Self::begin_index(this), Self::end_index(this))
    }

    #[inline]
    pub unsafe fn all_operation_indices(this: *const Self) -> iterator_range<OpIndexIterator> {
        Self::operation_indices_op_index(this, Self::begin_index(this), Self::end_index(this))
    }

    #[inline]
    pub unsafe fn operations_mut(this: *mut Self, block: *const Block) -> iterator_range<OperationIterator<*mut Self>> {
        Self::operations_op_index_mut(this, (*block).begin, (*block).end)
    }

    #[inline]
    pub unsafe fn operations(this: *const Self, block: *const Block) -> iterator_range<OperationIterator<*const Self>> {
        Self::operations_op_index(this, (*block).begin, (*block).end)
    }

    #[inline]
    pub unsafe fn operation_indices(this: *const Self, block: *const Block) -> iterator_range<OpIndexIterator> {
        Self::operation_indices_op_index(this, (*block).begin, (*block).end)
    }

    #[inline]
    // DCHECK(begin.valid());
    // DCHECK(end.valid());
    pub unsafe fn operations_op_index(
        this: *const Self,
        begin: OpIndex,
        end: OpIndex,
    ) -> iterator_range<OperationIterator<*const Self>> {
        iterator_range::with_begin(OperationIterator::new(begin, this), OperationIterator::new(end, this))
    }

    #[inline]
    // DCHECK(begin.valid());
    // DCHECK(end.valid());
    pub unsafe fn operations_op_index_mut(
        this: *mut Self,
        begin: OpIndex,
        end: OpIndex,
    ) -> iterator_range<OperationIterator<*mut Self>> {
        iterator_range::with_begin(OperationIterator::new(begin, this), OperationIterator::new(end, this))
    }

    #[inline]
    // DCHECK(begin.valid());
    // DCHECK(end.valid());
    pub unsafe fn operation_indices_op_index(
        this: *const Self,
        begin: OpIndex,
        end: OpIndex,
    ) -> iterator_range<OpIndexIterator> {
        iterator_range::with_begin(OpIndexIterator::new(begin, this), OpIndexIterator::new(end, this))
    }

    #[inline]
    pub unsafe fn blocks_mut(this: *mut Self) -> iterator_range<DerefPtrIterator<*mut Block>> {
        iterator_range::with_begin(
            DerefPtrIterator::new(ZoneVector::data_mut(&raw mut (*this).bound_blocks)),
            DerefPtrIterator::new(
                ZoneVector::data_mut(&raw mut (*this).bound_blocks)
                    .add(ZoneVector::size(&raw const (*this).bound_blocks)),
            ),
        )
    }

    #[inline]
    pub unsafe fn blocks(this: *const Self) -> iterator_range<DerefPtrIterator<*const Block>> {
        iterator_range::with_begin(
            DerefPtrIterator::new(ZoneVector::data(&raw const (*this).bound_blocks) as *const *const Block),
            DerefPtrIterator::new(
                ZoneVector::data(&raw const (*this).bound_blocks).add(ZoneVector::size(&raw const (*this).bound_blocks))
                    as *const *const Block,
            ),
        )
    }

    #[inline]
    pub unsafe fn blocks_vector(this: *const Self) -> *const ZoneVector<*mut Block> { &raw const (*this).bound_blocks }

    #[inline]
    // DCHECK(op.destination->is_bound());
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
        // DCHECK_EQ(permutation.size(), bound_blocks.size());
        ZoneVector::<*mut Block>::resize_usize(
            &raw mut (*this).block_permutation,
            ZoneVector::size(&raw const (*this).bound_blocks),
        );
        swap_mut_2(&raw mut (*this).block_permutation, &raw mut (*this).bound_blocks);
        for i in 0..permutation.size() {
            // DCHECK_LE(0, permutation[i]);
            // DCHECK_LT(permutation[i], block_permutation.size());
            *ZoneVector::index_mut(&raw mut (*this).bound_blocks, i) =
                *ZoneVector::index_mut(&raw mut (*this).block_permutation, *permutation.index(i) as usize);
            (**ZoneVector::index_mut(&raw mut (*this).bound_blocks, i)).index = BlockIndex::with_id(i as u32);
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
        swap_mut(&raw mut (*this).operations, &raw mut (*companion).operations);
        swap_mut_2(&raw mut (*this).bound_blocks, &raw mut (*companion).bound_blocks);
        swap_mut(&raw mut (*this).all_blocks, &raw mut (*companion).all_blocks);
        swap_mut(&raw mut (*this).next_block, &raw mut (*companion).next_block);
        swap_mut_2(&raw mut (*this).block_permutation, &raw mut (*companion).block_permutation);
        swap_mut(&raw mut (*this).graph_zone, &raw mut (*companion).graph_zone);
        swap_mut(&raw mut (*this).max_merge_pred_count, &raw mut (*companion).max_merge_pred_count);
        GrowingOpIndexSidetable::swap_data(&raw mut (*this).op_to_block, &raw mut (*companion).op_to_block);
        GrowingOpIndexSidetable::swap_data(&raw mut (*this).source_positions, &raw mut (*companion).source_positions);
        GrowingOpIndexSidetable::swap_data(&raw mut (*this).operation_origins, &raw mut (*companion).operation_origins);
        GrowingOpIndexSidetable::swap_data(&raw mut (*this).operation_types, &raw mut (*companion).operation_types);
        // Reseting phase-specific fields.
        (*this).loop_unrolling_analyzer = ptr::null_mut();
        RawHashSetU32U32FlatHashSetPolicy::clear::<true>(&raw mut (*this).stack_checks_to_remove.base.base);
    }

    #[inline]
    pub unsafe fn set_loop_unrolling_analyzer(this: *mut Self, loop_unrolling_analyzer: *mut LoopUnrollingAnalyzer) {
        rt::dcheck!((*this).loop_unrolling_analyzer.is_null());
        (*this).loop_unrolling_analyzer = loop_unrolling_analyzer;
    }

    #[inline]
    // DCHECK_NOT_NULL(loop_unrolling_analyzer);
    pub unsafe fn loop_unrolling_analyzer(this: *const Self) -> *mut LoopUnrollingAnalyzer {
        (*this).loop_unrolling_analyzer
    }

    #[inline]
    pub unsafe fn stack_checks_to_remove_mut(this: *mut Self) -> *mut ZoneAbslFlatHashSetU32 {
        &raw mut (*this).stack_checks_to_remove
    }

    #[inline]
    pub unsafe fn stack_checks_to_remove(this: *const Self) -> *const ZoneAbslFlatHashSetU32 {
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
        let range = OperationT::<StringLocaleCompareIntlOp>::inputs_string_locale_compare_intl_op(
            op as *const OperationT<StringLocaleCompareIntlOp>,
        );
        for input in rt::values(range.begin(), range.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            // DCHECK(!Get(input).Is<MakeTupleOp>());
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
            // DCHECK(!Get(input).Is<MakeTupleOp>());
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
        rt::dcheck!(new_block_count > 0);
        let block_storage = Zone::allocate_vector::<Block>((*this).graph_zone, new_block_count);
        let new_all_blocks = Zone::allocate_vector::<*mut Block>((*this).graph_zone, next_capacity);
        // DCHECK_EQ(new_all_blocks.size(), all_blocks.size() + new_block_count);
        copy::<_, _, *mut *mut Block>((*this).all_blocks.begin(), (*this).all_blocks.end(), new_all_blocks.begin());
        let insert_begin = new_all_blocks.begin().add((*this).all_blocks.size());
        // DCHECK_EQ(insert_begin + new_block_count, new_all_blocks.end());
        for i in 0..new_block_count {
            *insert_begin.add(i) = block_storage.index(i);
        }
        let old_all_blocks = (*this).all_blocks;
        (*this).all_blocks = new_all_blocks;
        if !old_all_blocks.empty() {
            Zone::delete_array((*this).graph_zone, old_all_blocks.data(), old_all_blocks.length() as usize);
        }
        // Eventually most new blocks will be bound anyway, so pre-allocate as well.
        // DCHECK_LE(bound_blocks.size(), all_blocks.size());
        ZoneVector::reserve(&raw mut (*this).bound_blocks, (*this).all_blocks.size());
    }

    #[inline(never)]
    pub unsafe fn grow_and_new_block(this: *mut Self, kind: BlockKind, origin: *const Block) -> *mut Block {
        Self::allocate_new_blocks(this);
        Self::new_block_unchecked(this, kind, origin)
    }
}

pub trait MakeWithBase<T, U, V, W, X, Y, Z, T2>: Sized {
    unsafe fn make(
        graph: *mut Graph,
        base: index::V<T>,
        index: OptionalV<U>,
        value_low: V,
        value_high: W,
        expected_low: X,
        expected_high: Y,
        kind: Z,
        offset: T2,
    ) -> *mut Self;
}

pub trait Make<T, U, V>: Sized {
    unsafe fn make(graph: *mut Graph, context: index::V<T>, frame_state: OptionalV<U>, kind: V) -> *mut Self;
}

pub trait MakeWithObject<T, U, V, W>: Sized {
    unsafe fn make(graph: *mut Graph, object: index::V<T>, rtt: OptionalV<U>, frame_state: V, config: W) -> *mut Self;
}

rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, AllocationType, AllocationAlignment, AllocateOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: AllocationType, args_3: AllocationAlignment) -> *mut AllocateOp = Self::add::<AllocateOp, AllocationType, AllocationAlignment, Word64>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, SharedFlag, bool, AnyConvertExternOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: SharedFlag, args_3: bool) -> *mut AnyConvertExternOp = Self::add::<AnyConvertExternOp, SharedFlag, bool, Object>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind, args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions) -> *mut ConvertJSPrimitiveToUntaggedOp = Self::add::<ConvertJSPrimitiveToUntaggedOp, ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions, JSPrimitive>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ConvertOpKind, ConvertOpKind, ConvertOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ConvertOpKind, args_3: ConvertOpKind) -> *mut ConvertOp = Self::add::<ConvertOp, ConvertOpKind, ConvertOpKind, Object>);

impl<T: Copy, U: Copy> AddAllocationType<ShadowyOpIndex, NumericKind, FloatRepresentation, T, U, ()> for Graph
where
    T: ConstructWithInput<U, NumericKind, FloatRepresentation>,
    FixedArityOperationT<1, T>: InputCount,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: NumericKind, args_3: FloatRepresentation) -> *mut T {
        Graph::add::<T, NumericKind, FloatRepresentation, U>(this, args, args_2, args_3)
    }
}

rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, FloatUnaryOpKind, FloatRepresentation, FloatUnaryOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: FloatUnaryOpKind, args_3: FloatRepresentation) -> *mut FloatUnaryOp = Self::add::<FloatUnaryOp, FloatUnaryOpKind, FloatRepresentation, Float>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ObjectIsOpKind, ObjectIsOpInputAssumptions, ObjectIsOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ObjectIsOpKind, args_3: ObjectIsOpInputAssumptions) -> *mut ObjectIsOp = Self::add::<ObjectIsOp, ObjectIsOpKind, ObjectIsOpInputAssumptions, Object>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, OverflowCheckedUnaryOpKind, WordRepresentation, OverflowCheckedUnaryOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: OverflowCheckedUnaryOpKind, args_3: WordRepresentation) -> *mut OverflowCheckedUnaryOp = Self::add::<OverflowCheckedUnaryOp, OverflowCheckedUnaryOpKind, WordRepresentation, Word>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, u16, RegisterRepresentation, ProjectionOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: u16, args_3: RegisterRepresentation) -> *mut ProjectionOp = Self::add::<ProjectionOp, u16, RegisterRepresentation, Any>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, Simd128ExtractLaneOpKind, u8, Simd128ExtractLaneOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: Simd128ExtractLaneOpKind, args_3: u8) -> *mut Simd128ExtractLaneOp = Self::add::<Simd128ExtractLaneOp, Simd128ExtractLaneOpKind, u8, Simd128>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions, TruncateJSPrimitiveToUntaggedOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind, args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions) -> *mut TruncateJSPrimitiveToUntaggedOp = Self::add::<TruncateJSPrimitiveToUntaggedOp, TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions, JSPrimitive>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, *const StructType, ModuleTypeIndex, WasmAllocateStructOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: *const StructType, args_3: ModuleTypeIndex) -> *mut WasmAllocateStructOp = Self::add::<WasmAllocateStructOp, *const StructType, ModuleTypeIndex, Map>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, WordUnaryOpKind, WordRepresentation, WordUnaryOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: WordUnaryOpKind, args_3: WordRepresentation) -> *mut WordUnaryOp = Self::add::<WordUnaryOp, WordUnaryOpKind, WordRepresentation, Word>);
rt::forward!(Graph as Add2ShadowyOpIndexes<ShadowyOpIndex, ShadowyOpIndex, OptionalOpIndex, AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder, ArrayAtomicRMWOp, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: OptionalOpIndex, args_5: AtomicRMWOpBinOp, args_6: ValueType, args_7: SharedFlag, args_8: AtomicMemoryOrder) -> *mut ArrayAtomicRMWOp = Self::add_array_atomic_rmw_op_optional_op_index);
rt::forward!(Graph as Add2ShadowyOpIndexes<ShadowyOpIndex, ShadowyOpIndex, OptionalV<Any>, AtomicRMWOpBinOp, ValueType, SharedFlag, AtomicMemoryOrder, ArrayAtomicRMWOp, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: OptionalV<Any>, args_5: AtomicRMWOpBinOp, args_6: ValueType, args_7: SharedFlag, args_8: AtomicMemoryOrder) -> *mut ArrayAtomicRMWOp = Self::add_array_atomic_rmw_op_any);
rt::forward!(Graph as AddShadowyOpIndexArrayType<*const ArrayType, bool, optional<u8>, SharedFlag, ArrayGetOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: *const ArrayType, args_4: bool, args_5: optional<u8>, args_6: SharedFlag) -> *mut ArrayGetOp = Self::add_shadowy_op_index_5::<ArrayGetOp, *const ArrayType, bool, optional<u8>, SharedFlag>);
rt::forward!(Graph as AddShadowyOpIndexArrayType<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, CheckForMinusZeroMode, FeedbackSource, ConvertJSPrimitiveToUntaggedOrDeoptOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, args_5: CheckForMinusZeroMode, args_6: FeedbackSource) -> *mut ConvertJSPrimitiveToUntaggedOrDeoptOp = Self::add_shadowy_op_index_5::<ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, CheckForMinusZeroMode, FeedbackSource>);
rt::forward!(Graph as AddShadowyOpIndex<OptionalOpIndex, CheckForNull, SharedFlag, ArrayLengthOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: CheckForNull, args_4: SharedFlag) -> *mut ArrayLengthOp = Self::add_shadowy_op_index_optional_op_index::<ArrayLengthOp, CheckForNull, SharedFlag, Union<WasmArray, WasmNull>>);

impl<T: Copy, U: Copy, V: Copy> AddShadowyOpIndex<OptionalOpIndex, T, TrapId, U, 0, V> for Graph
where
    U: MakeWithObject<V, EagerFrameState, T, TrapId>,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: T, args_4: TrapId) -> *mut U {
        Graph::add_shadowy_op_index_optional_op_index::<U, T, TrapId, V>(this, args, args_2, args_3, args_4)
    }
}

impl<T: Copy, Args2: Copy, Args3: Copy, Op: Copy, U: Copy> AddShadowyOpIndex<OptionalV<T>, Args2, Args3, Op, 0, U>
    for Graph
where
    Op: MakeWithObject<U, T, Args2, Args3>,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<T>,
        args_3: Args2,
        args_4: Args3,
    ) -> *mut Op {
        Graph::add_shadowy_op_index_optional_v::<Op, Args2, Args3, T, U>(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(Graph as Add2ShadowyOpIndexes<ShadowyOpIndex, ShadowyOpIndex, ValueType, SharedFlag, optional<u8>, WriteBarrierKind, ArraySetOpKind, ArraySetOp, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: ValueType, args_5: SharedFlag, args_6: optional<u8>, args_7: WriteBarrierKind, args_8: ArraySetOpKind) -> *mut ArraySetOp = Self::add_shadowy_op_index_6::<ArraySetOp, ValueType, SharedFlag, optional<u8>, WriteBarrierKind, ArraySetOpKind>);
rt::forward!(Graph as Add2ShadowyOpIndexes<ShadowyOpIndex, ShadowyOpIndex, Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32, Simd128LaneMemoryOp, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: Simd128LaneMemoryOpMode, args_5: LoadOpKind, args_6: LaneKind, args_7: u8, args_8: i32) -> *mut Simd128LaneMemoryOp = Self::add_shadowy_op_index_6::<Simd128LaneMemoryOp, Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>);

impl<Args1: Copy, Op: Copy, T: Copy> Add<ShadowyOpIndex, Args1, Op, T> for Graph
where
    Op: ConstructWithInstance<V<T>, Args1>,
    FixedArityOperationT<1, Op>: InputCount,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: Args1) -> *mut Op {
        Graph::add_shadowy_op_index::<Op, Args1, T>(this, args, args_2)
    }
}

rt::forward!(Graph as Add2ShadowyOpIndexesOptionalOpIndex<ShadowyOpIndex, OptionalOpIndex, AtomicRMWOpBinOp, RegisterRepresentation, MemoryRepresentation, MemoryAccessKind, RegisterRepresentation, AtomicRMWOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: OptionalOpIndex, args_5: AtomicRMWOpBinOp, args_6: RegisterRepresentation, args_7: MemoryRepresentation, args_8: MemoryAccessKind, args_9: RegisterRepresentation) -> *mut AtomicRMWOp = Self::add_atomic_rmw_op_optional_op_index);
rt::forward!(Graph as Add2ShadowyOpIndexesOptionalOpIndex<ShadowyOpIndex, ShadowyOpIndex, AtomicRMWOpBinOp, RegisterRepresentation, MemoryRepresentation, MemoryAccessKind, RegisterRepresentation, AtomicRMWOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: ShadowyOpIndex, args_5: AtomicRMWOpBinOp, args_6: RegisterRepresentation, args_7: MemoryRepresentation, args_8: MemoryAccessKind, args_9: RegisterRepresentation) -> *mut AtomicRMWOp = Self::add_atomic_rmw_op_shadowy_op_index);
rt::forward!(Graph as Add2ShadowyOpIndexes<OptionalOpIndex, OptionalOpIndex, OptionalOpIndex, OptionalOpIndex, OptionalOpIndex, AtomicWord32PairOpKind, i32, AtomicWord32PairOp, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: OptionalOpIndex, args_4: OptionalOpIndex, args_5: OptionalOpIndex, args_6: OptionalOpIndex, args_7: AtomicWord32PairOpKind, args_8: i32) -> *mut AtomicWord32PairOp = Self::add_atomic_word32_pair_op);

impl<T: Copy, Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy, Args6: Copy, Args7: Copy, Op: Copy, U: Copy>
    Add2ShadowyOpIndexes<OptionalV<T>, Args2, Args3, Args4, Args5, Args6, Args7, Op, U> for Graph
where
    Op: MakeWithBase<U, T, Args2, Args3, Args4, Args5, Args6, Args7>,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<T>,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
        args_8: Args7,
    ) -> *mut Op {
        Graph::add_optional_v::<Op, Args2, Args3, Args4, Args5, Args6, Args7, T, U>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, ShadowyOpIndex, BigIntBinopOpKind, BigIntBinopOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: BigIntBinopOpKind) -> *mut BigIntBinopOp = Self::add_shadowy_op_index_shadowy_op_index_2::<BigIntBinopOp, BigIntBinopOpKind, BigInt, BigInt, EagerFrameState>);
rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, ShadowyOpIndex, ConvertReceiverMode, ConvertJSPrimitiveToObjectOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: ConvertReceiverMode) -> *mut ConvertJSPrimitiveToObjectOp = Self::add_shadowy_op_index_shadowy_op_index_2::<ConvertJSPrimitiveToObjectOp, ConvertReceiverMode, JSPrimitive, Context, JSGlobalProxy>);
rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, ShadowyOpIndex, Simd128TernaryOpKind, Simd128TernaryOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: Simd128TernaryOpKind) -> *mut Simd128TernaryOp = Self::add_shadowy_op_index_shadowy_op_index_2::<Simd128TernaryOp, Simd128TernaryOpKind, Simd128, Simd128, Simd128>);
rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, ShadowyOpIndex, Simd256TernaryOpKind, Simd256TernaryOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: Simd256TernaryOpKind) -> *mut Simd256TernaryOp = Self::add_shadowy_op_index_shadowy_op_index_2::<Simd256TernaryOp, Simd256TernaryOpKind, Simd256, Simd256, Simd256>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, BigIntComparisonOpKind, BigIntComparisonOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: BigIntComparisonOpKind) -> *mut BigIntComparisonOp = Self::add_shadowy_op_index_8::<BigIntComparisonOp, BigIntComparisonOpKind, BigInt, BigInt>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, Handle<FeedbackCell>, CheckedClosureOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: Handle<FeedbackCell>) -> *mut CheckedClosureOp = Self::add_shadowy_op_index_8::<CheckedClosureOp, Handle<FeedbackCell>, Object, EagerFrameState>);

impl<T: Copy, U: Copy, V: Copy, W: Copy> AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, *const T, U, V, W> for Graph
where
    U: ConstructWithLeft<V, W, *const T>,
    FixedArityOperationT<2, U>: InputCount_2,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: *const T) -> *mut U {
        Graph::add_shadowy_op_index_8::<U, *const T, V, W>(this, args, args_2, args_3)
    }
}

rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, SameValueOpMode, SameValueOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: SameValueOpMode) -> *mut SameValueOp = Self::add_shadowy_op_index_8::<SameValueOp, SameValueOpMode, Object, Object>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, Simd128BinopOpKind, Simd128BinopOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: Simd128BinopOpKind) -> *mut Simd128BinopOp = Self::add_shadowy_op_index_8::<Simd128BinopOp, Simd128BinopOpKind, Simd128, Simd128>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, Simd128ShiftOpKind, Simd128ShiftOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: Simd128ShiftOpKind) -> *mut Simd128ShiftOp = Self::add_shadowy_op_index_8::<Simd128ShiftOp, Simd128ShiftOpKind, Simd128, Word32>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, Simd256ShiftOpKind, Simd256ShiftOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: Simd256ShiftOpKind) -> *mut Simd256ShiftOp = Self::add_shadowy_op_index_8::<Simd256ShiftOp, Simd256ShiftOpKind, Simd256, Word32>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, u8, Simd256ShufpsOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: u8) -> *mut Simd256ShufpsOp = Self::add_shadowy_op_index_8::<Simd256ShufpsOp, u8, Simd256, Simd256>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, Simd256UnpackOpKind, Simd256UnpackOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: Simd256UnpackOpKind) -> *mut Simd256UnpackOp = Self::add_shadowy_op_index_8::<Simd256UnpackOp, Simd256UnpackOpKind, Simd256, Simd256>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, StringAtOpKind, StringAtOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: StringAtOpKind) -> *mut StringAtOp = Self::add_shadowy_op_index_8::<StringAtOp, StringAtOpKind, String, Word64>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, StringComparisonOpKind, StringComparisonOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: StringComparisonOpKind) -> *mut StringComparisonOp = Self::add_shadowy_op_index_8::<StringComparisonOp, StringComparisonOpKind, String, String>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, Word64MulWideOpKind, Word64MulWideOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: Word64MulWideOpKind) -> *mut Word64MulWideOp = Self::add_shadowy_op_index_8::<Word64MulWideOp, Word64MulWideOpKind, Word64, Word64>);

impl<T: Copy, U: Copy, V: Copy> AddShadowyOpIndex<*mut Block, *mut Block, T, U, 0, V> for Graph
where
    U: ConstructWithCondition<V, *mut Block, *mut Block, T>,
    FixedArityOperationT<1, U>: InputCount,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: *mut Block, args_3: *mut Block, args_4: T) -> *mut U {
        Graph::add_shadowy_op_index_9::<U, *mut Block, *mut Block, T, V>(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(Graph as AddShadowyOpIndex<Vector<SwitchOpCase>, *mut Block, BranchHint, SwitchOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: Vector<SwitchOpCase>, args_3: *mut Block, args_4: BranchHint) -> *mut SwitchOp = Self::add_shadowy_op_index_9::<SwitchOp, Vector<SwitchOpCase>, *mut Block, BranchHint, Word32>);
rt::forward!(Graph as AddShadowyOpIndex<TryChangeOpKind, FloatRepresentation, WordRepresentation, TryChangeOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: TryChangeOpKind, args_3: FloatRepresentation, args_4: WordRepresentation) -> *mut TryChangeOp = Self::add_shadowy_op_index_9::<TryChangeOp, TryChangeOpKind, FloatRepresentation, WordRepresentation, Float>);
rt::forward!(Graph as AddChangeOpKind<OptionalV<LazyFrameState>, ShadowyOpIndexVectorWrapper, *const TSCallDescriptor, OpEffects, CallOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: OptionalV<LazyFrameState>, args_3: ShadowyOpIndexVectorWrapper, args_4: *const TSCallDescriptor, args_5: OpEffects) -> *mut CallOp = Self::add_call_op);

impl<T: Copy> AddChangeOpKind<ChangeOpKind, ChangeOpAssumption, T, FloatRepresentation, ChangeOp, (), ()> for Graph
where
    OperationT<ChangeOp>:
        Make2ShadowyOpIndexesLoadOpKind<ChangeOpKind, ChangeOpAssumption, T, FloatRepresentation, ChangeOp, (), ()>,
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
        Graph::add_5::<ChangeOp, ChangeOpKind, ChangeOpAssumption, T, FloatRepresentation>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy> AddChangeOpKind<ChangeOpKind, ChangeOpAssumption, T, WordRepresentation, ChangeOp, (), ()> for Graph
where
    OperationT<ChangeOp>:
        Make2ShadowyOpIndexesLoadOpKind<ChangeOpKind, ChangeOpAssumption, T, WordRepresentation, ChangeOp, (), ()>,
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
        Graph::add_5::<ChangeOp, ChangeOpKind, ChangeOpAssumption, T, WordRepresentation>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

rt::forward!(Graph as AddChangeOpKind<ChangeOpKind, ChangeOpAssumption, RegisterRepresentation, RegisterRepresentation, ChangeOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ChangeOpKind, args_3: ChangeOpAssumption, args_4: RegisterRepresentation, args_5: RegisterRepresentation) -> *mut ChangeOp = Self::add_5::<ChangeOp, ChangeOpKind, ChangeOpAssumption, RegisterRepresentation, RegisterRepresentation>);
rt::forward!(Graph as AddChangeOpKind<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, RegisterRepresentation, ConvertUntaggedToJSPrimitiveOpInputInterpretation, CheckForMinusZeroMode, ConvertUntaggedToJSPrimitiveOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, args_3: RegisterRepresentation, args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation, args_5: CheckForMinusZeroMode) -> *mut ConvertUntaggedToJSPrimitiveOp = Self::add_5::<ConvertUntaggedToJSPrimitiveOp, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, RegisterRepresentation, ConvertUntaggedToJSPrimitiveOpInputInterpretation, CheckForMinusZeroMode>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> AddChangeOpKind<ShadowyOpIndex, T, U, FeedbackSource, V, W, X>
    for Graph
where
    V: ConstructWithInputWord<W, X, T, U>,
    FixedArityOperationT<2, V>: InputCount_2,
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
        Graph::add_shadowy_op_index_3::<V, T, U, FeedbackSource, W, X>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<T: Copy, U: Copy, V: Copy> AddChangeOpKind<ShadowyOpIndex, LoadOpKind, T, i32, U, V, ()> for Graph
where
    U: ConstructWithBase<V, 64, LoadOpKind, T, i32>,
    FixedArityOperationT<2, U>: InputCount_2,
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
        Graph::add_shadowy_op_index_3::<U, LoadOpKind, T, i32, V, ()>(this, args, args_2, args_3, args_4, args_5)
    }
}

rt::forward!(Graph as AddChangeOpKind<ShadowyOpIndex, Simd128ReplaceLaneOpKind, u8, u8, Simd128MoveLaneOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: Simd128ReplaceLaneOpKind, args_4: u8, args_5: u8) -> *mut Simd128MoveLaneOp = Self::add_shadowy_op_index_3::<Simd128MoveLaneOp, Simd128ReplaceLaneOpKind, u8, u8, (), ()>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, CheckEqualsInternalizedStringOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex) -> *mut CheckEqualsInternalizedStringOp = Self::add_with_3_args::<CheckEqualsInternalizedStringOp, Object, Object, EagerFrameState>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, MemoryFillOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex) -> *mut MemoryFillOp = Self::add_with_3_args::<MemoryFillOp, Word64, Word32, Word64>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, NewConsStringOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex) -> *mut NewConsStringOp = Self::add_with_3_args::<NewConsStringOp, Word32, String, String>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, StringConcatOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex) -> *mut StringConcatOp = Self::add_with_3_args::<StringConcatOp, Smi, String, String>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, StringIndexOfOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex) -> *mut StringIndexOfOp = Self::add_with_3_args::<StringIndexOfOp, String, String, Smi>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, StringSliceOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex) -> *mut StringSliceOp = Self::add_with_3_args::<StringSliceOp, String, Word32, Word32>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, StringSubstringOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex) -> *mut StringSubstringOp = Self::add_with_3_args::<StringSubstringOp, String, Word32, Word32>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, Word64Add3Op, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex) -> *mut Word64Add3Op = Self::add_with_3_args::<Word64Add3Op, Word64, Word64, Word64>);
rt::forward!(Graph as AddShadowyOpIndexNameRef<ShadowyOpIndex, NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource, CheckHomomorphicOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: NameRef, args_4: WeakHomomorphicFixedArrayRef, args_5: i32, args_6: bool, args_7: FeedbackSource) -> *mut CheckHomomorphicOp = Self::add_check_homomorphic_op);
rt::forward!(Graph as AddShadowyOpIndexArrayType<OptionalOpIndex, ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource, CheckMapsOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: OptionalOpIndex, args_4: ZoneCompactSet<MapRef>, args_5: CheckMapsFlags, args_6: FeedbackSource) -> *mut CheckMapsOp = Self::add_check_maps_op_optional_op_index);
rt::forward!(Graph as AddShadowyOpIndexArrayType<OptionalV<Map>, ZoneCompactSet<MapRef>, CheckMapsFlags, FeedbackSource, CheckMapsOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: OptionalV<Map>, args_4: ZoneCompactSet<MapRef>, args_5: CheckMapsFlags, args_6: FeedbackSource) -> *mut CheckMapsOp = Self::add_check_maps_op_map);

impl<T: Copy, U: Copy, V: Copy> AddShadowyOpIndex<RegisterRepresentation, T, U, V, 0, ()> for Graph
where
    V: ConstructWithThrowingOperation<RegisterRepresentation, T, U>,
    FixedArityOperationT<1, V>: InputCount,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: RegisterRepresentation,
        args_3: T,
        args_4: U,
    ) -> *mut V {
        Graph::add_shadowy_op_index_10::<V, RegisterRepresentation, T, U>(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(Graph as AddShadowyOpIndex<bool, *const ConstVector<RegisterRepresentation>, OpEffects, DidntThrowOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: bool, args_3: *const ConstVector<RegisterRepresentation>, args_4: OpEffects) -> *mut DidntThrowOp = Self::add_shadowy_op_index_10::<DidntThrowOp, bool, *const ConstVector<RegisterRepresentation>, OpEffects>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, OptionalOpIndex, ZoneCompactSet<MapRef>, CompareMapsOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: ZoneCompactSet<MapRef>) -> *mut CompareMapsOp = Self::add_optional_op_index::<CompareMapsOp, ZoneCompactSet<MapRef>, HeapObject, Map>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, OptionalOpIndex, JSStackCheckOpKind, JSStackCheckOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: JSStackCheckOpKind) -> *mut JSStackCheckOp = Self::add_optional_op_index::<JSStackCheckOp, JSStackCheckOpKind, Context, LazyFrameState>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, OptionalOpIndex, WasmTypeCheckConfig, WasmTypeCheckOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: WasmTypeCheckConfig) -> *mut WasmTypeCheckOp = Self::add_optional_op_index::<WasmTypeCheckOp, WasmTypeCheckConfig, Object, Map>);

impl<T: Copy, Args2: Copy, Op: Copy, U: Copy> AddAllocationType<ShadowyOpIndex, OptionalV<T>, Args2, Op, U, ()>
    for Graph
where
    Op: Make<U, T, Args2>,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ShadowyOpIndex, args_2: OptionalV<T>, args_3: Args2) -> *mut Op {
        Graph::add_optional_v_2::<Op, Args2, T, U>(this, args, args_2, args_3)
    }
}

rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, ComparisonOpKind, FloatRepresentation, ComparisonOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ComparisonOpKind, args_4: FloatRepresentation) -> *mut ComparisonOp = Self::add_comparison_op_float_representation);
rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, ComparisonOpKind, RegisterRepresentation, ComparisonOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ComparisonOpKind, args_4: RegisterRepresentation) -> *mut ComparisonOp = Self::add_shadowy_op_index_shadowy_op_index::<ComparisonOp, ComparisonOpKind, RegisterRepresentation, Any, Any>);

impl<T: Copy, U: Copy, V: Copy, const N: usize, W: Copy> AddShadowyOpIndex<ShadowyOpIndex, T, *const U, V, N, W>
    for Graph
where
    V: ConstructWithLeftWord<WordWithBits<N>, W, T, *const U>,
    FixedArityOperationT<2, V>: InputCount_2,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: T,
        args_4: *const U,
    ) -> *mut V {
        Graph::add_shadowy_op_index_shadowy_op_index::<V, T, *const U, WordWithBits<N>, W>(
            this, args, args_2, args_3, args_4,
        )
    }
}

rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, FloatBinopOpKind, FloatRepresentation, FloatBinopOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: FloatBinopOpKind, args_4: FloatRepresentation) -> *mut FloatBinopOp = Self::add_shadowy_op_index_shadowy_op_index::<FloatBinopOp, FloatBinopOpKind, FloatRepresentation, Float, Float>);
rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, OverflowCheckedBinopOpKind, WordRepresentation, OverflowCheckedBinopOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: OverflowCheckedBinopOpKind, args_4: WordRepresentation) -> *mut OverflowCheckedBinopOp = Self::add_shadowy_op_index_shadowy_op_index::<OverflowCheckedBinopOp, OverflowCheckedBinopOpKind, WordRepresentation, Word, Word>);
rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, ShiftOpKind, WordRepresentation, ShiftOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShiftOpKind, args_4: WordRepresentation) -> *mut ShiftOp = Self::add_shadowy_op_index_shadowy_op_index::<ShiftOp, ShiftOpKind, WordRepresentation, Word, Word32>);
rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, LoadOpKind, Simd128LoadPairDeinterleaveOpKind, Simd128LoadPairDeinterleaveOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: LoadOpKind, args_4: Simd128LoadPairDeinterleaveOpKind) -> *mut Simd128LoadPairDeinterleaveOp = Self::add_shadowy_op_index_shadowy_op_index::<Simd128LoadPairDeinterleaveOp, LoadOpKind, Simd128LoadPairDeinterleaveOpKind, Word64, Word64>);
rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, Simd128ReplaceLaneOpKind, u8, Simd128ReplaceLaneOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: Simd128ReplaceLaneOpKind, args_4: u8) -> *mut Simd128ReplaceLaneOp = Self::add_shadowy_op_index_shadowy_op_index::<Simd128ReplaceLaneOp, Simd128ReplaceLaneOpKind, u8, Simd128, Any>);
rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, WordBinopOpKind, WordRepresentation, WordBinopOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: WordBinopOpKind, args_4: WordRepresentation) -> *mut WordBinopOp = Self::add_shadowy_op_index_shadowy_op_index::<WordBinopOp, WordBinopOpKind, WordRepresentation, Word, Word>);
rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, ComparisonOpKind, WordRepresentation, ComparisonOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ComparisonOpKind, args_4: WordRepresentation) -> *mut ComparisonOp = Self::add_comparison_op_word_representation);

impl<Args1: Copy> Add<ConstantOpKind, Args1, ConstantOp, ()> for Graph
where
    ConstantOpStorage: New<Args1>,
{
    #[inline(always)]
    unsafe fn add(this: *mut Self, args: ConstantOpKind, args_2: Args1) -> *mut ConstantOp {
        Graph::add_constant_op::<Args1>(this, args, args_2)
    }
}

rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, OptionalOpIndex, RegisterRepresentation, DebugPrintOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: RegisterRepresentation) -> *mut DebugPrintOp = Self::add_debug_print_op);
rt::forward!(Graph as AddShadowyOpIndex<bool, *mut ConstVector<RegisterRepresentation>, OpEffects, DidntThrowOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: bool, args_3: *mut ConstVector<RegisterRepresentation>, args_4: OpEffects) -> *mut DidntThrowOp = Self::add_didnt_throw_op);
rt::forward!(Graph as AddShadowyOpIndexArrayType<ShadowyOpIndex, ShadowyOpIndexVectorWrapper, *const FastApiCallParameters, ConstVector<RegisterRepresentation>, FastApiCallOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: ShadowyOpIndexVectorWrapper, args_5: *const FastApiCallParameters, args_6: ConstVector<RegisterRepresentation>) -> *mut FastApiCallOp = Self::add_fast_api_call_op);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, FindOrderedHashEntryOpKind, FindOrderedHashEntryOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: FindOrderedHashEntryOpKind) -> *mut FindOrderedHashEntryOp = Self::add_find_ordered_hash_entry_op);
rt::forward!(Graph as AddAllocationType<Vector<OpIndex>, bool, *const FrameStateData, FrameStateOp, (), ()>: add(this: *mut Self, args: Vector<OpIndex>, args_2: bool, args_3: *const FrameStateData) -> *mut FrameStateOp = Self::add_frame_state_op_op_index);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndexVectorWrapper, bool, *const FrameStateData, FrameStateOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndexVectorWrapper, args_2: bool, args_3: *const FrameStateData) -> *mut FrameStateOp = Self::add_frame_state_op_shadowy_op_index_vector_wrapper);
rt::forward!(Graph as AddShadowyOpIndexArrayType<ShadowyOpIndex, ShadowyOpIndex, GenericBinopOpKind, LazyDeoptOnThrow, GenericBinopOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: ShadowyOpIndex, args_5: GenericBinopOpKind, args_6: LazyDeoptOnThrow) -> *mut GenericBinopOp = Self::add_generic_binop_op);

impl<Args3: Copy, Op: Copy, T: Copy> AddChangeOpKind<ShadowyOpIndex, ShadowyOpIndex, Args3, LazyDeoptOnThrow, Op, T, ()>
    for Graph
where
    Op: ConstructWithInputAndFrameState<T, Args3>,
    FixedArityOperationT<3, Op>: InputCount_4,
{
    #[inline(always)]
    unsafe fn add(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Args3,
        args_5: LazyDeoptOnThrow,
    ) -> *mut Op {
        Graph::add_lazy_deopt_on_throw::<Op, Args3, T>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<T: Copy> AddChangeOpKind<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, ExternalArrayType, T, (), ()> for Graph
where
    T: ConstructWithBuffer,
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
        Graph::add_shadowy_op_index_4::<T, ExternalArrayType>(this, args, args_2, args_3, args_4, args_5)
    }
}

rt::forward!(Graph as AddChangeOpKind<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, Word32PairBinopOpKind, Word32PairBinopOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: ShadowyOpIndex, args_5: Word32PairBinopOpKind) -> *mut Word32PairBinopOp = Self::add_shadowy_op_index_4::<Word32PairBinopOp, Word32PairBinopOpKind>);
rt::forward!(Graph as AddChangeOpKind<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, Word64AddSub128BinopOpKind, Word64AddSub128BinopOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: ShadowyOpIndex, args_5: Word64AddSub128BinopOpKind) -> *mut Word64AddSub128BinopOp = Self::add_shadowy_op_index_4::<Word64AddSub128BinopOp, Word64AddSub128BinopOpKind>);
rt::forward!(Graph as Add2ShadowyOpIndexesOptionalOpIndex<ShadowyOpIndex, ShadowyOpIndex, usize, NameRef, FeedbackSource, bool, LazyDeoptOnThrow, LoadDictionaryFieldOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: ShadowyOpIndex, args_5: usize, args_6: NameRef, args_7: FeedbackSource, args_8: bool, args_9: LazyDeoptOnThrow) -> *mut LoadDictionaryFieldOp = Self::add_load_dictionary_field_op);
rt::forward!(Graph as AddShadowyOpIndexNameRef<OptionalOpIndex, LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8, LoadOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: LoadOpKind, args_4: MemoryRepresentation, args_5: RegisterRepresentation, args_6: i32, args_7: u8) -> *mut LoadOp = Self::add_load_op);
rt::forward!(Graph as AddShadowyOpIndexNameRef<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, GrowFastElementsMode, FeedbackSource, MaybeGrowFastElementsOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: ShadowyOpIndex, args_5: ShadowyOpIndex, args_6: GrowFastElementsMode, args_7: FeedbackSource) -> *mut MaybeGrowFastElementsOp = Self::add_maybe_grow_fast_elements_op);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, MemoryCopyOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex) -> *mut MemoryCopyOp = Self::add_with_3_args_memory_copy_op);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, CreateArgumentsType, i32, NewArgumentsElementsOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: CreateArgumentsType, args_3: i32) -> *mut NewArgumentsElementsOp = Self::add_shadowy_op_index_11::<NewArgumentsElementsOp, CreateArgumentsType, i32>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, NewArrayOpKind, AllocationType, NewArrayOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: NewArrayOpKind, args_3: AllocationType) -> *mut NewArrayOp = Self::add_shadowy_op_index_11::<NewArrayOp, NewArrayOpKind, AllocationType>);
rt::forward!(Graph as AddAllocationType<i32, RegisterRepresentation, *const i8, ParameterOp, (), ()>: add(this: *mut Self, args: i32, args_2: RegisterRepresentation, args_3: *const i8) -> *mut ParameterOp = Self::add_i32::<ParameterOp, RegisterRepresentation, *const i8>);
rt::forward!(Graph as AddAllocationType<i32, i32, bool, StackSlotOp, (), ()>: add(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> *mut StackSlotOp = Self::add_i32::<StackSlotOp, i32, bool>);
rt::forward!(Graph as AddShadowyOpIndexArrayType<ShadowyOpIndex, RegisterRepresentation, BranchHint, SelectOpImplementation, SelectOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: RegisterRepresentation, args_5: BranchHint, args_6: SelectOpImplementation) -> *mut SelectOp = Self::add_shadowy_op_index_7::<SelectOp, RegisterRepresentation, BranchHint, SelectOpImplementation>);
rt::forward!(Graph as AddShadowyOpIndexArrayType<ShadowyOpIndex, TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>, TransitionAndStoreArrayElementOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: TransitionAndStoreArrayElementOpKind, args_5: MaybeHandle<Map>, args_6: MaybeHandle<Map>) -> *mut TransitionAndStoreArrayElementOp = Self::add_shadowy_op_index_7::<TransitionAndStoreArrayElementOp, TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>>);
rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, Simd128ShuffleOpKind, array<u8, 16>, Simd128ShuffleOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: Simd128ShuffleOpKind, args_4: array<u8, 16>) -> *mut Simd128ShuffleOp = Self::add_shadowy_op_index_shadowy_op_index_3::<Simd128ShuffleOp, Simd128ShuffleOpKind, array<u8, 16>, Simd128, Simd128>);
rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, FeedbackSource, TruncateJSPrimitiveToWord32OrDeoptOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, args_4: FeedbackSource) -> *mut TruncateJSPrimitiveToWord32OrDeoptOp = Self::add_shadowy_op_index_shadowy_op_index_3::<TruncateJSPrimitiveToWord32OrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, FeedbackSource, JSPrimitive, EagerFrameState>);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndex, Simd256BinopOpKind, Simd256BinopOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: Simd256BinopOpKind) -> *mut Simd256BinopOp = Self::add_simd256_binop_op);

impl<Op: Copy> AddShadowyOpIndexArrayType<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, ExternalArrayType, Op>
    for Graph
where
    Op: ConstructWithObjectAndStorage,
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
        Graph::add_shadowy_op_index_external_array_type::<Op>(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

rt::forward!(Graph as AddShadowyOpIndexNameRef<ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, ShadowyOpIndex, LazyDeoptOnThrow, StringLocaleCompareIntlOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: ShadowyOpIndex, args_5: ShadowyOpIndex, args_6: ShadowyOpIndex, args_7: LazyDeoptOnThrow) -> *mut StringLocaleCompareIntlOp = Self::add_string_locale_compare_intl_op);
rt::forward!(Graph as Add2ShadowyOpIndexesOptionalOpIndex<OptionalOpIndex, AtomicRMWOpBinOp, *const StructType, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder, StructAtomicRMWOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: OptionalOpIndex, args_4: AtomicRMWOpBinOp, args_5: *const StructType, args_6: ModuleTypeIndex, args_7: i32, args_8: CheckForNull, args_9: AtomicMemoryOrder) -> *mut StructAtomicRMWOp = Self::add_struct_atomic_rmw_op_optional_op_index);
rt::forward!(Graph as Add2ShadowyOpIndexesOptionalOpIndex<OptionalV<Any>, AtomicRMWOpBinOp, *const StructType, ModuleTypeIndex, i32, CheckForNull, AtomicMemoryOrder, StructAtomicRMWOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: OptionalV<Any>, args_4: AtomicRMWOpBinOp, args_5: *const StructType, args_6: ModuleTypeIndex, args_7: i32, args_8: CheckForNull, args_9: AtomicMemoryOrder) -> *mut StructAtomicRMWOp = Self::add_struct_atomic_rmw_op_any);
rt::forward!(Graph as Add2ShadowyOpIndexes<OptionalOpIndex, *const StructType, ModuleTypeIndex, i32, bool, CheckForNull, optional<u8>, StructGetOp, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: *const StructType, args_4: ModuleTypeIndex, args_5: i32, args_6: bool, args_7: CheckForNull, args_8: optional<u8>) -> *mut StructGetOp = Self::add_struct_get_op);
rt::forward!(Graph as AddShadowyOpIndexOptionalOpIndex<OptionalOpIndex>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: OptionalOpIndex, args_4: *const StructType, args_5: ModuleTypeIndex, args_6: i32, args_7: CheckForNull, args_8: optional<u8>, args_9: WriteBarrierKind, args_10: StructSetOpKind) -> *mut StructSetOp = Self::add_struct_set_op_optional_op_index);
rt::forward!(Graph as AddShadowyOpIndexOptionalOpIndex<OptionalV<EagerFrameState>>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: OptionalV<EagerFrameState>, args_4: *const StructType, args_5: ModuleTypeIndex, args_6: i32, args_7: CheckForNull, args_8: optional<u8>, args_9: WriteBarrierKind, args_10: StructSetOpKind) -> *mut StructSetOp = Self::add_struct_set_op_eager_frame_state);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, Vector<OpIndex>, *const TSCallDescriptor, TailCallOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: Vector<OpIndex>, args_3: *const TSCallDescriptor) -> *mut TailCallOp = Self::add_tail_call_op_op_index);
rt::forward!(Graph as AddAllocationType<ShadowyOpIndex, ShadowyOpIndexVectorWrapper, *const TSCallDescriptor, TailCallOp, (), ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndexVectorWrapper, args_3: *const TSCallDescriptor) -> *mut TailCallOp = Self::add_tail_call_op_shadowy_op_index_vector_wrapper);
rt::forward!(Graph as AddShadowyOpIndex<ShadowyOpIndex, ShadowyOpIndex, ElementsTransitionWithMultipleSources, TransitionElementsKindOrCheckMapOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: ElementsTransitionWithMultipleSources) -> *mut TransitionElementsKindOrCheckMapOp = Self::add_transition_elements_kind_or_check_map_op);
rt::forward!(Graph as AddShadowyOpIndex<OptionalOpIndex, OptionalOpIndex, WasmTypeCheckConfig, WasmTypeCastOp, 0, ()>: add(this: *mut Self, args: ShadowyOpIndex, args_2: OptionalOpIndex, args_3: OptionalOpIndex, args_4: WasmTypeCheckConfig) -> *mut WasmTypeCastOp = Self::add_wasm_type_cast_op);
rt::forward!(Graph as AddShadowyOpIndexNameRef<ShadowyOpIndex, ShadowyOpIndex, WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode, WordBinopDeoptOnOverflowOp>: add(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex, args_3: ShadowyOpIndex, args_4: WordBinopDeoptOnOverflowOpKind, args_5: WordRepresentation, args_6: FeedbackSource, args_7: CheckForMinusZeroMode) -> *mut WordBinopDeoptOnOverflowOp = Self::add_word_binop_deopt_on_overflow_op);
rt::forward!(OpIndexIterator as Deref<OpIndex, 0>: deref(this: Self) -> OpIndex = Self::deref);
rt::forward!(OpIndexIterator as Dec: dec(this: *mut Self) -> *mut Self = Self::dec);
rt::forward!(OpIndexIterator as Ne: ne(this: Self, other: Self) -> bool = Self::ne);
rt::forward!(OperationIterator<*const Graph> as Deref_2<*const Operation>: deref(this: *mut Self) -> *const Operation = Self::deref);
rt::forward!(OperationIterator<*mut Graph> as Deref_2<*mut Operation>: deref(this: *mut Self) -> *mut Operation = Self::deref);
rt::forward!(OperationIterator<*const Graph> as Dec: dec(this: *mut Self) -> *mut Self = Self::dec);
rt::forward!(OperationIterator<*mut Graph> as Dec: dec(this: *mut Self) -> *mut Self = Self::dec);

impl<T: Copy> Ne for OperationIterator<T> {
    #[inline(always)]
    unsafe fn ne(this: Self, other: Self) -> bool { OperationIterator::<T>::ne(this, other) }
}

#[inline(always)]
pub unsafe fn allocate_op_storage(graph: *mut Graph, slot_count: usize) -> *mut usize {
    Graph::allocate(graph, slot_count)
}

impl Block {
    #[inline(always)]
    // DCHECK_EQ(graph_generation, graph.generation());
    // DCHECK(begin.valid());
    // DCHECK(end.valid());
    pub unsafe fn first_operation(this: *const Self, graph: *const Graph) -> *const Operation {
        Graph::get(graph, (*this).begin)
    }

    #[inline(always)]
    // DCHECK_EQ(graph_generation, graph.generation());
    pub unsafe fn last_operation(this: *const Self, graph: *const Graph) -> *const Operation {
        Graph::get(graph, Graph::previous_index(graph, Self::end(this)))
    }

    #[inline(always)]
    // DCHECK_EQ(graph_generation, graph.generation());
    pub unsafe fn last_operation_mut(this: *const Self, graph: *mut Graph) -> *mut Operation {
        Graph::get_mut(graph, Graph::previous_index(graph, Self::end(this)))
    }

    #[inline(always)]
    pub unsafe fn has_phis(this: *const Self, graph: *const Graph) -> bool {
        // TODO(dmercadier): consider re-introducing the invariant that Phis are
        // always at the begining of a block to speed up such functions. Currently,
        // in practice, Phis do not appear after the first non-FrameState non-Constant
        // operation, but this is not enforced.
        // DCHECK_EQ(graph_generation, graph.generation());
        let range = Graph::operations(graph, this);
        let mut begin = iterator_range::begin_2(&raw const range);
        let end = iterator_range::end_2(&raw const range);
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
            rt::dcheck!(!matches!((*this).kind, BlockKind::LoopHeader) || Self::predecessor_count(this) == 1);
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
        // DCHECK_NE(jmp, nullptr);
        // DCHECK_IMPLIES(nxt == nullptr, last_predecessor() == nullptr);
        // DCHECK_IMPLIES(len == 0, last_predecessor() == nullptr);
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
    pub unsafe fn print_dominator_tree(
        this: *const Self,
        tree_symbols: *mut vector<*const i8, allocator<*const i8>>,
        has_next: bool,
    ) {
        // Printing the current node.
        if vector::empty(tree_symbols) {
            // This node is the root of the tree.
            printf(c"B%d\n".as_ptr(), rt::va!(Self::index(this).id()));
            vector::<*const i8, allocator<*const i8>>::push_back(tree_symbols, rt::EMPTY.as_ptr());
        } else {
            // This node is not the root of the tree; we start by printing the
            // connectors of the previous levels.
            for s in rt::values(vector::begin_mut(tree_symbols).__i, vector::end_mut(tree_symbols).__i) {
                printf(c"%s".as_ptr(), rt::va!(s));
            }
            // Then, we print the node id, preceeded by a ╠ or ╚ connector.
            let tree_connector_symbol =
                if has_next { c"╠".as_ptr() as *const [i8; 4] } else { c"╚".as_ptr() as *const [i8; 4] } as *const i8;
            printf(c"%s B%d\n".as_ptr(), rt::va!(tree_connector_symbol, Self::index(this).id()));
            // And we add to the stack a connector to continue this path (if needed)
            // while printing the current node's children.
            let tree_cont_symbol: *const i8 = if has_next { c"║ ".as_ptr() } else { c"  ".as_ptr() };
            vector::push_back_copy(tree_symbols, tree_cont_symbol);
        }
        // Recursively printing the children of this node.
        let mut children = rt::room!(SmallVector<*mut Self, 8>);
        DominatorForwardTreeNode::children(&raw mut children, (*this).base.base);
        let _children = rt::guard(&raw mut children);
        for child in rt::values(SmallVector::begin_mut(&raw mut children), SmallVector::end_mut(&raw mut children)) {
            Self::print_dominator_tree(
                child,
                &mut rt::scoped(vector::new_copy(tree_symbols)).0,
                child != *SmallVector::back_mut(&raw mut children),
            );
        }
        // Removing from the stack the "║" or " " corresponding to this node.
        vector::pop_back(tree_symbols);
    }
}

pub unsafe fn print_print_as_block_header(os: *mut ostream, block_header: PrintAsBlockHeader) -> *mut ostream {
    let block = block_header.block;
    print_block_index(print_str(print_block_kind(os, &Block::kind(block)), c" ".as_ptr()), block_header.block_id);
    if block_header.has_profile {
        ostream::shl_usize(print_str(os, c" PGO Execution Count:".as_ptr()), Block::pgo_execution_count(block));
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
            for at_1 in rt::each(SmallVector::begin_mut(&raw mut range), SmallVector::end_mut(&raw mut range)) {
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

pub unsafe fn print_graph(os: *mut ostream, graph: *const Graph) -> *mut ostream {
    let range = Graph::blocks(graph);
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
        let range_2 = Graph::operations(graph, block);
        let mut begin_2 = iterator_range::begin_2(&raw const range_2);
        let end_2 = iterator_range::end_2(&raw const range_2);
        while begin_2.ne(end_2) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin_2);
            print_str(
                print_operation(
                    print_str(
                        ostream::shl_u32(print___iom_t6(os, setw(5)), Graph::index(graph, op).id()),
                        c": ".as_ptr(),
                    ),
                    op,
                ),
                c"\n".as_ptr(),
            );
            OperationIterator::<*const Graph>::inc(&raw mut begin_2);
        }
        DerefPtrIterator::inc(&raw mut begin);
    }
    os
}

pub unsafe fn print_block_kind(os: *mut ostream, kind: *const BlockKind) -> *mut ostream {
    match *kind {
        BlockKind::LoopHeader => print_str(os, c"LOOP".as_ptr()),
        BlockKind::Merge => print_str(os, c"MERGE".as_ptr()),
        BlockKind::BranchTarget => print_str(os, c"BLOCK".as_ptr()),
    }
}
