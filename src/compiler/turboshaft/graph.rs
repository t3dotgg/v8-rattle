// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/graph.cc, src/compiler/turboshaft/graph.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::{ExternalPointerTag, TagRange};
use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_8e2cf;
use crate::lib::__algorithm::reverse::__Cr_reverse_T_T_54_e3b37;
use crate::lib::__algorithm::upper_bound::{upper_bound_1321, upper_bound_7b3b};
use crate::lib::__iterator::prev::__Cr_prev_T_41_58827;
use crate::lib::__new::launder::launder;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::swap::{__Cr_swap_T_T_41_242e7, __Cr_swap_T_T_41_4e003};
use crate::lib::__vector::vector::vector_const_i8_ptr;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setw};
use crate::opaque::{LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::flags::Flags;
use crate::src::base::iterator::{DerefPtrIterator, iterator_range};
use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_ff5f3};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{VectorOf_265, base_Vector_02473, base_Vector_d161b};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType,
};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{MapRef, NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::simplified_operator::{
    ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::index::{
    Any, BlockIndex, EagerFrameState, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV, ShadowyOpIndex,
    ShadowyOpIndexVectorWrapper, WordWithBits, kSlotsPerId,
};
use crate::src::compiler::turboshaft::loop_unrolling_reducer::LoopUnrollingAnalyzer;
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArgumentsLengthOp_Kind, ArrayAtomicRMWOp,
    ArrayGetOp, ArrayLengthOp, ArraySetOp, ArraySetOp_Kind, AssertNotNullOp, AssumeMapOp, AtomicRMWOp,
    AtomicRMWOp_BinOp, AtomicWord32PairOp, AtomicWord32PairOp_Kind, BigIntBinopOp, BigIntBinopOp_Kind,
    BigIntComparisonOp, BigIntComparisonOp_Kind, BigIntUnaryOp, BigIntUnaryOp_Kind, BitcastWord32PairToFloat64Op,
    BranchOp, CallOp, CatchBlockBeginOp, ChangeOp, ChangeOp_Assumption, ChangeOp_Kind, ChangeOrDeoptOp,
    ChangeOrDeoptOp_Kind, CheckEqualsInternalizedStringOp, CheckExceptionOp, CheckHomomorphicOp, CheckMaglevTypeOp,
    CheckMapsOp, CheckTurboshaftTypeOfOp, CheckedClosureOp, CommentOp, CompareMapsOp, ComparisonOp, ComparisonOp_Kind,
    ConstantOp, ConstantOp_Kind, ConstantOp_Storage, ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp,
    ConvertJSPrimitiveToUntaggedOp_InputAssumptions, ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind, ConvertOp, ConvertOp_Kind, ConvertUntaggedToJSPrimitiveOp,
    ConvertUntaggedToJSPrimitiveOp_InputInterpretation, ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    ConvertWordToSmiOrDeoptOp, ConvertWordToSmiOrDeoptOp_InputInterpretation, DeadOp, DebugBreakOp, DebugPrintOp,
    DeoptimizeIfOp, DeoptimizeOp, DidntThrowOp, DoubleArrayMinMaxOp, DoubleArrayMinMaxOp_Kind, EffectHandler,
    EnsureWritableFastElementsOp, ExternConvertAnyOp, FastApiCallOp, FastApiCallParameters, FindOrderedHashEntryOp,
    FindOrderedHashEntryOp_Kind, FixedArityOperationT, Float64SameValueOp, FloatBinopOp, FloatBinopOp_Kind, FloatIsOp,
    FloatUnaryOp, FloatUnaryOp_Kind, FrameConstantOp, FrameConstantOp_Kind, FrameStateOp, GenericBinopOp,
    GenericBinopOp_Kind, GenericUnopOp, GenericUnopOp_Kind, GetContinuationPreservedEmbedderDataOp, GlobalGetOp,
    GlobalSetOp, GotoOp, IsNullOp, IsRootConstantOp, JSStackCheckOp, JSStackCheckOp_Kind, LoadDataViewElementOp,
    LoadDictionaryFieldOp, LoadExternalPointerOp, LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadOp_Kind,
    LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp, LoadTrustedPointerOp, LoadTypedElementOp,
    MajorGCForCompilerTestingOp, MakeTupleOp, MaybeGrowFastElementsOp, MemoryBarrierOp, MemoryCopyOp, MemoryFillOp,
    NewArgumentsElementsOp, NewArrayOp, NewArrayOp_Kind, NewConsStringOp, NullOp, NumericKind, ObjectIsNumericValueOp,
    ObjectIsOp, ObjectIsOp_InputAssumptions, ObjectIsOp_Kind, OpEffects, Operation, OperationT, OsrValueOp,
    OverflowCheckedBinopOp, OverflowCheckedBinopOp_Kind, OverflowCheckedUnaryOp, OverflowCheckedUnaryOp_Kind,
    ParameterOp, PauseOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProcessWasmArgumentOp, ProjectionOp, RetainOp,
    ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp, SameValueOp, SameValueOp_Mode, SaturatedUint8, SelectOp,
    SelectOp_Implementation, SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, ShiftOp_Kind,
    Simd128BinopOp, Simd128BinopOp_Kind, Simd128ConstantOp, Simd128ExtractLaneOp, Simd128ExtractLaneOp_Kind,
    Simd128LaneMemoryOp, Simd128LaneMemoryOp_LaneKind, Simd128LaneMemoryOp_Mode, Simd128LoadPairDeinterleaveOp,
    Simd128LoadPairDeinterleaveOp_Kind, Simd128LoadTransformOp, Simd128LoadTransformOp_TransformKind,
    Simd128MoveLaneOp, Simd128ReduceOp, Simd128ReduceOp_Kind, Simd128ReplaceLaneOp, Simd128ReplaceLaneOp_Kind,
    Simd128ShiftOp, Simd128ShiftOp_Kind, Simd128ShuffleOp, Simd128ShuffleOp_Kind, Simd128SplatOp, Simd128SplatOp_Kind,
    Simd128TernaryOp, Simd128TernaryOp_Kind, Simd128TestOp, Simd128TestOp_Kind, Simd128UnaryOp, Simd128UnaryOp_Kind,
    Simd256BinopOp, Simd256BinopOp_Kind, Simd256ConstantOp, Simd256Extract128LaneOp, Simd256LoadTransformOp,
    Simd256LoadTransformOp_TransformKind, Simd256ShiftOp, Simd256ShiftOp_Kind, Simd256ShufdOp, Simd256ShufpsOp,
    Simd256SplatOp, Simd256SplatOp_Kind, Simd256TernaryOp, Simd256TernaryOp_Kind, Simd256UnaryOp, Simd256UnaryOp_Kind,
    Simd256UnpackOp, Simd256UnpackOp_Kind, SimdPack128To256Op, StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp,
    StoreDataViewElementOp, StoreMessageOp, StoreOp, StoreTypedElementOp, StringAsWtf16Op, StringAtOp, StringAtOp_Kind,
    StringComparisonOp, StringComparisonOp_Kind, StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp,
    StringLengthOp, StringLocaleCompareIntlOp, StringOrOddballStrictEqualOp, StringPrepareForGetCodeUnitOp,
    StringSliceOp, StringSubstringOp, StringToCaseIntlOp, StringToCaseIntlOp_Kind, StructAtomicRMWOp, StructGetOp,
    StructSetOp, StructSetOp_Kind, SwitchOp, SwitchOp_Case, TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOp_Kind,
    TailCallOp, ToNumberOrNumericOp, TransitionAndStoreArrayElementOp, TransitionAndStoreArrayElementOp_Kind,
    TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp, TrapIfOp, TruncateJSPrimitiveToUntaggedOp,
    TruncateJSPrimitiveToUntaggedOp_InputAssumptions, TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
    TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOp_Kind, TypedArrayLengthOp, UnreachableOp,
    WasmAllocateArrayOp, WasmAllocateStructOp, WasmFXArgBufferOp, WasmIncCoverageCounterOp, WasmRefFuncOp,
    WasmStackCheckOp, WasmTrapOp, WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp, WeakCollectionGetOp,
    Word32PairBinopOp, Word32PairBinopOp_Kind, Word64Add3Op, Word64AddSub128BinopOp, Word64AddSub128BinopOp_Kind,
    Word64MulWideOp, Word64MulWideOp_Kind, WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOp_Kind, WordBinopOp,
    WordBinopOp_Kind, WordUnaryOp, WordUnaryOp_Kind, op_shl_BlockIndex, op_shl_Operation_ref,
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
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object_Conversion;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::PrintF;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_1128;

impl Block {
    /// PrintDominatorTree prints the dominator tree in a format that looks like:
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
    pub unsafe fn PrintDominatorTree(this: *const Self, tree_symbols: *mut vector_const_i8_ptr, has_next: bool) {
        // Printing the current node.
        if vector_const_i8_ptr::empty(tree_symbols) {
            // This node is the root of the tree.
            PrintF(c"B%d\n".as_ptr(), rt::va!(Self::index(this).id()));
            vector_const_i8_ptr::__Cr_push_back_T_780bf(tree_symbols, rt::EMPTY.as_ptr());
        } else {
            // This node is not the root of the tree; we start by printing the
            // connectors of the previous levels.
            for s in
                rt::values(vector_const_i8_ptr::begin(tree_symbols).__i_, vector_const_i8_ptr::end(tree_symbols).__i_)
            {
                PrintF(c"%s".as_ptr(), rt::va!(s));
            }
            // Then, we print the node id, preceeded by a ╠ or ╚ connector.
            let tree_connector_symbol =
                if has_next { c"╠".as_ptr() as *const [i8; 4] } else { c"╚".as_ptr() as *const [i8; 4] } as *const i8;
            PrintF(c"%s B%d\n".as_ptr(), rt::va!(tree_connector_symbol, Self::index(this).id()));
            // And we add to the stack a connector to continue this path (if needed)
            // while printing the current node's children.
            let tree_cont_symbol: *const i8 = if has_next { c"║ ".as_ptr() } else { c"  ".as_ptr() };
            vector_const_i8_ptr::__Cr_push_back_T_7444b(tree_symbols, tree_cont_symbol);
        }
        // Recursively printing the children of this node.
        let mut children = rt::room!(base_SmallVector_fb147<*mut Self, 8>);
        DominatorForwardTreeNode_Block::Children(&raw mut children, (*this).base.base);
        let _children = rt::guard(&raw mut children);
        for child in rt::values(
            <base_SmallVector_fb147<*mut Self, 8>>::begin(&raw mut children),
            <base_SmallVector_fb147<*mut Self, 8>>::end(&raw mut children),
        ) {
            {
                rt::temp!(t_1, vector_const_i8_ptr);
                vector_const_i8_ptr::__Cr_ctor_T_b7b0f(t_1.p(), tree_symbols);
                Self::PrintDominatorTree(
                    child,
                    t_1.live(),
                    child != *<base_SmallVector_fb147<*mut Self, 8>>::back(&raw mut children),
                );
            }
        }
        // Removing from the stack the "║" or " " corresponding to this node.
        vector_const_i8_ptr::__Cr_pop_back_a6347(tree_symbols);
    }
}

pub unsafe fn op_shl_PrintAsBlockHeader(os: *mut ostream, block_header: PrintAsBlockHeader) -> *mut ostream {
    let block = block_header.block;
    op_shl_BlockIndex(
        op_shl_char_traits_i8_i8_ptr(op_shl(os, &Block::kind(block)), c" ".as_ptr()),
        block_header.block_id,
    );
    if block_header.has_profile {
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(os, c" PGO Execution Count:".as_ptr()),
            Block::pgo_execution_count(block),
        );
    }
    if {
        rt::temp!(t_1, base_SmallVector_fb147<*mut Block, 8>);
        Block::Predecessors(t_1.p(), block);
        !<base_SmallVector_fb147<*mut Block, 8>>::empty(t_1.live())
    } {
        op_shl_char_traits_i8_i8_ptr(os, c" <- ".as_ptr());
        let mut first = true;
        {
            let mut range_1 = rt::room!(base_SmallVector_fb147<*mut Block, 8>);
            Block::Predecessors(&raw mut range_1, block);
            let _range_1 = rt::guard(&raw mut range_1);
            for at_1 in rt::each(
                <base_SmallVector_fb147<*mut Block, 8>>::begin(&raw mut range_1),
                <base_SmallVector_fb147<*mut Block, 8>>::end(&raw mut range_1),
            ) {
                let pred = *at_1 as *const Block;
                if !first {
                    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
                }
                op_shl_BlockIndex(os, Block::index(pred));
                first = false;
            }
        }
    }
    os
}

pub unsafe fn op_shl_Graph_ref(os: *mut ostream, graph: *const Graph) -> *mut ostream {
    let range_1 = Graph::blocks_const(graph);
    let mut begin_1 = range_1.base_begin_const_9c209();
    let end_1 = range_1.base_end_const_3780d();
    while !begin_1.op_eq(end_1) {
        let block = begin_1.op_deref();
        op_shl_char_traits_i8_i8_ptr(
            op_shl_PrintAsBlockHeader(
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr()),
                PrintAsBlockHeader::new(block, Graph::has_profile(graph)),
            ),
            c"\n".as_ptr(),
        );
        let range_2 = Graph::operations_const(graph, block);
        let mut begin_2 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_2);
        let end_2 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_2);
        while begin_2.op_ne(end_2) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_2);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_Operation_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(op_shl_i8_char_traits_i8(os, setw(5)), Graph::Index(graph, op).id()),
                        c": ".as_ptr(),
                    ),
                    op,
                ),
                c"\n".as_ptr(),
            );
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_2);
        }
        DerefPtrIterator::<*const Block>::op_inc(&raw mut begin_1);
    }
    os
}

pub unsafe fn op_shl(os: *mut ostream, kind: *const Block_Kind) -> *mut ostream {
    match *kind {
        block_kind::kLoopHeader => return op_shl_char_traits_i8_i8_ptr(os, c"LOOP".as_ptr()),
        block_kind::kMerge => return op_shl_char_traits_i8_i8_ptr(os, c"MERGE".as_ptr()),
        block_kind::kBranchTarget => return op_shl_char_traits_i8_i8_ptr(os, c"BLOCK".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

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
    pub zone_: *mut Zone,
    pub begin_: *mut usize,
    pub end_: *mut usize,
    pub end_cap_: *mut usize,
    pub operation_sizes_: *mut u16,
}

/// A `ReplaceScope` is to overwrite an existing operation.
/// It moves the end-pointer temporarily so that the next emitted operation
/// overwrites an old one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationBuffer_ReplaceScope {
    pub buffer_: *mut OperationBuffer,
    pub replaced_: OpIndex,
    pub old_end_: *mut usize,
    pub old_slot_count_: u16,
}

impl rt::Destroy for OperationBuffer_ReplaceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OperationBuffer_ReplaceScope) { OperationBuffer_ReplaceScope::dtor(this) }
}

impl OperationBuffer_ReplaceScope {
    #[inline]
    pub unsafe fn new(buffer: *mut OperationBuffer, replaced: OpIndex) -> Self {
        let this = Self {
            buffer_: buffer,
            replaced_: replaced,
            old_end_: (*buffer).end_,
            old_slot_count_: OperationBuffer::SlotCount(buffer, replaced),
        };
        (*this.buffer_).end_ = OperationBuffer::Get(this.buffer_, replaced);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).buffer_).end_ = (*this).old_end_;
        // Preserve the original operation size in case it has become smaller.
        *(*(*this).buffer_).operation_sizes_.offset((*this).replaced_.id() as isize) = (*this).old_slot_count_;
        *(*(*this).buffer_).operation_sizes_.offset(
            OpIndex::new_u32(
                (*this)
                    .replaced_
                    .offset()
                    .wrapping_add(((*this).old_slot_count_ as u32).wrapping_mul(size_of::<usize>() as u32)),
            )
            .id()
            .wrapping_sub(1) as isize,
        ) = (*this).old_slot_count_;
    }
}

impl OperationBuffer {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, initial_capacity: usize) -> Self {
        let mut this = Self {
            zone_: zone,
            begin_: std::ptr::null_mut::<usize>(),
            end_: std::ptr::null_mut::<usize>(),
            end_cap_: std::ptr::null_mut::<usize>(),
            operation_sizes_: std::ptr::null_mut::<u16>(),
        };
        this.end_ = Zone::internal_AllocateArray_usize_115_76b27::<usize>(this.zone_, initial_capacity);
        this.begin_ = this.end_;
        this.operation_sizes_ = Zone::internal_AllocateArray_usize_115_76b27::<u16>(
            this.zone_,
            initial_capacity.wrapping_add(1) / kSlotsPerId,
        );
        this.end_cap_ = this.begin_.add(initial_capacity);
        this
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, slot_count: usize) -> *mut usize {
        if (rt::ptr_diff((*this).end_cap_, (*this).end_) as usize) < slot_count {
            Self::Grow(this, (Self::capacity(this) as usize).wrapping_add(slot_count));
        }
        let result = (*this).end_;
        (*this).end_ = (*this).end_.add(slot_count);
        let idx = Self::Index(this, result);
        // Store the size in both for the first and last id corresponding to the new
        // operation. This enables iteration in both directions. The two id's are
        // the same if the operation is small.
        *(*this).operation_sizes_.offset(idx.id() as isize) = slot_count as u16;
        *(*this).operation_sizes_.offset(
            OpIndex::new_u32(idx.offset().wrapping_add((slot_count as u32).wrapping_mul(size_of::<usize>() as u32)))
                .id()
                .wrapping_sub(1) as isize,
        ) = slot_count as u16;
        result
    }

    #[inline]
    pub unsafe fn RemoveLast(this: *mut Self) {
        let slot_count = *(*this).operation_sizes_.offset(Self::EndIndex(this).id().wrapping_sub(1) as isize) as usize;
        (*this).end_ = (*this).end_.offset((slot_count as isize).wrapping_neg());
    }

    #[inline]
    pub unsafe fn Index_Operation_ref(this: *const Self, op: *const Operation) -> OpIndex {
        Self::Index(this, op as *const usize)
    }

    #[inline]
    pub unsafe fn Index(this: *const Self, ptr: *const usize) -> OpIndex {
        OpIndex::new_u32((ptr as usize).wrapping_sub((*this).begin_ as usize) as u32)
    }

    #[inline]
    pub unsafe fn Get(this: *mut Self, idx: OpIndex) -> *mut usize {
        ((*this).begin_ as usize).wrapping_add(idx.offset() as usize) as *mut usize
    }

    #[inline]
    pub unsafe fn SlotCount(this: *mut Self, idx: OpIndex) -> u16 {
        *(*this).operation_sizes_.offset(idx.id() as isize)
    }

    #[inline]
    pub unsafe fn Get_const(this: *const Self, idx: OpIndex) -> *const usize {
        ((*this).begin_ as usize).wrapping_add(idx.offset() as usize) as *const usize
    }

    #[inline]
    pub unsafe fn Next(this: *const Self, idx: OpIndex) -> OpIndex {
        let result = OpIndex::new_u32(idx.offset().wrapping_add(
            (*(*this).operation_sizes_.offset(idx.id() as isize) as u32).wrapping_mul(size_of::<usize>() as u32),
        ));
        result
    }

    #[inline]
    pub unsafe fn Previous(this: *const Self, idx: OpIndex) -> OpIndex {
        let result = OpIndex::new_u32(
            idx.offset().wrapping_sub(
                (*(*this).operation_sizes_.offset(idx.id().wrapping_sub(1) as isize) as u32)
                    .wrapping_mul(size_of::<usize>() as u32),
            ),
        );
        result
    }

    /// Offset of the first operation.
    #[inline]
    pub unsafe fn BeginIndex(this: *const Self) -> OpIndex { OpIndex::new_u32(0) }

    /// One-past-the-end offset.
    #[inline]
    pub unsafe fn EndIndex(this: *const Self) -> OpIndex { Self::Index(this, (*this).end_) }

    #[inline]
    pub unsafe fn size(this: *const Self) -> u32 { rt::ptr_diff((*this).end_, (*this).begin_) as u32 }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { rt::ptr_diff((*this).end_cap_, (*this).begin_) as u32 }

    #[inline]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let size = Self::size(this) as usize;
        let capacity = Self::capacity(this) as usize;
        let mut new_capacity: usize = 2 * capacity;
        while new_capacity < min_capacity {
            new_capacity = new_capacity.wrapping_mul(2);
        }
        let _cmp = CmpLTImpl_usize_usize(new_capacity, u32::MAX as usize / size_of::<usize>());
        rt::check!(
            _cmp,
            V8_Fatal,
            c"new_capacity < std::numeric_limits<uint32_t>::max() / sizeof(OperationStorageSlot)"
        );
        let new_buffer = Zone::internal_AllocateArray_usize_115_76b27::<usize>((*this).zone_, new_capacity);
        rt::memcpy(new_buffer as *mut rt::c_void, (*this).begin_ as *const rt::c_void, size * size_of::<usize>());
        let new_operation_sizes =
            Zone::internal_AllocateArray_usize_115_76b27::<u16>((*this).zone_, new_capacity / kSlotsPerId);
        rt::memcpy(
            new_operation_sizes as *mut rt::c_void,
            (*this).operation_sizes_ as *const rt::c_void,
            size / kSlotsPerId * size_of::<u16>(),
        );
        (*this).begin_ = new_buffer;
        (*this).end_ = new_buffer.add(size);
        (*this).end_cap_ = new_buffer.add(new_capacity);
        (*this).operation_sizes_ = new_operation_sizes;
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) { (*this).end_ = (*this).begin_; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DominatorForwardTreeNode_Block {
    pub neighboring_child_: *mut Block,
    pub last_child_: *mut Block,
}

impl DominatorForwardTreeNode_Block {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { neighboring_child_: std::ptr::null_mut::<Block>(), last_child_: std::ptr::null_mut::<Block>() }
    }

    // A class storing a forward representation of the dominator tree, since the
    // regular dominator tree is represented as pointers from the children to
    // parents rather than parents to children.

    #[inline]
    pub unsafe fn AddChild(this: *mut Self, next: *mut Block) {
        (*next).base.base.neighboring_child_ = (*this).last_child_;
        (*this).last_child_ = next;
    }

    #[inline]
    pub unsafe fn LastChild(self) -> *mut Block { self.last_child_ }

    #[inline]
    pub unsafe fn NeighboringChild(self) -> *mut Block { self.neighboring_child_ }

    #[inline]
    pub unsafe fn Children(ret: *mut base_SmallVector_fb147<*mut Block, 8>, this: Self) {
        <base_SmallVector_fb147<*mut Block, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        let mut child = this.last_child_;
        while !child.is_null() {
            <base_SmallVector_fb147<*mut Block, 8>>::base_push_back_T_935c9(ret, child);
            child = (*child).base.base.neighboring_child_;
        }
        __Cr_reverse_T_T_54_e3b37::<*mut Block>(
            <base_SmallVector_fb147<*mut Block, 8>>::begin(ret),
            <base_SmallVector_fb147<*mut Block, 8>>::end(ret),
        );
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomAccessStackDominatorNode_Block {
    pub base: DominatorForwardTreeNode_Block,
    /// Myers' original datastructure requires to often check jmp_->len_, which is
    /// not so great on modern computers (memory access, caches & co). To speed up
    /// things a bit, we store here jmp_len_.
    pub jmp_len_: i32,
    pub len_: i32,
    pub nxt_: *mut Block,
    pub jmp_: *mut Block,
}

impl RandomAccessStackDominatorNode_Block {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: DominatorForwardTreeNode_Block::new(),
            jmp_len_: 0,
            len_: 0,
            nxt_: std::ptr::null_mut::<Block>(),
            jmp_: std::ptr::null_mut::<Block>(),
        }
    }

    #[inline]
    pub unsafe fn GetDominator(this: *const Self) -> *mut Block { (*this).nxt_ }

    #[inline]
    pub unsafe fn Depth(this: *const Self) -> i32 { (*this).len_ }

    #[inline]
    pub unsafe fn SetAsDominatorRoot(this: *mut Self) {
        (*this).jmp_ = this as *mut Block;
        (*this).nxt_ = std::ptr::null_mut::<Block>();
        (*this).len_ = 0;
        (*this).jmp_len_ = 0;
    }

    // This class represents a node of a dominator tree implemented using Myers'
    // Random-Access Stack (see
    // https://publications.mpi-cbg.de/Myers_1983_6328.pdf). This datastructure
    // enables searching for a predecessor of a node in log(h) time, where h is
    // the height of the dominator tree.

    #[inline]
    pub unsafe fn SetDominator(this: *mut Self, dominator: *mut Block) {
        // Determining the jmp pointer
        let mut t = (*dominator).base.jmp_;
        if (*dominator).base.len_.wrapping_sub((*t).base.len_) == (*t).base.len_.wrapping_sub((*t).base.jmp_len_) {
            t = (*t).base.jmp_;
        } else {
            t = dominator;
        }
        // Initializing fields
        (*this).nxt_ = dominator;
        (*this).jmp_ = t;
        (*this).len_ = (*dominator).base.len_.wrapping_add(1);
        (*this).jmp_len_ = (*(*this).jmp_).base.len_;
        DominatorForwardTreeNode_Block::AddChild(dominator as *mut DominatorForwardTreeNode_Block, this as *mut Block);
    }

    /// Returns the lowest common dominator of {this} and {other}.
    #[inline]
    pub unsafe fn GetCommonDominator(this: *const Self, other: *mut Self) -> *mut Block {
        let mut a = this;
        let mut b = other as *const Self;
        if (*b).len_ > (*a).len_ {
            // Swapping |a| and |b| so that |a| always has a greater length.
            __Cr_swap_T_T_41_4e003::<*const Self>(&raw mut a, &raw mut b);
        }
        // Going up the dominators of |a| in order to reach the level of |b|.
        while (*a).len_ != (*b).len_ {
            if (*a).jmp_len_ >= (*b).len_ {
                a = (*a).jmp_ as *const Self;
            } else {
                a = (*a).nxt_ as *const Self;
            }
        }
        // Going up the dominators of |a| and |b| simultaneously until |a| == |b|
        while a != b {
            if (*a).jmp_ == (*b).jmp_ {
                // We found a common dominator, but we actually want to find the smallest
                // one, so we go down in the current subtree.
                a = (*a).nxt_ as *const Self;
                b = (*b).nxt_ as *const Self;
            } else {
                a = (*a).jmp_ as *const Self;
                b = (*b).jmp_ as *const Self;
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
    pub current_: *const Block,
}

impl PredecessorIterator {
    #[inline]
    pub unsafe fn new(block: *const Block) -> Self { Self { current_: block } }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.current_ == other.current_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    #[inline]
    pub unsafe fn op_deref(self) -> *const Block { self.current_ }
}

/// An iterable wrapper for the predecessors of a block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NeighboringPredecessorIterable {
    pub begin_: *const Block,
}

impl NeighboringPredecessorIterable {
    #[inline]
    pub unsafe fn new(begin: *const Block) -> Self { Self { begin_: begin } }

    #[inline]
    pub unsafe fn begin(self) -> PredecessorIterator { PredecessorIterator::new(self.begin_) }

    #[inline]
    pub unsafe fn end(self) -> PredecessorIterator { PredecessorIterator::new(std::ptr::null::<Block>()) }
}

/// A basic block
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub base: RandomAccessStackDominatorNode_Block,
    pub kind_: Block_Kind,
    pub begin_: OpIndex,
    pub end_: OpIndex,
    pub index_: BlockIndex,
    pub last_predecessor_: *mut Block,
    pub neighboring_predecessor_: *mut Block,
    pub single_loop_predecessor_: *mut Block,
    pub predecessor_count_: u32,
    pub origin_: *const Block,
    /// The {custom_data_} field can be used by algorithms to temporarily store
    /// block-specific data. This field is not preserved when constructing a new
    /// output graph and algorithms cannot rely on this field being properly reset
    /// after previous uses.
    pub custom_data_: u32,
    pub pgo_execution_count_: usize,
}

pub type Block_Kind = u8;
pub mod block_kind {
    pub const kMerge: u8 = 0;
    pub const kLoopHeader: u8 = 1;
    pub const kBranchTarget: u8 = 2;
}

impl Block {
    #[inline]
    pub unsafe fn new(kind: Block_Kind) -> Self {
        Self {
            base: RandomAccessStackDominatorNode_Block::new(),
            kind_: kind,
            begin_: OpIndex::Invalid(),
            end_: OpIndex::Invalid(),
            index_: BlockIndex::Invalid(),
            last_predecessor_: std::ptr::null_mut::<Self>(),
            neighboring_predecessor_: std::ptr::null_mut::<Self>(),
            single_loop_predecessor_: std::ptr::null_mut::<Self>(),
            predecessor_count_: 0,
            origin_: std::ptr::null::<Self>(),
            custom_data_: 0,
            pgo_execution_count_: 0,
        }
    }

    #[inline]
    pub unsafe fn IsLoop(this: *const Self) -> bool { (*this).kind_ == block_kind::kLoopHeader }

    #[inline]
    pub unsafe fn IsMerge(this: *const Self) -> bool { (*this).kind_ == block_kind::kMerge }

    #[inline]
    pub unsafe fn IsBranchTarget(this: *const Self) -> bool { (*this).kind_ == block_kind::kBranchTarget }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> Block_Kind { (*this).kind_ }

    #[inline]
    pub unsafe fn SetKind(this: *mut Self, kind: Block_Kind) { (*this).kind_ = kind; }

    #[inline]
    pub unsafe fn index(this: *const Self) -> BlockIndex { (*this).index_ }

    #[inline]
    pub unsafe fn Contains(this: *const Self, op_idx: OpIndex) -> bool {
        (*this).begin_.op_le(op_idx) && op_idx.op_lt((*this).end_)
    }

    #[inline]
    pub unsafe fn IsBound(this: *const Self) -> bool { (*this).index_.op_ne(BlockIndex::Invalid()) }

    #[inline]
    pub unsafe fn Predecessors(ret: *mut base_SmallVector_fb147<*mut Self, 8>, this: *const Self) {
        <base_SmallVector_fb147<*mut Self, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(ret);
        let _result = rt::guard(ret);
        let mut pred = (*this).last_predecessor_;
        while !pred.is_null() {
            <base_SmallVector_fb147<*mut Self, 8>>::base_push_back_T_935c9(ret, pred);
            pred = (*pred).neighboring_predecessor_;
        }
        __Cr_reverse_T_T_54_e3b37::<*mut Self>(
            <base_SmallVector_fb147<*mut Self, 8>>::begin(ret),
            <base_SmallVector_fb147<*mut Self, 8>>::end(ret),
        );
        core::mem::forget(_result);
    }

    /// Returns an iterable object (defining begin() and end()) to iterate over the
    /// block's predecessors.
    #[inline]
    pub unsafe fn PredecessorsIterable(this: *const Self) -> NeighboringPredecessorIterable {
        NeighboringPredecessorIterable::new((*this).last_predecessor_)
    }

    #[inline]
    pub unsafe fn PredecessorCount(this: *const Self) -> i32 { (*this).predecessor_count_ as i32 }

    pub const kInvalidPredecessorIndex: i32 = -1;
}

pub static Block_kInvalidPredecessorIndex_: rt::Const<i32> = rt::Const::new(Block::kInvalidPredecessorIndex);

impl Block {
    /// Returns the index of {target} in the predecessors of the current Block.
    /// If {target} is not a direct predecessor, returns -1.
    #[inline]
    pub unsafe fn GetPredecessorIndex(this: *const Self, target: *const Self) -> i32 {
        let mut pred_count: i32 = 0;
        let mut pred_reverse_index: i32 = -1;
        let mut pred = (*this).last_predecessor_;
        while !pred.is_null() {
            if pred as *const Self == target {
                pred_reverse_index = pred_count;
            }
            pred_count = pred_count.wrapping_add(1);
            pred = (*pred).neighboring_predecessor_;
        }
        if pred_reverse_index == -1 {
            return Self::kInvalidPredecessorIndex;
        }
        pred_count.wrapping_sub(pred_reverse_index).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn LastPredecessor(this: *const Self) -> *mut Self { (*this).last_predecessor_ }

    #[inline]
    pub unsafe fn NeighboringPredecessor(this: *const Self) -> *mut Self { (*this).neighboring_predecessor_ }

    #[inline]
    pub unsafe fn HasPredecessors(this: *const Self) -> bool { !(*this).last_predecessor_.is_null() }

    #[inline]
    pub unsafe fn ResetLastPredecessor(this: *mut Self) {
        (*this).last_predecessor_ = std::ptr::null_mut::<Self>();
        (*this).predecessor_count_ = 0;
    }

    #[inline]
    pub unsafe fn ResetAllPredecessors(this: *mut Self) {
        let mut pred = (*this).last_predecessor_;
        (*this).last_predecessor_ = std::ptr::null_mut::<Self>();
        while !(*pred).neighboring_predecessor_.is_null() {
            let tmp = (*pred).neighboring_predecessor_;
            (*pred).neighboring_predecessor_ = std::ptr::null_mut::<Self>();
            pred = tmp;
        }
        (*this).predecessor_count_ = 0;
    }

    #[inline]
    pub unsafe fn single_loop_predecessor(this: *const Self) -> *mut Self { (*this).single_loop_predecessor_ }

    #[inline]
    pub unsafe fn SetSingleLoopPredecessor(this: *mut Self, single_loop_predecessor: *mut Self) {
        (*this).single_loop_predecessor_ = single_loop_predecessor;
    }

    /// The block from the previous graph which produced the current block. This
    /// has to be updated to be the last block that contributed operations to the
    /// current block to ensure that phi nodes are created correctly.
    #[inline]
    pub unsafe fn SetOrigin(this: *mut Self, origin: *const Self) { (*this).origin_ = origin; }

    /// The block from the input graph that is equivalent as a predecessor. It is
    /// only available for bound blocks and it does *not* refer to an equivalent
    /// block as a branch destination.
    #[inline]
    pub unsafe fn OriginForBlockEnd(this: *const Self) -> *const Self { (*this).origin_ }

    #[inline]
    pub unsafe fn OriginForLoopHeader(this: *const Self) -> *const Self { (*this).origin_ }

    #[inline]
    pub unsafe fn IsComplete(this: *const Self) -> bool { (*this).end_.valid() }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> OpIndex { (*this).begin_ }

    #[inline]
    pub unsafe fn end(this: *const Self) -> OpIndex { (*this).end_ }

    /// Returns an approximation of the number of operations contained in this
    /// block, by counting how many slots it contains. Depending on the size of the
    /// operations it contains, this could be exactly how many operations it
    /// contains, or it could be less.
    #[inline]
    pub unsafe fn OpCountUpperBound(this: *const Self) -> i32 {
        Self::end(this).id().wrapping_sub(Self::begin(this).id()) as i32
    }
}

pub type Block_CustomDataKind = i32;
pub mod block_custom_data_kind {
    /// No custom data has been set for this block.
    pub const kUnset: i32 = 0;
    pub const kPhiInputIndex: i32 = 1;
    pub const kDeferredInSchedule: i32 = 2;
}

impl Block {
    #[inline]
    pub unsafe fn set_custom_data(this: *mut Self, data: u32, kind_for_debug_check: Block_CustomDataKind) {
        (*this).custom_data_ = data;
    }

    #[inline]
    pub unsafe fn get_custom_data(this: *const Self, kind_for_debug_check: Block_CustomDataKind) -> u32 {
        (*this).custom_data_
    }

    #[inline]
    pub unsafe fn set_pgo_execution_count(this: *mut Self, count: usize) { (*this).pgo_execution_count_ = count; }

    #[inline]
    pub unsafe fn pgo_execution_count(this: *const Self) -> usize { (*this).pgo_execution_count_ }

    /// AddPredecessor should never be called directly except from Assembler's
    /// AddPredecessor and SplitEdge methods, which takes care of maintaining
    /// split-edge form.
    #[inline]
    pub unsafe fn AddPredecessor(this: *mut Self, predecessor: *mut Self) {
        (*predecessor).neighboring_predecessor_ = (*this).last_predecessor_;
        (*this).last_predecessor_ = predecessor;
        (*this).predecessor_count_ = (*this).predecessor_count_.wrapping_add(1);
    }
}

impl PredecessorIterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current_ = Block::NeighboringPredecessor((*this).current_);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph {
    pub origin_: Graph_Origin,
    pub operations_: OperationBuffer,
    pub bound_blocks_: ZoneVector<*mut Block>,
    /// The next two fields essentially form a `ZoneVector` but with pointer
    /// stability for the `Block` elements. That is, `all_blocks_` contains
    /// pointers to (potentially non-contiguous) Zone-allocated `Block`s.
    /// Each pointer in `all_blocks_` points to already allocated space, but they
    /// are only properly value-initialized up to index `next_block_`.
    pub all_blocks_: base_Vector_02473<*mut Block>,
    pub next_block_: usize,
    pub op_to_block_: GrowingOpIndexSidetable<BlockIndex>,
    /// When `ReorderBlocks` is called, `block_permutation_` contains the original
    /// order of blocks in order to provide a proper OpIndex->Block mapping for
    /// `BlockOf`. In non-reordered graphs, this vector is empty.
    pub block_permutation_: ZoneVector<*mut Block>,
    pub graph_zone_: *mut Zone,
    pub source_positions_: GrowingOpIndexSidetable<SourcePosition>,
    pub operation_origins_: GrowingOpIndexSidetable<OpIndex>,
    pub dominator_tree_depth_: u32,
    /// {max_merge_pred_count_} stores the maximum number of predecessors that any
    /// Merge in the graph has.
    pub max_merge_pred_count_: u32,
    pub operation_types_: GrowingOpIndexSidetable<Type>,
    pub companion_: *mut Graph,
    pub has_profile_: bool,
    // Phase specific data.
    // For some reducers/phases, we use the graph to pass data around. These data
    // should always be invalidated at the end of the graph copy.
    pub loop_unrolling_analyzer_: *mut LoopUnrollingAnalyzer,
    /// {stack_checks_to_remove_} contains the BlockIndex of loop headers whose
    /// stack checks should be removed.
    /// TODO(dmercadier): using the Zone for a resizable structure is not great
    /// (because it tends to waste memory), but using a newed/malloced structure in
    /// the Graph means that we have to remember to delete/free it, which isn't
    /// convenient, because Zone memory typically isn't manually deleted (and the
    /// Graph thus isn't). Still, it's probably not a big deal, because
    /// {stack_checks_to_remove_} should never contain more than a handful of
    /// items, and thus shouldn't waste too much memory.
    pub stack_checks_to_remove_: ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32,
}

pub type Graph_Origin = i32;
pub mod graph_origin {
    pub const kInvalid: i32 = 0;
    pub const kCreatedFromTurbofan: i32 = 1;
    pub const kCreatedFromMaglev: i32 = 2;
    pub const kPureTurboshaft: i32 = 3;
}

impl Graph {
    /// A big initial capacity prevents many growing steps. It also makes sense
    /// because the graph and its memory is recycled for following phases.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph_zone: *mut Zone, origin: Graph_Origin, initial_capacity: usize) {
        (*this).origin_ = origin;
        (*this).operations_ = OperationBuffer::new(graph_zone, initial_capacity);
        (*this).bound_blocks_ = ZoneVector::<*mut Block>::new(graph_zone);
        (*this).all_blocks_ = base_Vector_02473::<*mut Block>::new();
        (*this).next_block_ = 0;
        (*this).op_to_block_ = GrowingOpIndexSidetable::<BlockIndex>::new(graph_zone, this);
        (*this).block_permutation_ = ZoneVector::<*mut Block>::new(graph_zone);
        (*this).graph_zone_ = graph_zone;
        (*this).source_positions_ = GrowingOpIndexSidetable::<SourcePosition>::new(graph_zone, this);
        (*this).operation_origins_ = GrowingOpIndexSidetable::<OpIndex>::new(graph_zone, this);
        (*this).dominator_tree_depth_ = 0;
        (*this).max_merge_pred_count_ = 0;
        (*this).operation_types_ = GrowingOpIndexSidetable::<Type>::new(graph_zone, this);
        (*this).companion_ = std::ptr::null_mut::<Self>();
        (*this).has_profile_ = false;
        (*this).loop_unrolling_analyzer_ = std::ptr::null_mut::<LoopUnrollingAnalyzer>();
        ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32::internal_ctor_Zone_ptr_usize_1416e(
            &raw mut (*this).stack_checks_to_remove_,
            graph_zone,
            0,
        );
    }

    /// Reset the graph to recycle its memory.
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        OperationBuffer::Reset(&raw mut (*this).operations_);
        ZoneVector::<*mut Block>::internal_clear_b4641(&raw mut (*this).bound_blocks_);
        // No need to explicitly reset `all_blocks_`, since we will placement-new
        // new blocks into it, reusing the already allocated backing storage.
        (*this).next_block_ = 0;
        GrowingSidetable::<BlockIndex, OpIndex>::detail_Reset_da08f(&raw mut (*this).op_to_block_.base);
        ZoneVector::<*mut Block>::internal_clear_b4641(&raw mut (*this).block_permutation_);
        GrowingSidetable::<SourcePosition, OpIndex>::detail_Reset_9bd86(&raw mut (*this).source_positions_.base);
        GrowingSidetable::<OpIndex, OpIndex>::detail_Reset_40261(&raw mut (*this).operation_origins_.base);
        GrowingSidetable::<Type, OpIndex>::detail_Reset_51d97(&raw mut (*this).operation_types_.base);
        (*this).dominator_tree_depth_ = 0;
        (*this).max_merge_pred_count_ = 0;
        // Do not reset of graph_kind_ as it is propagated along
        // the phases.
    }

    #[inline(always)]
    pub unsafe fn Get_const(this: *const Self, i: OpIndex) -> *const Operation {
        // `Operation` contains const fields and can be overwritten with placement
        // new. Therefore, std::launder is necessary to avoid undefined behavior.
        let ptr = launder::<*const Operation>(
            OperationBuffer::Get_const(&raw const (*this).operations_, i) as *const Operation
        );
        // Detect invalid memory by checking if opcode is valid.
        ptr
    }

    #[inline(always)]
    pub unsafe fn Get(this: *mut Self, i: OpIndex) -> *mut Operation {
        // `Operation` contains const fields and can be overwritten with placement
        // new. Therefore, std::launder is necessary to avoid undefined behavior.
        let ptr = launder::<*mut Operation>(OperationBuffer::Get(&raw mut (*this).operations_, i) as *mut Operation);
        // Detect invalid memory by checking if opcode is valid.
        ptr
    }

    #[inline]
    pub unsafe fn KillOperation(this: *mut Self, i: OpIndex) { Self::Replace_DeadOp(this, i); }

    #[inline]
    pub unsafe fn StartBlock(this: *mut Self) -> *mut Block { Self::Get_BlockIndex(this, BlockIndex::new_u32(0)) }

    #[inline]
    pub unsafe fn StartBlock_const(this: *const Self) -> *const Block {
        Self::Get_BlockIndex_const(this, BlockIndex::new_u32(0))
    }

    #[inline]
    pub unsafe fn Get_BlockIndex(this: *mut Self, i: BlockIndex) -> *mut Block {
        *ZoneVector::<*mut Block>::op_index(&raw mut (*this).bound_blocks_, i.id() as usize)
    }

    #[inline]
    pub unsafe fn Get_BlockIndex_const(this: *const Self, i: BlockIndex) -> *const Block {
        *ZoneVector::<*mut Block>::op_index_const(&raw const (*this).bound_blocks_, i.id() as usize)
    }

    #[inline]
    pub unsafe fn Index(this: *const Self, op: *const Operation) -> OpIndex {
        let result = OperationBuffer::Index_Operation_ref(&raw const (*this).operations_, op);
        result
    }

    #[inline]
    pub unsafe fn BlockOf(this: *const Self, index: OpIndex) -> BlockIndex {
        let mut it: *const *mut Block = if ZoneVector::<*mut Block>::empty(&raw const (*this).block_permutation_) {
            upper_bound_7b3b(
                ZoneVector::<*mut Block>::begin_const(&raw const (*this).bound_blocks_),
                ZoneVector::<*mut Block>::end_const(&raw const (*this).bound_blocks_),
                &raw const index,
                Graph_BlockOf_Lambda_686 { _empty: 0 },
            )
        } else {
            upper_bound_1321(
                ZoneVector::<*mut Block>::begin_const(&raw const (*this).block_permutation_),
                ZoneVector::<*mut Block>::end_const(&raw const (*this).block_permutation_),
                &raw const index,
                Graph_BlockOf_Lambda_691 { _empty: 0 },
            )
        };
        it = __Cr_prev_T_41_58827::<*mut Block>(it);
        Block::index(*it)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph_BlockOf_Lambda_686 {
    pub _empty: u8,
}

impl Graph_BlockOf_Lambda_686 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: OpIndex, b: *const Block) -> bool { value.op_lt((*b).begin_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph_BlockOf_Lambda_691 {
    pub _empty: u8,
}

impl Graph_BlockOf_Lambda_691 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: OpIndex, b: *const Block) -> bool { value.op_lt((*b).begin_) }
}

impl Graph {
    #[inline]
    pub unsafe fn SetBlockOf(this: *mut Self, block: BlockIndex, op: OpIndex) {
        *GrowingOpIndexSidetable::<BlockIndex>::turboshaft_op_index_OpIndex_c31f4(&raw mut (*this).op_to_block_, op) =
            block;
    }

    #[inline]
    pub unsafe fn BlockIndexOf(this: *const Self, op: OpIndex) -> BlockIndex {
        *GrowingOpIndexSidetable::<BlockIndex>::turboshaft_op_index_OpIndex_const_ed6d6(
            &raw const (*this).op_to_block_,
            op,
        )
    }

    #[inline]
    pub unsafe fn BlockIndexOf_Operation_ref(this: *const Self, op: *const Operation) -> BlockIndex {
        *GrowingOpIndexSidetable::<BlockIndex>::turboshaft_op_index_OpIndex_const_ed6d6(
            &raw const (*this).op_to_block_,
            Self::Index(this, op),
        )
    }

    #[inline]
    pub unsafe fn NextIndex(this: *const Self, idx: OpIndex) -> OpIndex {
        let next = OperationBuffer::Next(&raw const (*this).operations_, idx);
        next
    }

    #[inline]
    pub unsafe fn PreviousIndex(this: *const Self, idx: OpIndex) -> OpIndex {
        let prev = OperationBuffer::Previous(&raw const (*this).operations_, idx);
        prev
    }

    #[inline]
    pub unsafe fn LastOperation(this: *const Self) -> OpIndex {
        Self::PreviousIndex(this, Self::next_operation_index(this))
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, slot_count: usize) -> *mut usize {
        OperationBuffer::Allocate(&raw mut (*this).operations_, slot_count)
    }

    #[inline]
    pub unsafe fn RemoveLast(this: *mut Self) {
        Self::DecrementInputUses(
            this,
            iterator_range::<Graph_OperationIterator<*mut Self>>::base_rbegin_const_a117b(&Self::AllOperations(this))
                .__Cr_op_deref_const_6a984(),
        );
        OperationBuffer::RemoveLast(&raw mut (*this).operations_);
    }

    #[inline(always)]
    pub unsafe fn Add_AbortCSADcheckOp_ShadowyOpIndex(this: *mut Self, args: ShadowyOpIndex) -> *mut AbortCSADcheckOp {
        let op = FixedArityOperationT::<1, AbortCSADcheckOp>::turboshaft_New_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_1390_95ac9(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<AbortCSADcheckOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_AllocateOp_6230(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> *mut AllocateOp {
        let op = FixedArityOperationT::<1, AllocateOp>::New_ShadowyOpIndex_d2a1(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<AllocateOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_3f23(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: StrongAlias<SharedFlagTag, bool>,
        args_3: bool,
    ) -> *mut AnyConvertExternOp {
        let op = FixedArityOperationT::<1, AnyConvertExternOp>::New_ShadowyOpIndex_SharedFlag_bool(
            this, args, args_2, args_3,
        );
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<AnyConvertExternOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ArgumentsLengthOp_Kind_i32(
        this: *mut Self,
        args: ArgumentsLengthOp_Kind,
        args_2: i32,
    ) -> *mut ArgumentsLengthOp {
        let op = FixedArityOperationT::<0, ArgumentsLengthOp>::New_Kind_i32(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<ArgumentsLengthOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ArrayAtomicRMWOp_f7ab(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOp_BinOp,
        args_6: ValueType,
        args_7: StrongAlias<SharedFlagTag, bool>,
        args_8: AtomicMemoryOrder,
    ) -> *mut ArrayAtomicRMWOp {
        let op = ArrayAtomicRMWOp::New(
            this,
            args.to_V_Union_WasmArray_WasmNull_Union_WasmArray_WasmNull(),
            args_2.to_V_Word32_Word32(),
            args_3.base,
            OptionalV::<Any>::new_OptionalOpIndex(args_4),
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::IncrementInputUses_ArrayAtomicRMWOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ArrayAtomicRMWOp_288c(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: OptionalV<Any>,
        args_5: AtomicRMWOp_BinOp,
        args_6: ValueType,
        args_7: StrongAlias<SharedFlagTag, bool>,
        args_8: AtomicMemoryOrder,
    ) -> *mut ArrayAtomicRMWOp {
        let op = ArrayAtomicRMWOp::New(
            this,
            args.to_V_Union_WasmArray_WasmNull_Union_WasmArray_WasmNull(),
            args_2.to_V_Word32_Word32(),
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::IncrementInputUses_ArrayAtomicRMWOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ArrayGetOp_8820(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: __Cr_optional_15d95<u8>,
        args_6: StrongAlias<SharedFlagTag, bool>,
    ) -> *mut ArrayGetOp {
        let op = FixedArityOperationT::<2, ArrayGetOp>::New_ShadowyOpIndex_cdd5(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<ArrayGetOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ArrayLengthOp_7d6e(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: StrongAlias<SharedFlagTag, bool>,
    ) -> *mut ArrayLengthOp {
        let op = ArrayLengthOp::New(
            this,
            args.to_V_Union_WasmArray_WasmNull_Union_WasmArray_WasmNull(),
            OptionalV::<EagerFrameState>::new_OptionalOpIndex(args_2),
            args_3,
            args_4,
        );
        Self::IncrementInputUses_ArrayLengthOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ArrayLengthOp_3137(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<EagerFrameState>,
        args_3: CheckForNull,
        args_4: StrongAlias<SharedFlagTag, bool>,
    ) -> *mut ArrayLengthOp {
        let op = ArrayLengthOp::New(
            this,
            args.to_V_Union_WasmArray_WasmNull_Union_WasmArray_WasmNull(),
            args_2,
            args_3,
            args_4,
        );
        Self::IncrementInputUses_ArrayLengthOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ArraySetOp_af34(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ValueType,
        args_5: StrongAlias<SharedFlagTag, bool>,
        args_6: __Cr_optional_15d95<u8>,
        args_7: WriteBarrierKind,
        args_8: ArraySetOp_Kind,
    ) -> *mut ArraySetOp {
        let op = FixedArityOperationT::<3, ArraySetOp>::New_ShadowyOpIndex_9428(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        );
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<ArraySetOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_AssertNotNullOp_2ce3(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> *mut AssertNotNullOp {
        let op = AssertNotNullOp::New(
            this,
            args.to_V_Object_Object(),
            OptionalV::<EagerFrameState>::new_OptionalOpIndex(args_2),
            args_3,
            args_4,
        );
        Self::IncrementInputUses_AssertNotNullOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_AssertNotNullOp_0369(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<EagerFrameState>,
        args_3: ValueType,
        args_4: TrapId,
    ) -> *mut AssertNotNullOp {
        let op = AssertNotNullOp::New(this, args.to_V_Object_Object(), args_2, args_3, args_4);
        Self::IncrementInputUses_AssertNotNullOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_AssumeMapOp_337b(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ZoneCompactSet<MapRef>,
    ) -> *mut AssumeMapOp {
        let op = FixedArityOperationT::<1, AssumeMapOp>::New_ShadowyOpIndex_7ae1(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<AssumeMapOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_AtomicRMWOp_21bd(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOp_BinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> *mut AtomicRMWOp {
        let op = AtomicRMWOp::New(
            this,
            args.base,
            args_2.to_V_Word64_Word64(),
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::IncrementInputUses_AtomicRMWOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_AtomicRMWOp_0d83(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: AtomicRMWOp_BinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> *mut AtomicRMWOp {
        let op = AtomicRMWOp::New(
            this,
            args.base,
            args_2.to_V_Word64_Word64(),
            args_3.base,
            OptionalOpIndex::new_OpIndex(args_4.base),
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::IncrementInputUses_AtomicRMWOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_7d97(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOp_Kind,
        args_8: i32,
    ) -> *mut AtomicWord32PairOp {
        let op = AtomicWord32PairOp::New(
            this,
            args.to_V_Word64_Word64(),
            OptionalV::<WordWithBits<64>>::new_OptionalOpIndex(args_2),
            OptionalV::<WordWithBits<32>>::new_OptionalOpIndex(args_3),
            OptionalV::<WordWithBits<32>>::new_OptionalOpIndex(args_4),
            OptionalV::<WordWithBits<32>>::new_OptionalOpIndex(args_5),
            OptionalV::<WordWithBits<32>>::new_OptionalOpIndex(args_6),
            args_7,
            args_8,
        );
        Self::IncrementInputUses_AtomicWord32PairOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_3fe6(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<WordWithBits<64>>,
        args_3: OptionalV<WordWithBits<32>>,
        args_4: OptionalV<WordWithBits<32>>,
        args_5: OptionalV<WordWithBits<32>>,
        args_6: OptionalV<WordWithBits<32>>,
        args_7: AtomicWord32PairOp_Kind,
        args_8: i32,
    ) -> *mut AtomicWord32PairOp {
        let op = AtomicWord32PairOp::New(
            this,
            args.to_V_Word64_Word64(),
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::IncrementInputUses_AtomicWord32PairOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_BigIntBinopOp_f538(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: BigIntBinopOp_Kind,
    ) -> *mut BigIntBinopOp {
        let op = FixedArityOperationT::<3, BigIntBinopOp>::New_ShadowyOpIndex_5236(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<BigIntBinopOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_407e(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: BigIntComparisonOp_Kind,
    ) -> *mut BigIntComparisonOp {
        let op = FixedArityOperationT::<2, BigIntComparisonOp>::New_ShadowyOpIndex_e82f(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<BigIntComparisonOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_BigIntUnaryOp_99aa(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: BigIntUnaryOp_Kind,
    ) -> *mut BigIntUnaryOp {
        let op = FixedArityOperationT::<1, BigIntUnaryOp>::turboshaft_New_ShadowyOpIndex_Kind_Graph_ptr_ShadowyOpIndex_Kind_1390_db43b(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<BigIntUnaryOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_2d2e(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
    ) -> *mut BitcastWord32PairToFloat64Op {
        let op = FixedArityOperationT::<2, BitcastWord32PairToFloat64Op>::turboshaft_New_ShadowyOpIndex_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_ShadowyOpIndex_1390_62a3e(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<BitcastWord32PairToFloat64Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_BranchOp_2bdb(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> *mut BranchOp {
        let op = FixedArityOperationT::<1, BranchOp>::New_ShadowyOpIndex_c762(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<BranchOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CallOp_4e46(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<LazyFrameState>,
        args_3: ShadowyOpIndexVectorWrapper,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> *mut CallOp {
        let op = CallOp::New(
            this,
            args.to_V_CallTarget_CallTarget(),
            args_2,
            args_3.to_Vector_const_OpIndex(),
            args_4,
            args_5,
        );
        Self::IncrementInputUses_CallOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CatchBlockBeginOp(this: *mut Self) -> *mut CatchBlockBeginOp {
        let op = FixedArityOperationT::<0, CatchBlockBeginOp>::turboshaft_New_Graph_ptr_1390_9a4dc(this);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<CatchBlockBeginOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ChangeOp_5e98(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: FloatRepresentation,
    ) -> *mut ChangeOp {
        let op =
            FixedArityOperationT::<1, ChangeOp>::New_ShadowyOpIndex_6220(this, args, args_2, args_3, args_4, args_5);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<ChangeOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ChangeOp_5301(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: WordRepresentation,
    ) -> *mut ChangeOp {
        let op =
            FixedArityOperationT::<1, ChangeOp>::New_ShadowyOpIndex_c761(this, args, args_2, args_3, args_4, args_5);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<ChangeOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ChangeOp_4b25(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> *mut ChangeOp {
        let op =
            FixedArityOperationT::<1, ChangeOp>::New_ShadowyOpIndex_4853(this, args, args_2, args_3, args_4, args_5);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<ChangeOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ChangeOp_b974(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> *mut ChangeOp {
        let op =
            FixedArityOperationT::<1, ChangeOp>::New_ShadowyOpIndex_9380(this, args, args_2, args_3, args_4, args_5);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<ChangeOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ChangeOp_01d1(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> *mut ChangeOp {
        let op =
            FixedArityOperationT::<1, ChangeOp>::New_ShadowyOpIndex_f50c(this, args, args_2, args_3, args_4, args_5);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<ChangeOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ChangeOrDeoptOp_1fb4(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ChangeOrDeoptOp_Kind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> *mut ChangeOrDeoptOp {
        let op = FixedArityOperationT::<2, ChangeOrDeoptOp>::New_ShadowyOpIndex_febc(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<ChangeOrDeoptOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_acda(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut CheckEqualsInternalizedStringOp {
        let op = FixedArityOperationT::<3, CheckEqualsInternalizedStringOp>::New_ShadowyOpIndex_6349(
            this, args, args_2, args_3,
        );
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<CheckEqualsInternalizedStringOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CheckExceptionOp_07ee(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: base_Vector_02473<EffectHandler>,
    ) -> *mut CheckExceptionOp {
        let op =
            FixedArityOperationT::<1, CheckExceptionOp>::New_ShadowyOpIndex_7fdb(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<CheckExceptionOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_217b(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> *mut CheckHomomorphicOp {
        let op = FixedArityOperationT::<2, CheckHomomorphicOp>::New_ShadowyOpIndex_1985(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        );
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<CheckHomomorphicOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_8415(this: *mut Self, args: ShadowyOpIndex, args_2: NodeType) -> *mut CheckMaglevTypeOp {
        let op = FixedArityOperationT::<1, CheckMaglevTypeOp>::New_ShadowyOpIndex_NodeType(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<CheckMaglevTypeOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CheckMapsOp_665d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<u8>,
        args_6: FeedbackSource,
    ) -> *mut CheckMapsOp {
        let op = CheckMapsOp::New(
            this,
            args.to_V_HeapObject_HeapObject(),
            args_2.to_V_EagerFrameState_EagerFrameState(),
            OptionalV::<Map>::new_OptionalOpIndex(args_3),
            args_4,
            args_5,
            args_6,
        );
        Self::IncrementInputUses_CheckMapsOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CheckMapsOp_1aac(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV<Map>,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<u8>,
        args_6: FeedbackSource,
    ) -> *mut CheckMapsOp {
        let op = CheckMapsOp::New(
            this,
            args.to_V_HeapObject_HeapObject(),
            args_2.to_V_EagerFrameState_EagerFrameState(),
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::IncrementInputUses_CheckMapsOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_447d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> *mut CheckTurboshaftTypeOfOp {
        let op = FixedArityOperationT::<1, CheckTurboshaftTypeOfOp>::New_ShadowyOpIndex_4fb7(
            this, args, args_2, args_3, args_4,
        );
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<CheckTurboshaftTypeOfOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CheckedClosureOp_e600(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Handle<FeedbackCell>,
    ) -> *mut CheckedClosureOp {
        let op = FixedArityOperationT::<2, CheckedClosureOp>::New_ShadowyOpIndex_5ed1(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<CheckedClosureOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CommentOp_const_i8_ptr(this: *mut Self, args: *const i8) -> *mut CommentOp {
        let op = FixedArityOperationT::<0, CommentOp>::New_const_i8_ptr(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<CommentOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CompareMapsOp_b9b5(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> *mut CompareMapsOp {
        let op = CompareMapsOp::New(
            this,
            args.to_V_HeapObject_HeapObject(),
            OptionalV::<Map>::new_OptionalOpIndex(args_2),
            args_3,
        );
        Self::IncrementInputUses_CompareMapsOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CompareMapsOp_bb57(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<Map>,
        args_3: ZoneCompactSet<MapRef>,
    ) -> *mut CompareMapsOp {
        let op = CompareMapsOp::New(this, args.to_V_HeapObject_HeapObject(), args_2, args_3);
        Self::IncrementInputUses_CompareMapsOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ComparisonOp_afec(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ComparisonOp_Kind,
        args_4: FloatRepresentation,
    ) -> *mut ComparisonOp {
        let op = FixedArityOperationT::<2, ComparisonOp>::New_ShadowyOpIndex_eba0(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<ComparisonOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ComparisonOp_6c8a(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> *mut ComparisonOp {
        let op = FixedArityOperationT::<2, ComparisonOp>::New_ShadowyOpIndex_e739(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<ComparisonOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ComparisonOp_ff6e(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ComparisonOp_Kind,
        args_4: WordRepresentation,
    ) -> *mut ComparisonOp {
        let op = FixedArityOperationT::<2, ComparisonOp>::New_ShadowyOpIndex_bc76(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<ComparisonOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_u32(this: *mut Self, args: ConstantOp_Kind, args_2: u32) -> *mut ConstantOp {
        let op = FixedArityOperationT::<0, ConstantOp>::New_Kind_u32(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<ConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_usize(this: *mut Self, args: ConstantOp_Kind, args_2: usize) -> *mut ConstantOp {
        let op = FixedArityOperationT::<0, ConstantOp>::New_Kind_usize(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<ConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_b73d(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ExternalReference,
    ) -> *mut ConstantOp {
        let op = FixedArityOperationT::<0, ConstantOp>::New_Kind_ExternalReference(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<ConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_Float32(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Float32,
    ) -> *mut ConstantOp {
        let op = FixedArityOperationT::<0, ConstantOp>::New_Kind_Float32(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<ConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_Float64(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Float64,
    ) -> *mut ConstantOp {
        let op = FixedArityOperationT::<0, ConstantOp>::New_Kind_Float64(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<ConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_a02a(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Handle<HeapObject>,
    ) -> *mut ConstantOp {
        let op = FixedArityOperationT::<0, ConstantOp>::New_Kind_Handle_HeapObject(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<ConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_Tagged_Smi(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Tagged_Smi,
    ) -> *mut ConstantOp {
        let op = FixedArityOperationT::<0, ConstantOp>::New_Kind_Tagged_Smi(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<ConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_Storage(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ConstantOp_Storage,
    ) -> *mut ConstantOp {
        let op = FixedArityOperationT::<0, ConstantOp>::New_Kind_Storage(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<ConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_b935(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ConvertReceiverMode,
    ) -> *mut ConvertJSPrimitiveToObjectOp {
        let op = FixedArityOperationT::<3, ConvertJSPrimitiveToObjectOp>::New_ShadowyOpIndex_3a84(
            this, args, args_2, args_3, args_4,
        );
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<ConvertJSPrimitiveToObjectOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_43f0(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> *mut ConvertJSPrimitiveToUntaggedOp {
        let op = FixedArityOperationT::<1, ConvertJSPrimitiveToUntaggedOp>::New_ShadowyOpIndex_8d5b(
            this, args, args_2, args_3,
        );
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<ConvertJSPrimitiveToUntaggedOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_61ef(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> *mut ConvertJSPrimitiveToUntaggedOrDeoptOp {
        let op = FixedArityOperationT::<2, ConvertJSPrimitiveToUntaggedOrDeoptOp>::New_ShadowyOpIndex_25d9(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<ConvertJSPrimitiveToUntaggedOrDeoptOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConvertOp_7b87(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ConvertOp_Kind,
        args_3: ConvertOp_Kind,
    ) -> *mut ConvertOp {
        let op = FixedArityOperationT::<1, ConvertOp>::New_ShadowyOpIndex_Kind_Kind(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<ConvertOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_4dd8(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> *mut ConvertUntaggedToJSPrimitiveOp {
        let op = FixedArityOperationT::<1, ConvertUntaggedToJSPrimitiveOp>::New_ShadowyOpIndex_b488(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<ConvertUntaggedToJSPrimitiveOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_0a66(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOp_InputInterpretation,
        args_5: FeedbackSource,
    ) -> *mut ConvertWordToSmiOrDeoptOp {
        let op = FixedArityOperationT::<2, ConvertWordToSmiOrDeoptOp>::New_ShadowyOpIndex_d2d7(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<ConvertWordToSmiOrDeoptOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_DeadOp(this: *mut Self) -> *mut DeadOp {
        let op = FixedArityOperationT::<0, DeadOp>::turboshaft_New_Graph_ptr_1390_3bb84(this);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<DeadOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_DebugBreakOp(this: *mut Self) -> *mut DebugBreakOp {
        let op = FixedArityOperationT::<0, DebugBreakOp>::turboshaft_New_Graph_ptr_1390_4bec2(this);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<DebugBreakOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_DebugPrintOp_412e(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> *mut DebugPrintOp {
        let op = DebugPrintOp::New(this, args.base, OptionalV::<String_>::new_OptionalOpIndex(args_2), args_3);
        Self::IncrementInputUses_DebugPrintOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_DeoptimizeIfOp_3a1b(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> *mut DeoptimizeIfOp {
        let op = FixedArityOperationT::<2, DeoptimizeIfOp>::New_ShadowyOpIndex_c4b2(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<DeoptimizeIfOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_DeoptimizeOp_21aa(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: *const DeoptimizeParameters,
    ) -> *mut DeoptimizeOp {
        let op = FixedArityOperationT::<1, DeoptimizeOp>::New_ShadowyOpIndex_be57(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<DeoptimizeOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_DidntThrowOp_b9b1(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: bool,
        args_3: *const base_Vector_d161b<RegisterRepresentation>,
        args_4: OpEffects,
    ) -> *mut DidntThrowOp {
        let op = FixedArityOperationT::<1, DidntThrowOp>::New_ShadowyOpIndex_ced4(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<DidntThrowOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_DidntThrowOp_42a0(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: bool,
        args_3: *mut base_Vector_d161b<RegisterRepresentation>,
        args_4: OpEffects,
    ) -> *mut DidntThrowOp {
        let op = FixedArityOperationT::<1, DidntThrowOp>::New_ShadowyOpIndex_b85c(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<DidntThrowOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_c478(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: DoubleArrayMinMaxOp_Kind,
    ) -> *mut DoubleArrayMinMaxOp {
        let op = FixedArityOperationT::<1, DoubleArrayMinMaxOp>::turboshaft_New_ShadowyOpIndex_Kind_Graph_ptr_ShadowyOpIndex_Kind_1390_dbb6f(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<DoubleArrayMinMaxOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_4ac1(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
    ) -> *mut EnsureWritableFastElementsOp {
        let op = FixedArityOperationT::<2, EnsureWritableFastElementsOp>::turboshaft_New_ShadowyOpIndex_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_ShadowyOpIndex_1390_d475b(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<EnsureWritableFastElementsOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_b718(this: *mut Self, args: ShadowyOpIndex, args_2: bool) -> *mut ExternConvertAnyOp {
        let op = FixedArityOperationT::<1, ExternConvertAnyOp>::New_ShadowyOpIndex_bool(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<ExternConvertAnyOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_FastApiCallOp_42aa(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndexVectorWrapper,
        args_5: *const FastApiCallParameters,
        args_6: base_Vector_d161b<RegisterRepresentation>,
    ) -> *mut FastApiCallOp {
        let op = FastApiCallOp::New(
            this,
            args.to_V_LazyFrameState_LazyFrameState(),
            args_2.to_V_Object_Object(),
            args_3.to_V_Context_Context(),
            args_4.to_Vector_const_OpIndex(),
            args_5,
            args_6,
        );
        Self::IncrementInputUses_FastApiCallOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_d572(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: FindOrderedHashEntryOp_Kind,
    ) -> *mut FindOrderedHashEntryOp {
        let op = FixedArityOperationT::<2, FindOrderedHashEntryOp>::New_ShadowyOpIndex_7560(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<FindOrderedHashEntryOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_44e2(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex) -> *mut Float64SameValueOp {
        let op = FixedArityOperationT::<2, Float64SameValueOp>::turboshaft_New_ShadowyOpIndex_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_ShadowyOpIndex_1390_a1f7f(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<Float64SameValueOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_FloatBinopOp_e595(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> *mut FloatBinopOp {
        let op = FixedArityOperationT::<2, FloatBinopOp>::New_ShadowyOpIndex_989e(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<FloatBinopOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_FloatIsOp_1fd3(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> *mut FloatIsOp {
        let op = FixedArityOperationT::<1, FloatIsOp>::New_ShadowyOpIndex_0848(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<FloatIsOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_FloatUnaryOp_2f8a(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> *mut FloatUnaryOp {
        let op = FixedArityOperationT::<1, FloatUnaryOp>::New_ShadowyOpIndex_536a(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<FloatUnaryOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_FrameConstantOp_Kind(this: *mut Self, args: FrameConstantOp_Kind) -> *mut FrameConstantOp {
        let op = FixedArityOperationT::<0, FrameConstantOp>::turboshaft_New_Kind_Graph_ptr_Kind_1390_3855b(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<FrameConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_FrameStateOp_28af(
        this: *mut Self,
        args: base_Vector_02473<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> *mut FrameStateOp {
        let op = OperationT::<FrameStateOp>::New_bool_const_FrameStateData_ptr(
            this,
            ShadowyOpIndexVectorWrapper::new(args),
            args_2,
            args_3,
        );
        Self::IncrementInputUses_FrameStateOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_FrameStateOp_40c9(
        this: *mut Self,
        args: ShadowyOpIndexVectorWrapper,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> *mut FrameStateOp {
        let op = OperationT::<FrameStateOp>::New_bool_const_FrameStateData_ptr(this, args, args_2, args_3);
        Self::IncrementInputUses_FrameStateOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_GenericBinopOp_5b97(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: GenericBinopOp_Kind,
        args_6: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> *mut GenericBinopOp {
        let op = FixedArityOperationT::<4, GenericBinopOp>::New_ShadowyOpIndex_8ce4(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::turboshaft_IncrementInputUses_T_1180_93ed3::<GenericBinopOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_GenericUnopOp_23d5(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: GenericUnopOp_Kind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> *mut GenericUnopOp {
        let op = FixedArityOperationT::<3, GenericUnopOp>::New_ShadowyOpIndex_9639(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<GenericUnopOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_cb9d(this: *mut Self) -> *mut GetContinuationPreservedEmbedderDataOp {
        let op = FixedArityOperationT::<0, GetContinuationPreservedEmbedderDataOp>::turboshaft_New_Graph_ptr_1390_6e36f(
            this,
        );
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<GetContinuationPreservedEmbedderDataOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_GlobalGetOp_5abd(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: *const WasmGlobal,
    ) -> *mut GlobalGetOp {
        let op = FixedArityOperationT::<1, GlobalGetOp>::New_ShadowyOpIndex_294d(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<GlobalGetOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_GlobalSetOp_e073(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: *const WasmGlobal,
    ) -> *mut GlobalSetOp {
        let op = FixedArityOperationT::<2, GlobalSetOp>::New_ShadowyOpIndex_90a1(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<GlobalSetOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_GotoOp_Block_ptr_bool(this: *mut Self, args: *mut Block, args_2: bool) -> *mut GotoOp {
        let op = FixedArityOperationT::<0, GotoOp>::New_Block_ptr_bool(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<GotoOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_IsNullOp_120c(this: *mut Self, args: ShadowyOpIndex, args_2: ValueType) -> *mut IsNullOp {
        let op = FixedArityOperationT::<1, IsNullOp>::turboshaft_New_ShadowyOpIndex_ValueType_Graph_ptr_ShadowyOpIndex_ValueType_1390_41ac8(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<IsNullOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_IsRootConstantOp_9ff0(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: RootIndex,
    ) -> *mut IsRootConstantOp {
        let op = FixedArityOperationT::<1, IsRootConstantOp>::New_ShadowyOpIndex_RootIndex(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<IsRootConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_JSStackCheckOp_42a0(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOp_Kind,
    ) -> *mut JSStackCheckOp {
        let op = JSStackCheckOp::New(
            this,
            args.to_V_Context_Context(),
            OptionalV::<LazyFrameState>::new_OptionalOpIndex(args_2),
            args_3,
        );
        Self::IncrementInputUses_JSStackCheckOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_JSStackCheckOp_63cf(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<LazyFrameState>,
        args_3: JSStackCheckOp_Kind,
    ) -> *mut JSStackCheckOp {
        let op = JSStackCheckOp::New(this, args.to_V_Context_Context(), args_2, args_3);
        Self::IncrementInputUses_JSStackCheckOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_2cb3(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ExternalArrayType,
    ) -> *mut LoadDataViewElementOp {
        let op = FixedArityOperationT::<4, LoadDataViewElementOp>::New_ShadowyOpIndex_5daa(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::turboshaft_IncrementInputUses_T_1180_93ed3::<LoadDataViewElementOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_5ff5(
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
        let op = FixedArityOperationT::<4, LoadDictionaryFieldOp>::New_ShadowyOpIndex_8411(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        );
        Self::turboshaft_IncrementInputUses_T_1180_93ed3::<LoadDictionaryFieldOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_05a2(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ExternalPointerTag,
    ) -> *mut LoadExternalPointerOp {
        let op = FixedArityOperationT::<1, LoadExternalPointerOp>::New_ShadowyOpIndex_93fd(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<LoadExternalPointerOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_5177(this: *mut Self, args: ShadowyOpIndex, args_2: TagRange) -> *mut LoadExternalPointerOp {
        let op = FixedArityOperationT::<1, LoadExternalPointerOp>::New_ShadowyOpIndex_7c41(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<LoadExternalPointerOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_c570(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex) -> *mut LoadFieldByIndexOp {
        let op = FixedArityOperationT::<2, LoadFieldByIndexOp>::turboshaft_New_ShadowyOpIndex_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_ShadowyOpIndex_1390_1af14(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<LoadFieldByIndexOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_LoadMessageOp_ShadowyOpIndex(this: *mut Self, args: ShadowyOpIndex) -> *mut LoadMessageOp {
        let op =
            FixedArityOperationT::<1, LoadMessageOp>::turboshaft_New_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_1390_6ed5f(
                this, args,
            );
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<LoadMessageOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_LoadOp_4509(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOp_Kind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> *mut LoadOp {
        let op = LoadOp::New(this, args.base, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::IncrementInputUses_LoadOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_LoadRootRegisterOp(this: *mut Self) -> *mut LoadRootRegisterOp {
        let op = FixedArityOperationT::<0, LoadRootRegisterOp>::turboshaft_New_Graph_ptr_1390_37e1c(this);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<LoadRootRegisterOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ef8c(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex) -> *mut LoadStackArgumentOp {
        let op = FixedArityOperationT::<2, LoadStackArgumentOp>::turboshaft_New_ShadowyOpIndex_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_ShadowyOpIndex_1390_44a94(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<LoadStackArgumentOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_LoadStackPointerOp(this: *mut Self) -> *mut LoadStackPointerOp {
        let op = FixedArityOperationT::<0, LoadStackPointerOp>::turboshaft_New_Graph_ptr_1390_a4e6e(this);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<LoadStackPointerOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_0acc(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: LoadOp_Kind,
        args_4: TagRange,
        args_5: i32,
    ) -> *mut LoadTrustedPointerOp {
        let op = FixedArityOperationT::<2, LoadTrustedPointerOp>::New_ShadowyOpIndex_99ee(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<LoadTrustedPointerOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_90ac(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ExternalArrayType,
    ) -> *mut LoadTypedElementOp {
        let op = FixedArityOperationT::<4, LoadTypedElementOp>::New_ShadowyOpIndex_9cac(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::turboshaft_IncrementInputUses_T_1180_93ed3::<LoadTypedElementOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_MajorGCForCompilerTestingOp(this: *mut Self) -> *mut MajorGCForCompilerTestingOp {
        let op = FixedArityOperationT::<0, MajorGCForCompilerTestingOp>::turboshaft_New_Graph_ptr_1390_77a5a(this);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<MajorGCForCompilerTestingOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_MakeTupleOp_Vector_OpIndex(
        this: *mut Self,
        args: base_Vector_02473<OpIndex>,
    ) -> *mut MakeTupleOp {
        let op = OperationT::<MakeTupleOp>::New_Graph_ptr_ShadowyOpIndexVectorWrapper_1265(
            this,
            ShadowyOpIndexVectorWrapper::new(args),
        );
        Self::IncrementInputUses_MakeTupleOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_MakeTupleOp_0bb2(this: *mut Self, args: ShadowyOpIndexVectorWrapper) -> *mut MakeTupleOp {
        let op = OperationT::<MakeTupleOp>::New_Graph_ptr_ShadowyOpIndexVectorWrapper_1265(this, args);
        Self::IncrementInputUses_MakeTupleOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_cdaa(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ShadowyOpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> *mut MaybeGrowFastElementsOp {
        let op = FixedArityOperationT::<5, MaybeGrowFastElementsOp>::New_ShadowyOpIndex_006b(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        );
        Self::turboshaft_IncrementInputUses_T_1180_977c5::<MaybeGrowFastElementsOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_MemoryBarrierOp_7e18(this: *mut Self, args: AtomicMemoryOrder) -> *mut MemoryBarrierOp {
        let op = FixedArityOperationT::<0, MemoryBarrierOp>::New_AtomicMemoryOrder(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<MemoryBarrierOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_MemoryCopyOp_85eb(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut MemoryCopyOp {
        let op = FixedArityOperationT::<3, MemoryCopyOp>::New_ShadowyOpIndex_8906(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<MemoryCopyOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_MemoryFillOp_4fd1(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut MemoryFillOp {
        let op = FixedArityOperationT::<3, MemoryFillOp>::New_ShadowyOpIndex_b21a(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<MemoryFillOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_4a1d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> *mut NewArgumentsElementsOp {
        let op = FixedArityOperationT::<1, NewArgumentsElementsOp>::New_ShadowyOpIndex_7737(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<NewArgumentsElementsOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_NewArrayOp_62a0(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: NewArrayOp_Kind,
        args_3: AllocationType,
    ) -> *mut NewArrayOp {
        let op = FixedArityOperationT::<1, NewArrayOp>::New_ShadowyOpIndex_a0b4(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<NewArrayOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_NewConsStringOp_b076(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut NewConsStringOp {
        let op = FixedArityOperationT::<3, NewConsStringOp>::New_ShadowyOpIndex_e392(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<NewConsStringOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_NullOp_ValueType(this: *mut Self, args: ValueType) -> *mut NullOp {
        let op = FixedArityOperationT::<0, NullOp>::New_ValueType(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<NullOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_a684(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> *mut ObjectIsNumericValueOp {
        let op = FixedArityOperationT::<1, ObjectIsNumericValueOp>::New_ShadowyOpIndex_fdcc(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<ObjectIsNumericValueOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ObjectIsOp_e60c(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ObjectIsOp_Kind,
        args_3: ObjectIsOp_InputAssumptions,
    ) -> *mut ObjectIsOp {
        let op = FixedArityOperationT::<1, ObjectIsOp>::New_ShadowyOpIndex_f3c5(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<ObjectIsOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_OsrValueOp_i32(this: *mut Self, args: i32) -> *mut OsrValueOp {
        let op = FixedArityOperationT::<0, OsrValueOp>::New_i32(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<OsrValueOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_3be6(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> *mut OverflowCheckedBinopOp {
        let op = FixedArityOperationT::<2, OverflowCheckedBinopOp>::New_ShadowyOpIndex_e5ac(
            this, args, args_2, args_3, args_4,
        );
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<OverflowCheckedBinopOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_c340(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OverflowCheckedUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> *mut OverflowCheckedUnaryOp {
        let op = FixedArityOperationT::<1, OverflowCheckedUnaryOp>::New_ShadowyOpIndex_501b(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<OverflowCheckedUnaryOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ParameterOp_i32_4e11(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> *mut ParameterOp {
        let op = FixedArityOperationT::<0, ParameterOp>::New_i32_332a(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<ParameterOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_PauseOp(this: *mut Self) -> *mut PauseOp {
        let op = FixedArityOperationT::<0, PauseOp>::turboshaft_New_Graph_ptr_1390_7dece(this);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<PauseOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_PendingLoopPhiOp_6376(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: RegisterRepresentation,
    ) -> *mut PendingLoopPhiOp {
        let op = FixedArityOperationT::<1, PendingLoopPhiOp>::New_ShadowyOpIndex_b848(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<PendingLoopPhiOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_PhiOp_bf7b(
        this: *mut Self,
        args: ShadowyOpIndexVectorWrapper,
        args_2: RegisterRepresentation,
    ) -> *mut PhiOp {
        let op = OperationT::<PhiOp>::New_RegisterRepresentation(this, args, args_2);
        Self::IncrementInputUses_PhiOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_PrepareForLoopOp_4d56(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: FeedbackSource,
    ) -> *mut PrepareForLoopOp {
        let op = FixedArityOperationT::<1, PrepareForLoopOp>::New_ShadowyOpIndex_FeedbackSource(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<PrepareForLoopOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_e6ab(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
    ) -> *mut ProcessWasmArgumentOp {
        let op = FixedArityOperationT::<2, ProcessWasmArgumentOp>::turboshaft_New_ShadowyOpIndex_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_ShadowyOpIndex_1390_f1010(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<ProcessWasmArgumentOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ProjectionOp_dff8(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> *mut ProjectionOp {
        let op = FixedArityOperationT::<1, ProjectionOp>::New_ShadowyOpIndex_ec57(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<ProjectionOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_RetainOp_ShadowyOpIndex(this: *mut Self, args: ShadowyOpIndex) -> *mut RetainOp {
        let op = FixedArityOperationT::<1, RetainOp>::turboshaft_New_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_1390_6c037(
            this, args,
        );
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<RetainOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ReturnOp_d545(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: base_Vector_02473<OpIndex>,
    ) -> *mut ReturnOp {
        let op = ReturnOp::New(this, args.to_V_Word32_Word32(), args_2.to_Vector_const_OpIndex_OpIndex());
        Self::IncrementInputUses_ReturnOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ReturnOp_5a5e(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndexVectorWrapper,
    ) -> *mut ReturnOp {
        let op = ReturnOp::New(this, args.to_V_Word32_Word32(), args_2.to_Vector_const_OpIndex());
        Self::IncrementInputUses_ReturnOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_RootConstantOp_RootIndex(this: *mut Self, args: RootIndex) -> *mut RootConstantOp {
        let op = FixedArityOperationT::<0, RootConstantOp>::New_RootIndex(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<RootConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_RttCanonOp_27af(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ModuleTypeIndex,
    ) -> *mut RttCanonOp {
        let op = FixedArityOperationT::<1, RttCanonOp>::New_ShadowyOpIndex_ModuleTypeIndex(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<RttCanonOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_RuntimeAbortOp_AbortReason(this: *mut Self, args: AbortReason) -> *mut RuntimeAbortOp {
        let op = FixedArityOperationT::<0, RuntimeAbortOp>::New_AbortReason(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<RuntimeAbortOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_SameValueOp_9e01(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: SameValueOp_Mode,
    ) -> *mut SameValueOp {
        let op = FixedArityOperationT::<2, SameValueOp>::New_ShadowyOpIndex_8f61(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<SameValueOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_SelectOp_6e79(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> *mut SelectOp {
        let op = FixedArityOperationT::<3, SelectOp>::New_ShadowyOpIndex_c214(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<SelectOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_2989(this: *mut Self, args: ShadowyOpIndex) -> *mut SetContinuationPreservedEmbedderDataOp {
        let op = FixedArityOperationT::<1, SetContinuationPreservedEmbedderDataOp>::turboshaft_New_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_1390_39e1f(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<SetContinuationPreservedEmbedderDataOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_SetStackPointerOp_ShadowyOpIndex(
        this: *mut Self,
        args: ShadowyOpIndex,
    ) -> *mut SetStackPointerOp {
        let op = FixedArityOperationT::<1, SetStackPointerOp>::turboshaft_New_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_1390_0d7bd(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<SetStackPointerOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ShiftOp_383d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> *mut ShiftOp {
        let op = FixedArityOperationT::<2, ShiftOp>::New_ShadowyOpIndex_1451(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<ShiftOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128BinopOp_4451(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128BinopOp_Kind,
    ) -> *mut Simd128BinopOp {
        let op = FixedArityOperationT::<2, Simd128BinopOp>::New_ShadowyOpIndex_8650(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<Simd128BinopOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128ConstantOp_const_u8_ptr(this: *mut Self, args: *const u8) -> *mut Simd128ConstantOp {
        let op = FixedArityOperationT::<0, Simd128ConstantOp>::turboshaft_New_const_u8_ptr_Graph_ptr_u8_ptr_1390_efadf(
            this, args,
        );
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<Simd128ConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128ConstantOp_array_u8_16(
        this: *mut Self,
        args: __Cr_array_b7f31<u8, 16>,
    ) -> *mut Simd128ConstantOp {
        let op = FixedArityOperationT::<0, Simd128ConstantOp>::New_array_u8_16(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<Simd128ConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_07c8(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Simd128ExtractLaneOp_Kind,
        args_3: u8,
    ) -> *mut Simd128ExtractLaneOp {
        let op =
            FixedArityOperationT::<1, Simd128ExtractLaneOp>::New_ShadowyOpIndex_Kind_u8(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<Simd128ExtractLaneOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_4371(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Simd128LaneMemoryOp_Mode,
        args_5: LoadOp_Kind,
        args_6: Simd128LaneMemoryOp_LaneKind,
        args_7: u8,
        args_8: i32,
    ) -> *mut Simd128LaneMemoryOp {
        let op = FixedArityOperationT::<3, Simd128LaneMemoryOp>::New_ShadowyOpIndex_4ac6(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        );
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<Simd128LaneMemoryOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_405a(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: LoadOp_Kind,
        args_4: Simd128LoadPairDeinterleaveOp_Kind,
    ) -> *mut Simd128LoadPairDeinterleaveOp {
        let op = FixedArityOperationT::<2, Simd128LoadPairDeinterleaveOp>::New_ShadowyOpIndex_6175(
            this, args, args_2, args_3, args_4,
        );
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<Simd128LoadPairDeinterleaveOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_6178(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: LoadOp_Kind,
        args_4: Simd128LoadTransformOp_TransformKind,
        args_5: i32,
    ) -> *mut Simd128LoadTransformOp {
        let op = FixedArityOperationT::<2, Simd128LoadTransformOp>::New_ShadowyOpIndex_efd3(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<Simd128LoadTransformOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_87a9(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128ReplaceLaneOp_Kind,
        args_4: u8,
        args_5: u8,
    ) -> *mut Simd128MoveLaneOp {
        let op = FixedArityOperationT::<2, Simd128MoveLaneOp>::New_ShadowyOpIndex_12ec(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<Simd128MoveLaneOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128ReduceOp_193c(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Simd128ReduceOp_Kind,
    ) -> *mut Simd128ReduceOp {
        let op = FixedArityOperationT::<1, Simd128ReduceOp>::turboshaft_New_ShadowyOpIndex_Kind_Graph_ptr_ShadowyOpIndex_Kind_1390_ed03f(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<Simd128ReduceOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_d2ce(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128ReplaceLaneOp_Kind,
        args_4: u8,
    ) -> *mut Simd128ReplaceLaneOp {
        let op = FixedArityOperationT::<2, Simd128ReplaceLaneOp>::New_ShadowyOpIndex_6730(
            this, args, args_2, args_3, args_4,
        );
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<Simd128ReplaceLaneOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128ShiftOp_0baf(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128ShiftOp_Kind,
    ) -> *mut Simd128ShiftOp {
        let op = FixedArityOperationT::<2, Simd128ShiftOp>::New_ShadowyOpIndex_dbe8(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<Simd128ShiftOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128ShuffleOp_0045(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128ShuffleOp_Kind,
        args_4: *const u8,
    ) -> *mut Simd128ShuffleOp {
        let op =
            FixedArityOperationT::<2, Simd128ShuffleOp>::New_ShadowyOpIndex_4daa(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<Simd128ShuffleOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128ShuffleOp_8c18(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128ShuffleOp_Kind,
        args_4: __Cr_array_b7f31<u8, 16>,
    ) -> *mut Simd128ShuffleOp {
        let op =
            FixedArityOperationT::<2, Simd128ShuffleOp>::New_ShadowyOpIndex_b7ba(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<Simd128ShuffleOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128SplatOp_d50c(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Simd128SplatOp_Kind,
    ) -> *mut Simd128SplatOp {
        let op = FixedArityOperationT::<1, Simd128SplatOp>::turboshaft_New_ShadowyOpIndex_Kind_Graph_ptr_ShadowyOpIndex_Kind_1390_0fbef(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<Simd128SplatOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128TernaryOp_5213(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Simd128TernaryOp_Kind,
    ) -> *mut Simd128TernaryOp {
        let op =
            FixedArityOperationT::<3, Simd128TernaryOp>::New_ShadowyOpIndex_a4aa(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<Simd128TernaryOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128TestOp_977d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Simd128TestOp_Kind,
    ) -> *mut Simd128TestOp {
        let op = FixedArityOperationT::<1, Simd128TestOp>::turboshaft_New_ShadowyOpIndex_Kind_Graph_ptr_ShadowyOpIndex_Kind_1390_83b90(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<Simd128TestOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128UnaryOp_3a5c(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Simd128UnaryOp_Kind,
    ) -> *mut Simd128UnaryOp {
        let op = FixedArityOperationT::<1, Simd128UnaryOp>::turboshaft_New_ShadowyOpIndex_Kind_Graph_ptr_ShadowyOpIndex_Kind_1390_147c9(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<Simd128UnaryOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256BinopOp_544d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd256BinopOp_Kind,
    ) -> *mut Simd256BinopOp {
        let op = FixedArityOperationT::<2, Simd256BinopOp>::New_ShadowyOpIndex_76a2(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<Simd256BinopOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256ConstantOp_const_u8_ptr(this: *mut Self, args: *const u8) -> *mut Simd256ConstantOp {
        let op = FixedArityOperationT::<0, Simd256ConstantOp>::turboshaft_New_const_u8_ptr_Graph_ptr_u8_ptr_1390_ccdfb(
            this, args,
        );
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<Simd256ConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256ConstantOp_array_u8_32(
        this: *mut Self,
        args: __Cr_array_b7f31<u8, 32>,
    ) -> *mut Simd256ConstantOp {
        let op = FixedArityOperationT::<0, Simd256ConstantOp>::New_array_u8_32(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<Simd256ConstantOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_e54c(this: *mut Self, args: ShadowyOpIndex, args_2: u8) -> *mut Simd256Extract128LaneOp {
        let op = FixedArityOperationT::<1, Simd256Extract128LaneOp>::turboshaft_New_ShadowyOpIndex_u8_Graph_ptr_ShadowyOpIndex_u8_1390_98cc3(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<Simd256Extract128LaneOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_d6e7(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: LoadOp_Kind,
        args_4: Simd256LoadTransformOp_TransformKind,
        args_5: i32,
    ) -> *mut Simd256LoadTransformOp {
        let op = FixedArityOperationT::<2, Simd256LoadTransformOp>::New_ShadowyOpIndex_b14e(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<Simd256LoadTransformOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256ShiftOp_d645(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd256ShiftOp_Kind,
    ) -> *mut Simd256ShiftOp {
        let op = FixedArityOperationT::<2, Simd256ShiftOp>::New_ShadowyOpIndex_710b(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<Simd256ShiftOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256ShufdOp_ShadowyOpIndex_u8(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: u8,
    ) -> *mut Simd256ShufdOp {
        let op = FixedArityOperationT::<1, Simd256ShufdOp>::turboshaft_New_ShadowyOpIndex_u8_Graph_ptr_ShadowyOpIndex_u8_1390_f0ecc(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<Simd256ShufdOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256ShufpsOp_ab3c(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: u8,
    ) -> *mut Simd256ShufpsOp {
        let op = FixedArityOperationT::<2, Simd256ShufpsOp>::New_ShadowyOpIndex_ShadowyOpIndex_u8(
            this, args, args_2, args_3,
        );
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<Simd256ShufpsOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256SplatOp_e3e2(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Simd256SplatOp_Kind,
    ) -> *mut Simd256SplatOp {
        let op = FixedArityOperationT::<1, Simd256SplatOp>::turboshaft_New_ShadowyOpIndex_Kind_Graph_ptr_ShadowyOpIndex_Kind_1390_917e2(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<Simd256SplatOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256TernaryOp_2912(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Simd256TernaryOp_Kind,
    ) -> *mut Simd256TernaryOp {
        let op =
            FixedArityOperationT::<3, Simd256TernaryOp>::New_ShadowyOpIndex_927d(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<Simd256TernaryOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256UnaryOp_85dd(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Simd256UnaryOp_Kind,
    ) -> *mut Simd256UnaryOp {
        let op = FixedArityOperationT::<1, Simd256UnaryOp>::turboshaft_New_ShadowyOpIndex_Kind_Graph_ptr_ShadowyOpIndex_Kind_1390_b933a(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<Simd256UnaryOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256UnpackOp_4ab8(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd256UnpackOp_Kind,
    ) -> *mut Simd256UnpackOp {
        let op = FixedArityOperationT::<2, Simd256UnpackOp>::New_ShadowyOpIndex_5bf7(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<Simd256UnpackOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_007d(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex) -> *mut SimdPack128To256Op {
        let op = FixedArityOperationT::<2, SimdPack128To256Op>::turboshaft_New_ShadowyOpIndex_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_ShadowyOpIndex_1390_2fe7a(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<SimdPack128To256Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_a8e6(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: StackCheckKind,
    ) -> *mut StackPointerGreaterThanOp {
        let op =
            FixedArityOperationT::<1, StackPointerGreaterThanOp>::New_ShadowyOpIndex_StackCheckKind(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<StackPointerGreaterThanOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StackSlotOp_i32_i32_bool(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: bool,
    ) -> *mut StackSlotOp {
        let op = FixedArityOperationT::<0, StackSlotOp>::New_i32_i32_bool(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<StackSlotOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StaticAssertOp_b4ef(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: *const i8,
    ) -> *mut StaticAssertOp {
        let op = FixedArityOperationT::<1, StaticAssertOp>::New_ShadowyOpIndex_const_i8_ptr(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<StaticAssertOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_dd9a(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ShadowyOpIndex,
        args_6: ExternalArrayType,
    ) -> *mut StoreDataViewElementOp {
        let op = FixedArityOperationT::<5, StoreDataViewElementOp>::New_ShadowyOpIndex_947e(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::turboshaft_IncrementInputUses_T_1180_977c5::<StoreDataViewElementOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StoreMessageOp_0cdf(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
    ) -> *mut StoreMessageOp {
        let op = FixedArityOperationT::<2, StoreMessageOp>::turboshaft_New_ShadowyOpIndex_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_ShadowyOpIndex_1390_6fbff(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<StoreMessageOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StoreOp_8b5d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: ShadowyOpIndex,
        args_4: LoadOp_Kind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: __Cr_optional_15d95<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> *mut StoreOp {
        let op = StoreOp::New(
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
        Self::IncrementInputUses_StoreOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_09a4(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ShadowyOpIndex,
        args_6: ExternalArrayType,
    ) -> *mut StoreTypedElementOp {
        let op = FixedArityOperationT::<5, StoreTypedElementOp>::New_ShadowyOpIndex_aa56(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::turboshaft_IncrementInputUses_T_1180_977c5::<StoreTypedElementOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StringAsWtf16Op_ShadowyOpIndex(this: *mut Self, args: ShadowyOpIndex) -> *mut StringAsWtf16Op {
        let op = FixedArityOperationT::<1, StringAsWtf16Op>::turboshaft_New_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_1390_6f063(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<StringAsWtf16Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StringAtOp_7c18(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: StringAtOp_Kind,
    ) -> *mut StringAtOp {
        let op = FixedArityOperationT::<2, StringAtOp>::New_ShadowyOpIndex_b462(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<StringAtOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_d417(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: StringComparisonOp_Kind,
    ) -> *mut StringComparisonOp {
        let op = FixedArityOperationT::<2, StringComparisonOp>::New_ShadowyOpIndex_1b05(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<StringComparisonOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StringConcatOp_0dd9(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut StringConcatOp {
        let op = FixedArityOperationT::<3, StringConcatOp>::New_ShadowyOpIndex_fb18(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<StringConcatOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_fc38(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
    ) -> *mut StringFromCodePointAtOp {
        let op = FixedArityOperationT::<2, StringFromCodePointAtOp>::turboshaft_New_ShadowyOpIndex_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_ShadowyOpIndex_1390_a88fc(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<StringFromCodePointAtOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StringIndexOfOp_9e53(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut StringIndexOfOp {
        let op = FixedArityOperationT::<3, StringIndexOfOp>::New_ShadowyOpIndex_3fd6(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<StringIndexOfOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StringLengthOp_ShadowyOpIndex(this: *mut Self, args: ShadowyOpIndex) -> *mut StringLengthOp {
        let op = FixedArityOperationT::<1, StringLengthOp>::turboshaft_New_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_1390_9ef02(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<StringLengthOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_e44b(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ShadowyOpIndex,
        args_6: ShadowyOpIndex,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> *mut StringLocaleCompareIntlOp {
        let op = FixedArityOperationT::<6, StringLocaleCompareIntlOp>::New_ShadowyOpIndex_b188(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        );
        Self::IncrementInputUses_StringLocaleCompareIntlOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_f5dd(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
    ) -> *mut StringOrOddballStrictEqualOp {
        let op = FixedArityOperationT::<2, StringOrOddballStrictEqualOp>::turboshaft_New_ShadowyOpIndex_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_ShadowyOpIndex_1390_8005e(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<StringOrOddballStrictEqualOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_113e(this: *mut Self, args: ShadowyOpIndex) -> *mut StringPrepareForGetCodeUnitOp {
        let op = FixedArityOperationT::<1, StringPrepareForGetCodeUnitOp>::turboshaft_New_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_1390_9b7f1(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<StringPrepareForGetCodeUnitOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StringSliceOp_3045(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut StringSliceOp {
        let op = FixedArityOperationT::<3, StringSliceOp>::New_ShadowyOpIndex_91d5(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<StringSliceOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_6681(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut StringSubstringOp {
        let op = FixedArityOperationT::<3, StringSubstringOp>::New_ShadowyOpIndex_7046(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<StringSubstringOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_a416(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: StringToCaseIntlOp_Kind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> *mut StringToCaseIntlOp {
        let op = FixedArityOperationT::<3, StringToCaseIntlOp>::New_ShadowyOpIndex_231a(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<StringToCaseIntlOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_52ad(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: AtomicRMWOp_BinOp,
        args_5: *const StructType,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> *mut StructAtomicRMWOp {
        let op = StructAtomicRMWOp::New(
            this,
            args.to_V_bf85_d0e5(),
            args_2.to_V_Any_Any(),
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::IncrementInputUses_StructAtomicRMWOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_78ca(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV<Any>,
        args_4: AtomicRMWOp_BinOp,
        args_5: *const StructType,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> *mut StructAtomicRMWOp {
        let op = StructAtomicRMWOp::New(
            this,
            args.to_V_bf85_d0e5(),
            args_2.to_V_Any_Any(),
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::IncrementInputUses_StructAtomicRMWOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StructGetOp_075d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: __Cr_optional_15d95<u8>,
    ) -> *mut StructGetOp {
        let op = StructGetOp::New(
            this,
            args.to_V_bf85_d0e5(),
            OptionalV::<EagerFrameState>::new_OptionalOpIndex(args_2),
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::IncrementInputUses_StructGetOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StructGetOp_691b(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<EagerFrameState>,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: __Cr_optional_15d95<u8>,
    ) -> *mut StructGetOp {
        let op = StructGetOp::New(this, args.to_V_bf85_d0e5(), args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        Self::IncrementInputUses_StructGetOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StructSetOp_95fa(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: __Cr_optional_15d95<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOp_Kind,
    ) -> *mut StructSetOp {
        let op = StructSetOp::New(
            this,
            args.to_V_bf85_d0e5(),
            args_2.to_V_Any_Any(),
            OptionalV::<EagerFrameState>::new_OptionalOpIndex(args_3),
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
        Self::IncrementInputUses_StructSetOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StructSetOp_e228(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV<EagerFrameState>,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: __Cr_optional_15d95<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOp_Kind,
    ) -> *mut StructSetOp {
        let op = StructSetOp::New(
            this,
            args.to_V_bf85_d0e5(),
            args_2.to_V_Any_Any(),
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
        Self::IncrementInputUses_StructSetOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_SwitchOp_00db(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: base_Vector_02473<SwitchOp_Case>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> *mut SwitchOp {
        let op = FixedArityOperationT::<1, SwitchOp>::New_ShadowyOpIndex_0140(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<SwitchOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_TaggedBitcastOp_7361(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOp_Kind,
    ) -> *mut TaggedBitcastOp {
        let op =
            FixedArityOperationT::<1, TaggedBitcastOp>::New_ShadowyOpIndex_2c4d(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<TaggedBitcastOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_TailCallOp_eb45(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: base_Vector_02473<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> *mut TailCallOp {
        let op = TailCallOp::New(this, args.base, args_2.to_Vector_const_OpIndex_OpIndex(), args_3);
        Self::IncrementInputUses_TailCallOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_TailCallOp_3127(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndexVectorWrapper,
        args_3: *const TSCallDescriptor,
    ) -> *mut TailCallOp {
        let op = TailCallOp::New(this, args.base, args_2.to_Vector_const_OpIndex(), args_3);
        Self::IncrementInputUses_TailCallOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_c6ee(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Object_Conversion,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> *mut ToNumberOrNumericOp {
        let op = FixedArityOperationT::<3, ToNumberOrNumericOp>::New_ShadowyOpIndex_2b65(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<ToNumberOrNumericOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_b1fd(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: TransitionAndStoreArrayElementOp_Kind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> *mut TransitionAndStoreArrayElementOp {
        let op = FixedArityOperationT::<3, TransitionAndStoreArrayElementOp>::New_ShadowyOpIndex_4c3a(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<TransitionAndStoreArrayElementOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_cb92(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ElementsTransition,
    ) -> *mut TransitionElementsKindOp {
        let op = FixedArityOperationT::<1, TransitionElementsKindOp>::New_ShadowyOpIndex_fb19(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<TransitionElementsKindOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_90d8(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> *mut TransitionElementsKindOrCheckMapOp {
        let op = FixedArityOperationT::<3, TransitionElementsKindOrCheckMapOp>::New_ShadowyOpIndex_1f25(
            this, args, args_2, args_3, args_4,
        );
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<TransitionElementsKindOrCheckMapOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_TrapIfOp_70d2(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> *mut TrapIfOp {
        let op = TrapIfOp::New(
            this,
            args.to_V_Word32_Word32(),
            OptionalV::<EagerFrameState>::new_OptionalOpIndex(args_2),
            args_3,
            args_4,
        );
        Self::IncrementInputUses_TrapIfOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_TrapIfOp_8742(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<EagerFrameState>,
        args_3: bool,
        args_4: TrapId,
    ) -> *mut TrapIfOp {
        let op = TrapIfOp::New(this, args.to_V_Word32_Word32(), args_2, args_3, args_4);
        Self::IncrementInputUses_TrapIfOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_e9d2(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> *mut TruncateJSPrimitiveToUntaggedOp {
        let op = FixedArityOperationT::<1, TruncateJSPrimitiveToUntaggedOp>::New_ShadowyOpIndex_9fd6(
            this, args, args_2, args_3,
        );
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<TruncateJSPrimitiveToUntaggedOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ac11(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> *mut TruncateJSPrimitiveToWord32OrDeoptOp {
        let op = FixedArityOperationT::<2, TruncateJSPrimitiveToWord32OrDeoptOp>::New_ShadowyOpIndex_e0a1(
            this, args, args_2, args_3, args_4,
        );
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<TruncateJSPrimitiveToWord32OrDeoptOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_TryChangeOp_9aa2(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: TryChangeOp_Kind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> *mut TryChangeOp {
        let op = FixedArityOperationT::<1, TryChangeOp>::New_ShadowyOpIndex_98f8(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<TryChangeOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_5656(this: *mut Self, args: ShadowyOpIndex, args_2: ElementsKind) -> *mut TypedArrayLengthOp {
        let op = FixedArityOperationT::<1, TypedArrayLengthOp>::New_ShadowyOpIndex_ElementsKind(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<TypedArrayLengthOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_UnreachableOp(this: *mut Self) -> *mut UnreachableOp {
        let op = FixedArityOperationT::<0, UnreachableOp>::turboshaft_New_Graph_ptr_1390_f9860(this);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<UnreachableOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_9f05(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: *const ArrayType,
    ) -> *mut WasmAllocateArrayOp {
        let op = FixedArityOperationT::<2, WasmAllocateArrayOp>::New_ShadowyOpIndex_3458(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<WasmAllocateArrayOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_7ce3(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> *mut WasmAllocateStructOp {
        let op = FixedArityOperationT::<1, WasmAllocateStructOp>::New_ShadowyOpIndex_41b1(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<WasmAllocateStructOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmFXArgBufferOp(this: *mut Self) -> *mut WasmFXArgBufferOp {
        let op = FixedArityOperationT::<0, WasmFXArgBufferOp>::turboshaft_New_Graph_ptr_1390_ea9fe(this);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<WasmFXArgBufferOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmIncCoverageCounterOp_usize(this: *mut Self, args: usize) -> *mut WasmIncCoverageCounterOp {
        let op = FixedArityOperationT::<0, WasmIncCoverageCounterOp>::New_usize(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<WasmIncCoverageCounterOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmRefFuncOp_ShadowyOpIndex_u32(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: u32,
    ) -> *mut WasmRefFuncOp {
        let op = FixedArityOperationT::<1, WasmRefFuncOp>::New_ShadowyOpIndex_u32(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<WasmRefFuncOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmStackCheckOp_Kind(this: *mut Self, args: JSStackCheckOp_Kind) -> *mut WasmStackCheckOp {
        let op = FixedArityOperationT::<0, WasmStackCheckOp>::turboshaft_New_Kind_Graph_ptr_Kind_1390_f9bc9(this, args);
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<WasmStackCheckOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmTrapOp_d23c(this: *mut Self, args: OptionalOpIndex, args_2: TrapId) -> *mut WasmTrapOp {
        let op = WasmTrapOp::New(this, OptionalV::<EagerFrameState>::new_OptionalOpIndex(args), args_2);
        Self::IncrementInputUses_WasmTrapOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmTrapOp_a319(
        this: *mut Self,
        args: OptionalV<EagerFrameState>,
        args_2: TrapId,
    ) -> *mut WasmTrapOp {
        let op = WasmTrapOp::New(this, args, args_2);
        Self::IncrementInputUses_WasmTrapOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_c2f8(this: *mut Self, args: ShadowyOpIndex, args_2: ValueType) -> *mut WasmTypeAnnotationOp {
        let op = FixedArityOperationT::<1, WasmTypeAnnotationOp>::turboshaft_New_ShadowyOpIndex_ValueType_Graph_ptr_ShadowyOpIndex_ValueType_1390_baedf(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<WasmTypeAnnotationOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmTypeCastOp_53da(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> *mut WasmTypeCastOp {
        let op = WasmTypeCastOp::New(
            this,
            args.to_V_Object_Object(),
            OptionalV::<Map>::new_OptionalOpIndex(args_2),
            OptionalV::<EagerFrameState>::new_OptionalOpIndex(args_3),
            args_4,
        );
        Self::IncrementInputUses_WasmTypeCastOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmTypeCastOp_385a(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<Map>,
        args_3: OptionalV<EagerFrameState>,
        args_4: WasmTypeCheckConfig,
    ) -> *mut WasmTypeCastOp {
        let op = WasmTypeCastOp::New(this, args.to_V_Object_Object(), args_2, args_3, args_4);
        Self::IncrementInputUses_WasmTypeCastOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmTypeCheckOp_ffe4(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> *mut WasmTypeCheckOp {
        let op = WasmTypeCheckOp::New(
            this,
            args.to_V_Object_Object(),
            OptionalV::<Map>::new_OptionalOpIndex(args_2),
            args_3,
        );
        Self::IncrementInputUses_WasmTypeCheckOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmTypeCheckOp_521f(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV<Map>,
        args_3: WasmTypeCheckConfig,
    ) -> *mut WasmTypeCheckOp {
        let op = WasmTypeCheckOp::New(this, args.to_V_Object_Object(), args_2, args_3);
        Self::IncrementInputUses_WasmTypeCheckOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_01f1(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex) -> *mut WeakCollectionGetOp {
        let op = FixedArityOperationT::<2, WeakCollectionGetOp>::turboshaft_New_ShadowyOpIndex_ShadowyOpIndex_Graph_ptr_ShadowyOpIndex_ShadowyOpIndex_1390_8ca31(this, args, args_2);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<WeakCollectionGetOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_9845(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: Word32PairBinopOp_Kind,
    ) -> *mut Word32PairBinopOp {
        let op = FixedArityOperationT::<4, Word32PairBinopOp>::New_ShadowyOpIndex_7c6d(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::turboshaft_IncrementInputUses_T_1180_93ed3::<Word32PairBinopOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Word64Add3Op_7de5(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut Word64Add3Op {
        let op = FixedArityOperationT::<3, Word64Add3Op>::New_ShadowyOpIndex_1931(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<Word64Add3Op>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_752b(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: Word64AddSub128BinopOp_Kind,
    ) -> *mut Word64AddSub128BinopOp {
        let op = FixedArityOperationT::<4, Word64AddSub128BinopOp>::New_ShadowyOpIndex_a248(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::turboshaft_IncrementInputUses_T_1180_93ed3::<Word64AddSub128BinopOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Word64MulWideOp_c051(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Word64MulWideOp_Kind,
    ) -> *mut Word64MulWideOp {
        let op = FixedArityOperationT::<2, Word64MulWideOp>::New_ShadowyOpIndex_50d5(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<Word64MulWideOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_efde(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: WordBinopDeoptOnOverflowOp_Kind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> *mut WordBinopDeoptOnOverflowOp {
        let op = FixedArityOperationT::<3, WordBinopDeoptOnOverflowOp>::New_ShadowyOpIndex_0c42(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        );
        Self::turboshaft_IncrementInputUses_T_1180_fe361::<WordBinopDeoptOnOverflowOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WordBinopOp_8ab2(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> *mut WordBinopOp {
        let op = FixedArityOperationT::<2, WordBinopOp>::New_ShadowyOpIndex_3676(this, args, args_2, args_3, args_4);
        Self::turboshaft_IncrementInputUses_T_1180_28f3f::<WordBinopOp>(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WordUnaryOp_34fc(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: WordUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> *mut WordUnaryOp {
        let op = FixedArityOperationT::<1, WordUnaryOp>::New_ShadowyOpIndex_24ca(this, args, args_2, args_3);
        Self::turboshaft_IncrementInputUses_T_1180_a58eb::<WordUnaryOp>(this, op);
        op
    }

    #[inline]
    pub unsafe fn Replace_DeadOp(this: *mut Self, replaced: OpIndex) {
        let old_op = Self::Get(this, replaced) as *const Operation;
        Self::DecrementInputUses(this, old_op);
        let new_op: *mut DeadOp = {
            let _replace_scope = rt::scoped(OperationBuffer_ReplaceScope::new(&raw mut (*this).operations_, replaced));
            FixedArityOperationT::<0, DeadOp>::turboshaft_New_Graph_ptr_1390_3bb84(this)
        };
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<DeadOp>(this, new_op);
    }

    #[inline]
    pub unsafe fn Replace_GotoOp_Block_ptr_bool(this: *mut Self, replaced: OpIndex, args: *mut Block, args_3: bool) {
        let old_op = Self::Get(this, replaced) as *const Operation;
        Self::DecrementInputUses(this, old_op);
        let old_uses = (*old_op).saturated_use_count;
        let new_op: *mut GotoOp = {
            let _replace_scope = rt::scoped(OperationBuffer_ReplaceScope::new(&raw mut (*this).operations_, replaced));
            FixedArityOperationT::<0, GotoOp>::New_Block_ptr_bool(this, args, args_3)
        };
        (*new_op).base.base.base.saturated_use_count = old_uses;
        Self::turboshaft_IncrementInputUses_T_1180_b6569::<GotoOp>(this, new_op);
    }

    #[inline]
    pub unsafe fn Replace_PhiOp_9800(
        this: *mut Self,
        replaced: OpIndex,
        args: base_Vector_d161b<OpIndex>,
        args_3: RegisterRepresentation,
    ) {
        let old_op = Self::Get(this, replaced) as *const Operation;
        Self::DecrementInputUses(this, old_op);
        let old_uses = (*old_op).saturated_use_count;
        let new_op: *mut PhiOp = {
            let _replace_scope = rt::scoped(OperationBuffer_ReplaceScope::new(&raw mut (*this).operations_, replaced));
            OperationT::<PhiOp>::New_RegisterRepresentation(
                this,
                ShadowyOpIndexVectorWrapper::new_Vector_const_OpIndex(args),
                args_3,
            )
        };
        (*new_op).base.base.saturated_use_count = old_uses;
        Self::IncrementInputUses_PhiOp(this, new_op);
    }

    #[inline(always)]
    pub unsafe fn NewLoopHeader(this: *mut Self, origin: *const Block) -> *mut Block {
        Self::NewBlock_Kind(this, block_kind::kLoopHeader, origin)
    }

    #[inline(always)]
    pub unsafe fn NewBlock(this: *mut Self, origin: *const Block) -> *mut Block {
        Self::NewBlock_Kind(this, block_kind::kMerge, origin)
    }

    #[inline(always)]
    pub unsafe fn NewBlockUnchecked(this: *mut Self, kind: Block_Kind, origin: *const Block) -> *mut Block {
        let v_1 = (*this).next_block_;
        (*this).next_block_ = v_1.wrapping_add(1);
        let result = *(*this).all_blocks_.op_index(v_1);
        rt::new_at(result, Block::new(kind));
        if !origin.is_null() {
            Block::set_pgo_execution_count(result, Block::pgo_execution_count(origin));
        }
        Block::SetOrigin(result, origin);
        result
    }

    #[inline(always)]
    pub unsafe fn NewBlock_Kind(this: *mut Self, kind: Block_Kind, origin: *const Block) -> *mut Block {
        if (*this).next_block_ == (*this).all_blocks_.size() {
            return Self::GrowAndNewBlock(this, kind, origin);
        }
        Self::NewBlockUnchecked(this, kind, origin)
    }

    #[inline(always)]
    pub unsafe fn Add(this: *mut Self, block: *mut Block) -> bool {
        if !ZoneVector::<*mut Block>::empty(&raw const (*this).bound_blocks_) && !Block::HasPredecessors(block) {
            return false;
        }
        (*block).begin_ = Self::next_operation_index(this);
        (*block).index_ = Self::next_block_index(this);
        ZoneVector::<*mut Block>::internal_push_back_T_8c5cf(&raw mut (*this).bound_blocks_, &raw const block);
        let depth = Block::ComputeDominator(block);
        (*this).dominator_tree_depth_ = (*this).dominator_tree_depth_.max(depth);
        (*this).max_merge_pred_count_ = (*this).max_merge_pred_count_.max(Block::PredecessorCount(block) as u32);
        true
    }

    #[inline]
    pub unsafe fn Finalize(this: *mut Self, block: *mut Block) {
        (*block).end_ = Self::next_operation_index(this);
        // Upading mapping from Operations to Blocks for the Operations in {block}.
        let range_1 = Self::operations(this, block);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*mut Self>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*mut Self>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op =
                Graph_OperationIterator::<*mut Self>::turboshaft_op_deref_5b53e(&raw mut begin_1) as *const Operation;
            Self::SetBlockOf(this, Block::index(block), Self::Index(this, op));
            Graph_OperationIterator::<*mut Self>::turboshaft_op_inc_42595(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn TurnLoopIntoMerge(this: *mut Self, loop_: *mut Block) {
        (*loop_).kind_ = block_kind::kMerge;
        let range_1 = Self::operations(this, loop_);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*mut Self>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*mut Self>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*mut Self>::turboshaft_op_deref_5b53e(&raw mut begin_1);
            let pending_phi = Operation::turboshaft_TryCast_1029_2b969::<
                PendingLoopPhiOp,
                { OperationT::<PendingLoopPhiOp>::turboshaft_opcode_c4b0e },
            >(op);
            if !pending_phi.is_null() {
                Self::Replace_PhiOp_9800(
                    this,
                    Self::Index(this, &raw const (*pending_phi).base.base.base),
                    VectorOf_265::<OpIndex>(initializer_list::<OpIndex> {
                        __begin_: &[PendingLoopPhiOp::first(pending_phi)] as *const [OpIndex; 1] as *const OpIndex,
                        __size_: 1,
                    }),
                    (*pending_phi).rep,
                );
            }
            Graph_OperationIterator::<*mut Self>::turboshaft_op_inc_42595(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn next_operation_index(this: *const Self) -> OpIndex { Self::EndIndex(this) }

    #[inline]
    pub unsafe fn next_block_index(this: *const Self) -> BlockIndex {
        BlockIndex::new_u32(ZoneVector::<*mut Block>::size(&raw const (*this).bound_blocks_) as u32)
    }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { (*this).graph_zone_ }

    #[inline]
    pub unsafe fn block_count(this: *const Self) -> u32 {
        ZoneVector::<*mut Block>::size(&raw const (*this).bound_blocks_) as u32
    }

    #[inline]
    pub unsafe fn op_id_count(this: *const Self) -> u32 {
        ((OperationBuffer::size(&raw const (*this).operations_) as usize + (kSlotsPerId - 1)) / kSlotsPerId) as u32
    }

    #[inline]
    pub unsafe fn NumberOfOperationsForDebugging(this: *const Self) -> u32 {
        let mut number_of_operations: u32 = 0;
        let range_1 = Self::AllOperations_const(this);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Self>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Self>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            number_of_operations = number_of_operations.wrapping_add(1);
            Graph_OperationIterator::<*const Self>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        number_of_operations
    }

    #[inline]
    pub unsafe fn op_id_capacity(this: *const Self) -> u32 {
        (OperationBuffer::capacity(&raw const (*this).operations_) as usize / kSlotsPerId) as u32
    }

    #[inline]
    pub unsafe fn BeginIndex(this: *const Self) -> OpIndex {
        let begin = OperationBuffer::BeginIndex(&raw const (*this).operations_);
        begin
    }

    #[inline]
    pub unsafe fn EndIndex(this: *const Self) -> OpIndex {
        let end = OperationBuffer::EndIndex(&raw const (*this).operations_);
        end
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph_OpIndexIterator {
    pub index_: OpIndex,
    pub graph_: *const Graph,
}

impl Graph_OpIndexIterator {
    #[inline]
    pub unsafe fn new(index: OpIndex, graph: *const Graph) -> Self { Self { index_: index, graph_: graph } }

    #[inline]
    pub unsafe fn op_deref(self) -> OpIndex { self.index_ }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = Graph::NextIndex((*this).graph_, (*this).index_);
        this
    }

    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).index_ = Graph::PreviousIndex((*this).graph_, (*this).index_);
        this
    }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_.op_ne(other.index_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph_OperationIterator<T> {
    pub index_: OpIndex,
    pub graph_: T,
}

impl<T: Copy> Graph_OperationIterator<T> {
    #[inline]
    pub unsafe fn new(index: OpIndex, graph: T) -> Self { Self { index_: index, graph_: graph } }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_.op_ne(other.index_) }
}

impl Graph_OperationIterator<*const Graph> {
    #[inline]
    pub unsafe fn turboshaft_op_deref_5e513(this: *mut Self) -> *const Operation {
        Graph::Get_const((*this).graph_, (*this).index_)
    }

    #[inline]
    pub unsafe fn turboshaft_op_inc_fade3(this: *mut Self) -> *mut Self {
        (*this).index_ = Graph::NextIndex((*this).graph_, (*this).index_);
        this
    }

    #[inline]
    pub unsafe fn turboshaft_op_dec_9baa0(this: *mut Self) -> *mut Self {
        (*this).index_ = Graph::PreviousIndex((*this).graph_, (*this).index_);
        this
    }
}

impl Graph_OperationIterator<*mut Graph> {
    #[inline]
    pub unsafe fn turboshaft_op_deref_5b53e(this: *mut Self) -> *mut Operation {
        Graph::Get((*this).graph_, (*this).index_)
    }

    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Operation { Graph::Get((*this).graph_, (*this).index_) }

    #[inline]
    pub unsafe fn turboshaft_op_inc_42595(this: *mut Self) -> *mut Self {
        (*this).index_ = Graph::NextIndex((*this).graph_, (*this).index_);
        this
    }

    #[inline]
    pub unsafe fn turboshaft_op_dec_e6319(this: *mut Self) -> *mut Self {
        (*this).index_ = Graph::PreviousIndex((*this).graph_, (*this).index_);
        this
    }
}

impl Graph {
    #[inline]
    pub unsafe fn AllOperations(this: *mut Self) -> iterator_range<Graph_OperationIterator<*mut Self>> {
        Self::operations_OpIndex_OpIndex(this, Self::BeginIndex(this), Self::EndIndex(this))
    }

    #[inline]
    pub unsafe fn AllOperations_const(this: *const Self) -> iterator_range<Graph_OperationIterator<*const Self>> {
        Self::operations_OpIndex_OpIndex_const(this, Self::BeginIndex(this), Self::EndIndex(this))
    }

    #[inline]
    pub unsafe fn AllOperationIndices(this: *const Self) -> iterator_range<Graph_OpIndexIterator> {
        Self::OperationIndices_OpIndex(this, Self::BeginIndex(this), Self::EndIndex(this))
    }

    #[inline]
    pub unsafe fn operations(
        this: *mut Self,
        block: *const Block,
    ) -> iterator_range<Graph_OperationIterator<*mut Self>> {
        Self::operations_OpIndex_OpIndex(this, (*block).begin_, (*block).end_)
    }

    #[inline]
    pub unsafe fn operations_const(
        this: *const Self,
        block: *const Block,
    ) -> iterator_range<Graph_OperationIterator<*const Self>> {
        Self::operations_OpIndex_OpIndex_const(this, (*block).begin_, (*block).end_)
    }

    #[inline]
    pub unsafe fn OperationIndices(this: *const Self, block: *const Block) -> iterator_range<Graph_OpIndexIterator> {
        Self::OperationIndices_OpIndex(this, (*block).begin_, (*block).end_)
    }

    #[inline]
    pub unsafe fn operations_OpIndex_OpIndex_const(
        this: *const Self,
        begin: OpIndex,
        end: OpIndex,
    ) -> iterator_range<Graph_OperationIterator<*const Self>> {
        iterator_range::<Graph_OperationIterator<*const Self>>::new_T(
            Graph_OperationIterator::<*const Self>::new(begin, this),
            Graph_OperationIterator::<*const Self>::new(end, this),
        )
    }

    #[inline]
    pub unsafe fn operations_OpIndex_OpIndex(
        this: *mut Self,
        begin: OpIndex,
        end: OpIndex,
    ) -> iterator_range<Graph_OperationIterator<*mut Self>> {
        iterator_range::<Graph_OperationIterator<*mut Self>>::new_T(
            Graph_OperationIterator::<*mut Self>::new(begin, this),
            Graph_OperationIterator::<*mut Self>::new(end, this),
        )
    }

    #[inline]
    pub unsafe fn OperationIndices_OpIndex(
        this: *const Self,
        begin: OpIndex,
        end: OpIndex,
    ) -> iterator_range<Graph_OpIndexIterator> {
        iterator_range::<Graph_OpIndexIterator>::new_T(
            Graph_OpIndexIterator::new(begin, this),
            Graph_OpIndexIterator::new(end, this),
        )
    }

    #[inline]
    pub unsafe fn blocks(this: *mut Self) -> iterator_range<DerefPtrIterator<*mut Block>> {
        iterator_range::<DerefPtrIterator<*mut Block>>::new_T(
            DerefPtrIterator::<*mut Block>::new(ZoneVector::<*mut Block>::data(&raw mut (*this).bound_blocks_)),
            DerefPtrIterator::<*mut Block>::new(
                ZoneVector::<*mut Block>::data(&raw mut (*this).bound_blocks_)
                    .add(ZoneVector::<*mut Block>::size(&raw const (*this).bound_blocks_)),
            ),
        )
    }

    #[inline]
    pub unsafe fn blocks_const(this: *const Self) -> iterator_range<DerefPtrIterator<*const Block>> {
        iterator_range::<DerefPtrIterator<*const Block>>::new_T(
            DerefPtrIterator::<*const Block>::new(
                ZoneVector::<*mut Block>::data_const(&raw const (*this).bound_blocks_) as *const *const Block,
            ),
            DerefPtrIterator::<*const Block>::new(
                ZoneVector::<*mut Block>::data_const(&raw const (*this).bound_blocks_)
                    .add(ZoneVector::<*mut Block>::size(&raw const (*this).bound_blocks_))
                    as *const *const Block,
            ),
        )
    }

    #[inline]
    pub unsafe fn blocks_vector(this: *const Self) -> *const ZoneVector<*mut Block> { &raw const (*this).bound_blocks_ }

    #[inline]
    pub unsafe fn IsLoopBackedge(this: *const Self, op: *const GotoOp) -> bool {
        Block::begin((*op).destination).op_le(Self::Index(this, &raw const (*op).base.base.base))
    }

    #[inline]
    pub unsafe fn source_positions_const(this: *const Self) -> *const GrowingOpIndexSidetable<SourcePosition> {
        &raw const (*this).source_positions_
    }

    #[inline]
    pub unsafe fn source_positions(this: *mut Self) -> *mut GrowingOpIndexSidetable<SourcePosition> {
        &raw mut (*this).source_positions_
    }

    #[inline]
    pub unsafe fn operation_origins(this: *mut Self) -> *mut GrowingOpIndexSidetable<OpIndex> {
        &raw mut (*this).operation_origins_
    }

    #[inline]
    pub unsafe fn DominatorTreeDepth(this: *const Self) -> u32 { (*this).dominator_tree_depth_ }

    #[inline]
    pub unsafe fn max_merge_pred_count(this: *const Self) -> u32 { (*this).max_merge_pred_count_ }

    #[inline]
    pub unsafe fn operation_types_const(this: *const Self) -> *const GrowingOpIndexSidetable<Type> {
        &raw const (*this).operation_types_
    }

    #[inline]
    pub unsafe fn operation_types(this: *mut Self) -> *mut GrowingOpIndexSidetable<Type> {
        &raw mut (*this).operation_types_
    }

    #[inline]
    pub unsafe fn ReorderBlocks(this: *mut Self, permutation: base_Vector_02473<u32>) {
        ZoneVector::<*mut Block>::internal_resize_usize_c82b9(
            &raw mut (*this).block_permutation_,
            ZoneVector::<*mut Block>::size(&raw const (*this).bound_blocks_),
        );
        __Cr_swap_T_T_41_242e7::<*mut Block>(&raw mut (*this).block_permutation_, &raw mut (*this).bound_blocks_);
        for i in 0..permutation.size() {
            *ZoneVector::<*mut Block>::op_index(&raw mut (*this).bound_blocks_, i) =
                *ZoneVector::<*mut Block>::op_index(
                    &raw mut (*this).block_permutation_,
                    *permutation.op_index(i) as usize,
                );
            (**ZoneVector::<*mut Block>::op_index(&raw mut (*this).bound_blocks_, i)).index_ =
                BlockIndex::new_u32(i as u32);
        }
    }

    #[inline]
    pub unsafe fn GetOrCreateCompanion(this: *mut Self) -> *mut Self {
        if (*this).companion_.is_null() {
            (*this).companion_ = Zone::New_Graph_Zone_ptr(
                (*this).graph_zone_,
                (*this).graph_zone_,
                (*this).origin_,
                OperationBuffer::size(&raw const (*this).operations_) as usize,
            );
        }
        (*this).companion_
    }

    /// Swap the graph with its companion graph to turn the output of one phase
    /// into the input of the next phase.
    #[inline]
    pub unsafe fn SwapWithCompanion(this: *mut Self) {
        let companion = Self::GetOrCreateCompanion(this);
        __Cr_swap_T_T_41_4e003::<OperationBuffer>(&raw mut (*this).operations_, &raw mut (*companion).operations_);
        __Cr_swap_T_T_41_242e7::<*mut Block>(&raw mut (*this).bound_blocks_, &raw mut (*companion).bound_blocks_);
        __Cr_swap_T_T_41_4e003::<base_Vector_02473<*mut Block>>(
            &raw mut (*this).all_blocks_,
            &raw mut (*companion).all_blocks_,
        );
        __Cr_swap_T_T_41_4e003::<usize>(&raw mut (*this).next_block_, &raw mut (*companion).next_block_);
        __Cr_swap_T_T_41_242e7::<*mut Block>(
            &raw mut (*this).block_permutation_,
            &raw mut (*companion).block_permutation_,
        );
        __Cr_swap_T_T_41_4e003::<*mut Zone>(&raw mut (*this).graph_zone_, &raw mut (*companion).graph_zone_);
        __Cr_swap_T_T_41_4e003::<u32>(
            &raw mut (*this).max_merge_pred_count_,
            &raw mut (*companion).max_merge_pred_count_,
        );
        GrowingOpIndexSidetable::<BlockIndex>::SwapData(
            &raw mut (*this).op_to_block_,
            &raw mut (*companion).op_to_block_,
        );
        GrowingOpIndexSidetable::<SourcePosition>::SwapData(
            &raw mut (*this).source_positions_,
            &raw mut (*companion).source_positions_,
        );
        GrowingOpIndexSidetable::<OpIndex>::SwapData(
            &raw mut (*this).operation_origins_,
            &raw mut (*companion).operation_origins_,
        );
        GrowingOpIndexSidetable::<Type>::SwapData(
            &raw mut (*this).operation_types_,
            &raw mut (*companion).operation_types_,
        );
        // Reseting phase-specific fields.
        (*this).loop_unrolling_analyzer_ = std::ptr::null_mut::<LoopUnrollingAnalyzer>();
        raw_hash_set_1128::container_internal_clear_b64e9(&raw mut (*this).stack_checks_to_remove_.base.base);
    }

    #[inline]
    pub unsafe fn set_loop_unrolling_analyzer(this: *mut Self, loop_unrolling_analyzer: *mut LoopUnrollingAnalyzer) {
        (*this).loop_unrolling_analyzer_ = loop_unrolling_analyzer;
    }

    #[inline]
    pub unsafe fn loop_unrolling_analyzer(this: *const Self) -> *mut LoopUnrollingAnalyzer {
        (*this).loop_unrolling_analyzer_
    }

    #[inline]
    pub unsafe fn stack_checks_to_remove(this: *mut Self) -> *mut ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32 {
        &raw mut (*this).stack_checks_to_remove_
    }

    #[inline]
    pub unsafe fn stack_checks_to_remove_const(
        this: *const Self,
    ) -> *const ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32 {
        &raw const (*this).stack_checks_to_remove_
    }

    #[inline]
    pub unsafe fn has_profile(this: *const Self) -> bool { (*this).has_profile_ }

    #[inline]
    pub unsafe fn set_has_profile(this: *mut Self) { (*this).has_profile_ = true; }

    #[inline]
    pub unsafe fn turboshaft_IncrementInputUses_T_1180_a58eb<Op: Copy>(this: *mut Self, op: *const Op) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<Op>::turboshaft_inputs_const_578b3(op as *const OperationT<Op>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_IncrementInputUses_T_1180_b6569<Op: Copy>(this: *mut Self, op: *const Op) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<Op>::turboshaft_inputs_const_f504b(op as *const OperationT<Op>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_IncrementInputUses_T_1180_28f3f<Op: Copy>(this: *mut Self, op: *const Op) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<Op>::turboshaft_inputs_const_1d50b(op as *const OperationT<Op>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_IncrementInputUses_T_1180_fe361<Op: Copy>(this: *mut Self, op: *const Op) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<Op>::turboshaft_inputs_const_0fef5(op as *const OperationT<Op>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_IncrementInputUses_T_1180_93ed3<Op: Copy>(this: *mut Self, op: *const Op) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<Op>::turboshaft_inputs_const_1ff9d(op as *const OperationT<Op>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn turboshaft_IncrementInputUses_T_1180_977c5<Op: Copy>(this: *mut Self, op: *const Op) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<Op>::turboshaft_inputs_const_e64b7(op as *const OperationT<Op>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ArrayAtomicRMWOp(this: *mut Self, op: *const ArrayAtomicRMWOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 =
            OperationT::<ArrayAtomicRMWOp>::turboshaft_inputs_const_f94bb(op as *const OperationT<ArrayAtomicRMWOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ArrayLengthOp(this: *mut Self, op: *const ArrayLengthOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 =
            OperationT::<ArrayLengthOp>::turboshaft_inputs_const_330f4(op as *const OperationT<ArrayLengthOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_AssertNotNullOp(this: *mut Self, op: *const AssertNotNullOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 =
            OperationT::<AssertNotNullOp>::turboshaft_inputs_const_7d9f7(op as *const OperationT<AssertNotNullOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_AtomicRMWOp(this: *mut Self, op: *const AtomicRMWOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<AtomicRMWOp>::turboshaft_inputs_const_b0f6e(op as *const OperationT<AtomicRMWOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_AtomicWord32PairOp(this: *mut Self, op: *const AtomicWord32PairOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<AtomicWord32PairOp>::turboshaft_inputs_const_07fc5(
            op as *const OperationT<AtomicWord32PairOp>,
        );
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_CallOp(this: *mut Self, op: *const CallOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<CallOp>::turboshaft_inputs_const_20d43(op as *const OperationT<CallOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_CheckMapsOp(this: *mut Self, op: *const CheckMapsOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<CheckMapsOp>::turboshaft_inputs_const_f9b8e(op as *const OperationT<CheckMapsOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_CompareMapsOp(this: *mut Self, op: *const CompareMapsOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 =
            OperationT::<CompareMapsOp>::turboshaft_inputs_const_5730a(op as *const OperationT<CompareMapsOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_DebugPrintOp(this: *mut Self, op: *const DebugPrintOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<DebugPrintOp>::turboshaft_inputs_const_d4790(op as *const OperationT<DebugPrintOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_FastApiCallOp(this: *mut Self, op: *const FastApiCallOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 =
            OperationT::<FastApiCallOp>::turboshaft_inputs_const_3ca87(op as *const OperationT<FastApiCallOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_FrameStateOp(this: *mut Self, op: *const FrameStateOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<FrameStateOp>::turboshaft_inputs_const_2a652(op as *const OperationT<FrameStateOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_JSStackCheckOp(this: *mut Self, op: *const JSStackCheckOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 =
            OperationT::<JSStackCheckOp>::turboshaft_inputs_const_fe7da(op as *const OperationT<JSStackCheckOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_LoadOp(this: *mut Self, op: *const LoadOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<LoadOp>::turboshaft_inputs_const_82286(op as *const OperationT<LoadOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_MakeTupleOp(this: *mut Self, op: *const MakeTupleOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
    }

    #[inline]
    pub unsafe fn IncrementInputUses_PhiOp(this: *mut Self, op: *const PhiOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<PhiOp>::turboshaft_inputs_const_1f6ad(op as *const OperationT<PhiOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ReturnOp(this: *mut Self, op: *const ReturnOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<ReturnOp>::turboshaft_inputs_const_9e201(op as *const OperationT<ReturnOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StoreOp(this: *mut Self, op: *const StoreOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<StoreOp>::turboshaft_inputs_const_def19(op as *const OperationT<StoreOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StringLocaleCompareIntlOp(this: *mut Self, op: *const StringLocaleCompareIntlOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<StringLocaleCompareIntlOp>::turboshaft_inputs_const_9c4c7(
            op as *const OperationT<StringLocaleCompareIntlOp>,
        );
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StructAtomicRMWOp(this: *mut Self, op: *const StructAtomicRMWOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 =
            OperationT::<StructAtomicRMWOp>::turboshaft_inputs_const_a6828(op as *const OperationT<StructAtomicRMWOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StructGetOp(this: *mut Self, op: *const StructGetOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<StructGetOp>::turboshaft_inputs_const_f1ba9(op as *const OperationT<StructGetOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StructSetOp(this: *mut Self, op: *const StructSetOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<StructSetOp>::turboshaft_inputs_const_c08e5(op as *const OperationT<StructSetOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_TailCallOp(this: *mut Self, op: *const TailCallOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<TailCallOp>::turboshaft_inputs_const_7e700(op as *const OperationT<TailCallOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_TrapIfOp(this: *mut Self, op: *const TrapIfOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<TrapIfOp>::turboshaft_inputs_const_1cbd9(op as *const OperationT<TrapIfOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WasmTrapOp(this: *mut Self, op: *const WasmTrapOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT::<WasmTrapOp>::turboshaft_inputs_const_f0a71(op as *const OperationT<WasmTrapOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WasmTypeCastOp(this: *mut Self, op: *const WasmTypeCastOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 =
            OperationT::<WasmTypeCastOp>::turboshaft_inputs_const_a50b1(op as *const OperationT<WasmTypeCastOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WasmTypeCheckOp(this: *mut Self, op: *const WasmTypeCheckOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 =
            OperationT::<WasmTypeCheckOp>::turboshaft_inputs_const_c66f5(op as *const OperationT<WasmTypeCheckOp>);
        for input in rt::values(range_1.begin(), range_1.end()) {
            // Tuples should never be used as input (except inside other tuples, which
            // returned early above).
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn DecrementInputUses(this: *mut Self, op: *const Operation) {
        // Avoid underflow since synthetic MakeTupleOp inputs are not use-counted.
        if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<MakeTupleOp>::turboshaft_opcode_59994 }>(op) {
            return;
        }
        let range_1 = Operation::inputs(op);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Decr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    /// Allocates pointer-stable storage for new blocks, and pushes the pointers
    /// to that storage to `bound_blocks_`. Initialization of the blocks is defered
    /// to when they are actually constructed in `NewBlocks`.
    #[inline(never)]
    pub unsafe fn AllocateNewBlocks(this: *mut Self) {
        let kMinCapacity: usize = 32;
        let next_capacity = kMinCapacity.max((*this).all_blocks_.size().wrapping_mul(2));
        let new_block_count = next_capacity.wrapping_sub((*this).all_blocks_.size());
        let block_storage =
            Zone::internal_AllocateVector_usize_126_c0b9f::<Block>((*this).graph_zone_, new_block_count);
        let new_all_blocks =
            Zone::internal_AllocateVector_usize_126_c0b9f::<*mut Block>((*this).graph_zone_, next_capacity);
        __Cr_copy_T_T_T_128_8e2cf::<*mut Block>(
            (*this).all_blocks_.begin(),
            (*this).all_blocks_.end(),
            new_all_blocks.begin(),
        );
        let insert_begin = new_all_blocks.begin().add((*this).all_blocks_.size());
        for i in 0..new_block_count {
            *insert_begin.add(i) = block_storage.op_index(i);
        }
        let old_all_blocks = (*this).all_blocks_;
        (*this).all_blocks_ = new_all_blocks;
        if !old_all_blocks.empty() {
            Zone::DeleteArray_Block_ptr_Block_ptr_array(
                (*this).graph_zone_,
                old_all_blocks.data(),
                old_all_blocks.length() as usize,
            );
        }
        // Eventually most new blocks will be bound anyway, so pre-allocate as well.
        ZoneVector::<*mut Block>::internal_reserve_usize_5e1d3(
            &raw mut (*this).bound_blocks_,
            (*this).all_blocks_.size(),
        );
    }

    #[inline(never)]
    pub unsafe fn GrowAndNewBlock(this: *mut Self, kind: Block_Kind, origin: *const Block) -> *mut Block {
        Self::AllocateNewBlocks(this);
        Self::NewBlockUnchecked(this, kind, origin)
    }
}

#[inline(always)]
pub unsafe fn AllocateOpStorage(graph: *mut Graph, slot_count: usize) -> *mut usize {
    Graph::Allocate(graph, slot_count)
}

impl Block {
    #[inline(always)]
    pub unsafe fn FirstOperation(this: *const Self, graph: *const Graph) -> *const Operation {
        Graph::Get_const(graph, (*this).begin_)
    }

    #[inline(always)]
    pub unsafe fn turboshaft_LastOperation_Graph_ref_const_7c866(
        this: *const Self,
        graph: *const Graph,
    ) -> *const Operation {
        Graph::Get_const(graph, Graph::PreviousIndex(graph, Self::end(this)))
    }

    #[inline(always)]
    pub unsafe fn turboshaft_LastOperation_Graph_ref_const_70277(
        this: *const Self,
        graph: *mut Graph,
    ) -> *mut Operation {
        Graph::Get(graph, Graph::PreviousIndex(graph, Self::end(this)))
    }

    #[inline(always)]
    pub unsafe fn HasPhis(this: *const Self, graph: *const Graph) -> bool {
        // TODO(dmercadier): consider re-introducing the invariant that Phis are
        // always at the begining of a block to speed up such functions. Currently,
        // in practice, Phis do not appear after the first non-FrameState non-Constant
        // operation, but this is not enforced.
        let range_1 = Graph::operations_const(graph, this);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(op) {
                return true;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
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
    pub unsafe fn ComputeDominator(this: *mut Self) -> u32 {
        if Self::LastPredecessor(this).is_null() {
            // If the block has no predecessors, then it's the start block. We create a
            // jmp_ edge to itself, so that the SetDominator algorithm does not need a
            // special case for when the start block is reached.
            RandomAccessStackDominatorNode_Block::SetAsDominatorRoot(this as *mut RandomAccessStackDominatorNode_Block);
        } else {
            // If the block has one or more predecessors, the dominator is the lowest
            // common ancestor (LCA) of all of the predecessors.

            // Note that for BranchTarget, there is a single predecessor. This doesn't
            // change the logic: the loop won't be entered, and the first (and only)
            // predecessor is set as the dominator.
            // Similarly, since we compute dominators on the fly, when we reach a
            // kLoopHeader, we haven't visited its body yet, and it should only have one
            // predecessor (the backedge is not here yet), which is its dominator.
            let mut dominator = Self::LastPredecessor(this);
            let mut pred = Self::NeighboringPredecessor(dominator);
            while !pred.is_null() {
                dominator = RandomAccessStackDominatorNode_Block::GetCommonDominator(
                    dominator as *const RandomAccessStackDominatorNode_Block,
                    pred as *mut RandomAccessStackDominatorNode_Block,
                );
                pred = Self::NeighboringPredecessor(pred);
            }
            RandomAccessStackDominatorNode_Block::SetDominator(
                this as *mut RandomAccessStackDominatorNode_Block,
                dominator,
            );
        }
        RandomAccessStackDominatorNode_Block::Depth(this as *const RandomAccessStackDominatorNode_Block) as u32
    }
}
