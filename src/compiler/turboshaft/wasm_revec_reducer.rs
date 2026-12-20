// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-revec-reducer.cc, src/compiler/turboshaft/wasm-revec-reducer.h

use crate::lib::algorithm::find;
use crate::lib::array::array;
use crate::lib::deque::DequeRecyclingZoneAllocator;
use crate::lib::hash_table::{
    HashConstIteratorOpIndexHashValueTypeHashNodePtr, HashIteratorOpIndexHashValueTypeHashNodePtr,
    HashIteratorOpIndexHashValueTypeHashNodePtr_2, HashNodePackNode, __hash_const_iterator, __hash_iterator,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{distance_tree_const_iterator, ne_block, ne_operation, next, prev, reverse_iterator};
use crate::lib::optional::{OptionalStorageBaseOffsetDiff, optional};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::set::SetStoreOp;
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeConstIteratorStoreOp, TreeNodeStoreOp, ne_tree_const_iterator};
use crate::lib::unordered_map::{
    UnorderedMapPackNodePtr, UnorderedMapPackNodePtrZoneVector, UnorderedMapShufflePackNode, __hash_map_const_iterator,
    __hash_map_iterator, eq, eq_hash_const_iterator,
};
use crate::lib::unordered_set::UnorderedSetOpIndexOpIndexZoneAllocator;
use crate::lib::utility::{PairOpIndexConstPackNode, PairOpIndexConstShufflePackNode, pair};
use crate::src::base::bounds::{is_in_range_simd128_binop_op_kind, is_in_range_simd128_unary_op_kind};
use crate::src::base::iterator::{
    DerefPtrIterator, IteratorRangeOperationOperation, iterator_range, reversed_iterator_range,
};
use crate::src::base::logging::{unimplemented, unreachable};
use crate::src::base::numerics::safe_conversions::checked_cast_u8_isize;
use crate::src::base::vector::{ConstVector, vector_of_initializer_list};
use crate::src::common::globals::{SIMD128_SIZE, SIMD256_SIZE};
use crate::src::compiler::backend::instruction_codes::ArchOpcode;
use crate::src::compiler::backend::simd_shuffle::{ShuffleEntry32, SimdShuffle};
use crate::src::compiler::turboshaft::representations;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, AssemblerWasmRevecReducer, Construct, Destroy,
    EmitProjectionReducerWasmRevecReducer, GraphEmitterWasmRevecReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::assert_types_reducer::ReduceInputGraphOperation;
use crate::src::compiler::turboshaft::copying_phase::{Call_50, GraphVisitor};
use crate::src::compiler::turboshaft::graph::{Block, Graph, OperationIterator};
use crate::src::compiler::turboshaft::index::{
    ConstOrVWord64, OpIndex, UntaggedUnion, UntaggedUnionFloat32, UntaggedUnionWord32, V, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ChangeOpKind, ConstantOp, LoadOp, LoadOpKind, OPERATION_T_OPCODE, OpEffects, OpMaskT150323855399,
    OpMaskT158913789991, OpMaskT167503724583, OpMaskT176093659175, OpMaskT184683593767, OpMaskT193273528359,
    OpMaskT21474836526, OpMaskT412316860454, OpMaskT420906795046, OpMaskT429496729638, OpMaskT438086664230,
    OpMaskT446676598822, OpMaskT455266533414, Opcode, Operation, OperationT, PendingLoopPhiOp, PhiOp, Simd128BinopOp,
    Simd128BinopOpKind, Simd128ConstantOp, Simd128ExtractLaneOp, Simd128ExtractLaneOpKind, Simd128LaneMemoryOp,
    Simd128LoadTransformOp, Simd128LoadTransformOpTransformKind, Simd128ReplaceLaneOp, Simd128ShiftOp,
    Simd128ShiftOpKind, Simd128ShuffleOp, Simd128ShuffleOpKind, Simd128SplatOp, Simd128SplatOpKind, Simd128TernaryOp,
    Simd128TernaryOpKind, Simd128TestOp, Simd128UnaryOp, Simd128UnaryOpKind, Simd256BinopOpKind,
    Simd256LoadTransformOpTransformKind, Simd256ShiftOpKind, Simd256SplatOpKind, Simd256TernaryOpKind,
    Simd256UnaryOpKind, Simd256UnpackOpKind, StoreOp, WordBinopOp, WordBinopOpKind, cannot_swap_operations,
    cannot_swap_trapping_loads, opcode_name,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, WordRepresentation, eq_memory_representation, ne,
    ne_memory_representation,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{New, ReduceInputGraph, UniformReducerAdapter};
use crate::src::compiler::turboshaft::use_map::{Simd128UseMap, UseMap};
use crate::src::copies::lib::iterator::advance_store_op;
use crate::src::copies::lib::math::abs;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::memcopy::copy_chars_u8_u8;
use crate::src::utils::utils::{compare_chars_equal, print_f};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneDeque, ZoneSetStoreOp, ZoneUnorderedMapPackNodePtr, ZoneUnorderedMapPackNodePtrZoneVector,
    ZoneUnorderedMapShufflePackNode, ZoneUnorderedSetOpIndex, ZoneVector, ZoneVectorOpIndexPairOpIndex,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPackNode, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeGroup {
    pub indexes: [OpIndex; NodeGroup::SIZE as usize],
}

impl NodeGroup {
    /// We currently only support merging two Simd128 into one Simd256.
    pub const SIZE: i32 = SIMD256_SIZE / SIMD128_SIZE;

    #[inline]
    pub unsafe fn new(a: OpIndex, b: OpIndex) -> Self {
        let mut this = Self {
            indexes: {
                let mut v = rt::room!([OpIndex; 2]);
                rt::construct_array(&raw mut v as *mut OpIndex, rt::len(&raw const v), |e_2| *e_2 = OpIndex::new());
                v
            },
        };
        this.indexes[0] = a;
        this.indexes[1] = b;
        this
    }

    #[inline]
    pub unsafe fn size(self) -> usize { Self::SIZE as usize }

    #[inline]
    pub unsafe fn index(self, i: usize) -> OpIndex { *(&raw const self.indexes as *const OpIndex).add(i) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        self.indexes[0].eq(other.indexes[0]) && self.indexes[1].eq(other.indexes[1])
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const OpIndex { &raw const (*this).indexes as *const OpIndex }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const OpIndex {
        (&raw const (*this).indexes as *const OpIndex).offset(Self::SIZE as isize)
    }
}

/// Returns true if all of the nodes in node_group are identical.
/// Splat opcode in WASM SIMD is used to create a vector with identical lanes.
pub unsafe fn is_splat(node_group: NodeGroup) -> bool { node_group.index(1).eq(node_group.index(0)) }

/// A PackNode consists of a fixed number of isomorphic simd128 nodes which can
/// execute in parallel and convert to a 256-bit simd node later. The nodes in a
/// PackNode must satisfy that they can be scheduled in the same basic block and
/// are mutually independent.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PackNode {
    pub nodes: NodeGroup,
    pub operands: ZoneVector<*mut PackNode>,
    pub revectorized_node: V<WordWithBits<256>>,
    pub node_type: PackNodeNodeType,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PackNodeNodeType {
    /// Nodes are naturally packed without special attributes.
    Default,
    /// Nodes do not satisfy some packing rule, but can be
    /// forcely coalesced with a Pack128To256 operation. E.g.
    /// inconsecutive loads. In x64, we can use the vinsertf128
    /// instruction to forcely coalescing two 128-bit values.
    ForcePackNode,
    /// Nodes are simd128_shuffle operations with specific
    /// info.
    ShufflePackNode,
    /// Nodes representing a i8x16/i16x8 to f32x4 conversion.
    BundlePackNode,
    /// One or more nodes already packed by an existing
    /// PackNode.
    IntersectPackNode,
}

impl PackNode {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, node_group: NodeGroup, node_type: PackNodeNodeType) -> Self {
        Self {
            nodes: node_group,
            operands: ZoneVector::<*mut Self>::new(zone),
            revectorized_node: V::<WordWithBits<256>>::new(),
            node_type,
        }
    }

    #[inline]
    pub unsafe fn nodes(this: *const Self) -> *const NodeGroup { &raw const (*this).nodes }

    #[inline]
    pub unsafe fn is_same(this: *const Self, node_group: NodeGroup) -> bool { (*this).nodes.eq(node_group) }

    #[inline]
    pub unsafe fn revectorized_node(this: *const Self) -> V<WordWithBits<256>> { (*this).revectorized_node }

    #[inline]
    pub unsafe fn set_revectorized_node(this: *mut Self, node: V<WordWithBits<256>>) {
        (*this).revectorized_node = node;
    }

    #[inline]
    pub unsafe fn is_default_pack_node(this: *const Self) -> bool {
        matches!((*this).node_type, PackNodeNodeType::Default)
    }

    #[inline]
    pub unsafe fn is_force_pack_node(this: *const Self) -> bool {
        matches!((*this).node_type, PackNodeNodeType::ForcePackNode)
    }

    #[inline]
    pub unsafe fn is_bundle_pack_node(this: *const Self) -> bool {
        matches!((*this).node_type, PackNodeNodeType::BundlePackNode)
    }

    /// We will force-pack nodes for both ForcePackNode and IntersectPackNode.
    #[inline]
    pub unsafe fn is_force_packing(this: *const Self) -> bool {
        matches!((*this).node_type, PackNodeNodeType::ForcePackNode | PackNodeNodeType::IntersectPackNode)
    }

    #[inline]
    pub unsafe fn get_operand(this: *const Self, index: usize) -> *mut Self {
        *ZoneVector::<*mut Self>::index_const(&raw const (*this).operands, index)
    }

    #[inline]
    pub unsafe fn set_operand(this: *mut Self, index: usize, pnode: *mut Self) {
        if ZoneVector::<*mut Self>::size(&raw const (*this).operands) < index.wrapping_add(1) {
            ZoneVector::<*mut Self>::resize(&raw mut (*this).operands, index.wrapping_add(1));
        }
        *ZoneVector::<*mut Self>::index(&raw mut (*this).operands, index) = pnode;
    }

    #[inline]
    pub unsafe fn get_operands_size(this: *const Self) -> usize {
        ZoneVector::<*mut Self>::size(&raw const (*this).operands)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForcePackNode {
    pub nodes: NodeGroup,
    pub operands: ZoneVector<*mut PackNode>,
    pub revectorized_node: V<WordWithBits<256>>,
    pub node_type: PackNodeNodeType,
    pub force_pack_type: ForcePackType,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ForcePackType {
    /// Force pack 2 identical nodes or 2 loads at the same address.
    Splat,
    /// Force pack 2 different nodes.
    General,
}

impl ForcePackNode {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, node_group: NodeGroup, type_: ForcePackType) -> Self {
        let mut this = Self {
            nodes: rt::room!(NodeGroup),
            operands: rt::room!(ZoneVector<*mut PackNode>),
            revectorized_node: rt::room!(V<WordWithBits<256>>),
            node_type: PackNodeNodeType::Default,
            force_pack_type: ForcePackType::Splat,
        };
        *(&raw mut this as *mut PackNode) = PackNode::new(zone, node_group, PackNodeNodeType::ForcePackNode);
        this.force_pack_type = type_;
        this
    }

    #[inline]
    pub unsafe fn force_pack_type(this: *const Self) -> ForcePackType { (*this).force_pack_type }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShufflePackNode {
    pub base: PackNode,
    pub info: SpecificInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecificInfo {
    pub kind: SpecificInfoKind,
    pub param: SpecificInfoParam,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SpecificInfoKind {
    S256Load32Transform,
    S256Load64Transform,
    S256Load8x8U,
    Shufd,
    Shufps,
    S32x8UnpackLow,
    S32x8UnpackHigh,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecificInfoParam {
    pub splat_index: i32,
}

impl SpecificInfoParam {
    #[inline(always)]
    pub unsafe fn shufd_control(&self) -> *mut u8 { &raw const self.splat_index as *mut u8 }

    #[inline(always)]
    pub unsafe fn shufps_control(&self) -> *mut u8 { &raw const self.splat_index as *mut u8 }
}

impl SpecificInfoParam {
    #[inline]
    pub unsafe fn new() -> Self { Self { splat_index: 0 } }
}

impl SpecificInfo {
    #[inline]
    pub unsafe fn kind(this: *mut Self) -> SpecificInfoKind { (*this).kind }

    #[inline]
    pub unsafe fn set_kind(this: *mut Self, kind: SpecificInfoKind) { (*this).kind = kind; }

    #[inline]
    pub unsafe fn set_splat_index(this: *mut Self, value: u8) { (*this).param.splat_index = value as i32; }

    #[inline]
    pub unsafe fn splat_index(self) -> i32 { self.param.splat_index }

    #[inline]
    pub unsafe fn set_shufd_control(this: *mut Self, control: u8) { *(*this).param.shufd_control() = control; }

    #[inline]
    pub unsafe fn shufd_control(mut self) -> u8 { *self.param.shufd_control() }

    #[inline]
    pub unsafe fn set_shufps_control(this: *mut Self, control: u8) { *(*this).param.shufps_control() = control; }

    #[inline]
    pub unsafe fn shufps_control(mut self) -> u8 { *self.param.shufps_control() }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { kind: SpecificInfoKind::S256Load32Transform, param: SpecificInfoParam::new() }
    }
}

impl ShufflePackNode {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, node_group: NodeGroup, kind: SpecificInfoKind) -> Self {
        let mut this = Self {
            base: PackNode::new(zone, node_group, PackNodeNodeType::ShufflePackNode),
            info: SpecificInfo::new(),
        };
        SpecificInfo::set_kind(&raw mut this.info, kind);
        this
    }

    #[inline]
    pub unsafe fn info(this: *mut Self) -> *mut SpecificInfo { &raw mut (*this).info }
}

/// BundlePackNode is used to represent an i8x16/i16x8 to f32x4 conversion.
/// The conversion extracts 4 lanes of i8x16/i16x8 input {base}, starting from
/// lane {offset}, sign/zero extends (is_sign_extract) the extracted lanes to
/// i32x4, then converts i32x4/u32x4 (is_sign_convert) to f32x4.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BundlePackNode {
    pub base_: PackNode,
    pub base: OpIndex,
    pub offset: u8,
    pub lane_size: u8,
    pub is_sign_extract: bool,
    pub is_sign_convert: bool,
}

impl BundlePackNode {
    #[inline]
    pub unsafe fn new(
        zone: *mut Zone,
        node_group: NodeGroup,
        base: OpIndex,
        offset: i8,
        lane_size: u8,
        is_sign_extract: bool,
        is_sign_convert: bool,
    ) -> Self {
        let mut this = Self {
            base_: PackNode::new(zone, node_group, PackNodeNodeType::BundlePackNode),
            base: OpIndex::new(),
            offset: 0,
            lane_size: 0,
            is_sign_extract: false,
            is_sign_convert: false,
        };
        this.base = base;
        this.offset = offset as u8;
        this.lane_size = lane_size;
        this.is_sign_extract = is_sign_extract;
        this.is_sign_convert = is_sign_convert;
        this
    }

    #[inline]
    pub unsafe fn base(this: *const Self) -> OpIndex { (*this).base }

    #[inline]
    pub unsafe fn offset(this: *const Self) -> u8 { (*this).offset }

    #[inline]
    pub unsafe fn lane_size(this: *const Self) -> u8 { (*this).lane_size }

    #[inline]
    pub unsafe fn is_sign_extract(this: *const Self) -> bool { (*this).is_sign_extract }

    #[inline]
    pub unsafe fn is_sign_convert(this: *const Self) -> bool { (*this).is_sign_convert }
}

impl PackNode {
    #[inline]
    pub unsafe fn as_force_pack_node(this: *mut Self) -> *mut ForcePackNode { this as *mut ForcePackNode }

    #[inline]
    pub unsafe fn as_shuffle_pack_node(this: *mut Self) -> *mut ShufflePackNode { this as *mut ShufflePackNode }

    #[inline]
    pub unsafe fn as_bundle_pack_node(this: *mut Self) -> *mut BundlePackNode { this as *mut BundlePackNode }
}

/// An auxiliary tree structure with a set of PackNodes based on the Superword
/// Level Parallelism (SLP) vectorization technique. The build_tree method will
/// start from a selected root, e.g. a group of consecutive stores, and extend
/// through value inputs to create new PackNodes if the inputs are valid, or
/// conclude that the current PackNode is a leaf and terminate the tree.
/// Below is an example of SLPTree where loads and stores in each PackNode are
/// all consecutive.
/// [Load0, Load1]  [Load2, Load3]
///           \       /
///          [Add0, Add1]
///                |
///         [Store0, Store1]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SLPTree {
    pub graph: *mut Graph,
    pub analyzer: *mut WasmRevecAnalyzer,
    pub phase_zone: *mut Zone,
    pub root: *mut PackNode,
    /// Maps a specific node to PackNode.
    pub node_to_packnode: ZoneUnorderedMapPackNodePtr,
    /// Maps a node to multiple IntersectPackNodes.
    pub node_to_intersect_packnodes: ZoneUnorderedMapPackNodePtrZoneVector,
    /// Maps the shared Load/Simd128LoadTransform of matched shuffle-splat or
    /// Load8x8U patterns to the ShufflePackNodes that consume it.
    pub load_to_shuffle_packnodes: ZoneUnorderedMapShufflePackNode,
    pub reorder_inputs: ZoneUnorderedSetOpIndex,
}

impl SLPTree {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneUnorderedSetOpIndex::destroy(&raw mut (*this).reorder_inputs);
        ZoneUnorderedMapShufflePackNode::destroy_2(&raw mut (*this).load_to_shuffle_packnodes);
        ZoneUnorderedMapPackNodePtrZoneVector::destroy_2(&raw mut (*this).node_to_intersect_packnodes);
        ZoneUnorderedMapPackNodePtr::destroy(&raw mut (*this).node_to_packnode);
    }
}

/// Information for extending i8x16/i16x8 to f32x4.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtendIntToF32x4Info {
    pub extend_from: OpIndex,
    /// 0 or 8
    pub start_lane: u8,
    /// 1(i8) or 2(i16)
    pub lane_size: u8,
    /// extract_lane_s or extract_lane_u
    pub is_sign_extract: bool,
    /// f32x4.convert_i32x4_s or f32x4.convert_i32x4_u
    pub is_sign_convert: bool,
}

/// Per-lane information for extending i8x16/i16x8 to f32x4.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LaneExtendInfo {
    pub extract_from: OpIndex,
    pub extract_kind: Simd128ExtractLaneOpKind,
    /// Lane index is always 0-15, use uint8_t
    pub extract_lane_index: u8,
    pub change_kind: ChangeOpKind,
    /// Lane index is always 0-15, use uint8_t
    pub replace_lane_index: u8,
}

impl SLPTree {
    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *mut Graph, analyzer: *mut WasmRevecAnalyzer, zone: *mut Zone) {
        (*this).graph = graph;
        (*this).analyzer = analyzer;
        (*this).phase_zone = zone;
        (*this).root = std::ptr::null_mut::<PackNode>();
        ZoneUnorderedMapPackNodePtr::construct(&raw mut (*this).node_to_packnode, zone, 0);
        ZoneUnorderedMapPackNodePtrZoneVector::construct(&raw mut (*this).node_to_intersect_packnodes, zone, 0);
        ZoneUnorderedMapShufflePackNode::construct(&raw mut (*this).load_to_shuffle_packnodes, zone, 0);
        ZoneUnorderedSetOpIndex::construct(&raw mut (*this).reorder_inputs, (*this).phase_zone, 0);
    }
}

impl ExtendIntToF32x4Info {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            extend_from: OpIndex::new(),
            start_lane: 0,
            lane_size: 0,
            is_sign_extract: false,
            is_sign_convert: false,
        }
    }
}

impl LaneExtendInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            extract_from: OpIndex::new(),
            extract_kind: Simd128ExtractLaneOpKind::I8x16S,
            extract_lane_index: 0,
            change_kind: ChangeOpKind::FloatConversion,
            replace_lane_index: 0,
        }
    }
}

impl SLPTree {
    #[inline]
    pub unsafe fn get_node_mapping(this: *mut Self) -> *mut ZoneUnorderedMapPackNodePtr {
        &raw mut (*this).node_to_packnode
    }

    #[inline]
    pub unsafe fn get_intersect_node_mapping(this: *mut Self) -> *mut ZoneUnorderedMapPackNodePtrZoneVector {
        &raw mut (*this).node_to_intersect_packnodes
    }

    /// Maps the shared Load/Simd128LoadTransform feeding matched shuffle-splat
    /// or Load8x8U patterns to the ShufflePackNodes that consume it, so the
    /// reducer can emit the vector load-transform when it visits the load
    /// itself, rather than re-deriving it when visiting each shuffle.
    #[inline]
    pub unsafe fn get_load_to_shuffle_pack_nodes_mapping(this: *mut Self) -> *mut ZoneUnorderedMapShufflePackNode {
        &raw mut (*this).load_to_shuffle_packnodes
    }

    #[inline]
    pub unsafe fn get_reorder_inputs(this: *mut Self) -> *mut ZoneUnorderedSetOpIndex {
        &raw mut (*this).reorder_inputs
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut Graph { (*this).graph }

    pub const MAX_RECURSION_DEPTH: usize = 1000;
}

impl rt::Destroy for SLPTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut SLPTree) { SLPTree::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRevecAnalyzer {
    pub data: *mut PipelineData,
    pub graph: *mut Graph,
    pub phase_zone: *mut Zone,
    pub store_seeds: ZoneVectorOpIndexPairOpIndex,
    pub reduce_seeds: ZoneVectorOpIndexPairOpIndex,
    pub module: *const WasmModule,
    pub revectorizable_node: ZoneUnorderedMapPackNodePtr,
    pub revectorizable_intersect_node: ZoneUnorderedMapPackNodePtrZoneVector,
    pub revectorizable_load_shuffle_node: ZoneUnorderedMapShufflePackNode,
    pub should_reduce: bool,
    /// Numerator/denominator for revectorized_percent(): number of SIMD128
    /// operations combined into SIMD256, and the total number of SIMD128
    /// operations in the function. Force-packed and intersect nodes are excluded
    /// from the numerator.
    pub revectorized_simd128_count: usize,
    pub simd128_op_count: usize,
    pub use_map: *mut Simd128UseMap,
    pub reorder_inputs: ZoneUnorderedSetOpIndex,
    /// Used as a local hash-set, always clear after use.
    pub shared_set: ZoneUnorderedSetOpIndex,
    /// Used as a local deque, always clear after use.
    pub shared_deque: ZoneDeque<OpIndex>,
}

impl WasmRevecAnalyzer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneDeque::<OpIndex>::destroy::<128, 128>(&raw mut (*this).shared_deque);
        ZoneUnorderedSetOpIndex::destroy(&raw mut (*this).shared_set);
        ZoneUnorderedSetOpIndex::destroy(&raw mut (*this).reorder_inputs);
        ZoneUnorderedMapShufflePackNode::destroy_2(&raw mut (*this).revectorizable_load_shuffle_node);
        ZoneUnorderedMapPackNodePtrZoneVector::destroy_2(&raw mut (*this).revectorizable_intersect_node);
        ZoneUnorderedMapPackNodePtr::destroy(&raw mut (*this).revectorizable_node);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut PipelineData, zone: *mut Zone, graph: *mut Graph) {
        (*this).data = data;
        (*this).graph = graph;
        (*this).phase_zone = zone;
        (*this).store_seeds = ZoneVectorOpIndexPairOpIndex::new((*this).phase_zone);
        (*this).reduce_seeds = ZoneVectorOpIndexPairOpIndex::new((*this).phase_zone);
        (*this).module = PipelineData::wasm_module((*this).data);
        ZoneUnorderedMapPackNodePtr::construct(&raw mut (*this).revectorizable_node, (*this).phase_zone, 0);
        ZoneUnorderedMapPackNodePtrZoneVector::construct(
            &raw mut (*this).revectorizable_intersect_node,
            (*this).phase_zone,
            0,
        );
        ZoneUnorderedMapShufflePackNode::construct(
            &raw mut (*this).revectorizable_load_shuffle_node,
            (*this).phase_zone,
            0,
        );
        (*this).should_reduce = false;
        (*this).revectorized_simd128_count = 0;
        (*this).simd128_op_count = 0;
        (*this).use_map = std::ptr::null_mut::<Simd128UseMap>();
        ZoneUnorderedSetOpIndex::construct(&raw mut (*this).reorder_inputs, (*this).phase_zone, 0);
        ZoneUnorderedSetOpIndex::construct(&raw mut (*this).shared_set, (*this).phase_zone, 0);
        (*this).shared_deque = ZoneDeque::<OpIndex>::new((*this).phase_zone);
        Self::run(this);
    }

    #[inline]
    pub unsafe fn should_reduce(this: *const Self) -> bool { (*this).should_reduce }

    /// Percentage (0-100) of this function's SIMD128 operations that were
    /// combined into SIMD256 operations. Only meaningful once the analysis has
    /// decided to vectorize (i.e. when should_reduce() is true).
    #[inline]
    pub unsafe fn revectorized_percent(this: *const Self) -> i32 {
        if (*this).simd128_op_count == 0 {
            return 0;
        }
        rt::div((*this).revectorized_simd128_count.wrapping_mul(100), (*this).simd128_op_count) as i32
    }

    #[inline]
    pub unsafe fn get_pack_node(this: *mut Self, ig_index: OpIndex) -> *mut PackNode {
        let it = UnorderedMapPackNodePtr::find_op_index(&raw mut (*this).revectorizable_node.base, &raw const ig_index);
        if !eq::<OpIndex, *mut PackNode>(it, UnorderedMapPackNodePtr::end(&raw mut (*this).revectorizable_node.base)) {
            return (*it.arrow()).second;
        }
        std::ptr::null_mut::<PackNode>()
    }

    #[inline]
    pub unsafe fn get_intersect_pack_nodes(this: *mut Self, node: OpIndex) -> *mut ZoneVector<*mut PackNode> {
        let it = UnorderedMapPackNodePtrZoneVector::find(
            &raw mut (*this).revectorizable_intersect_node.base,
            &raw const node,
        );
        if !eq::<OpIndex, ZoneVector<*mut PackNode>>(
            it,
            UnorderedMapPackNodePtrZoneVector::end(&raw mut (*this).revectorizable_intersect_node.base),
        ) {
            return &raw mut (*it.arrow()).second;
        }
        std::ptr::null_mut::<ZoneVector<*mut PackNode>>()
    }

    /// Returns the ShufflePackNodes that {node} (a Load or simd128_load_transform)
    /// feeds as the shared input of matched shuffle-splat or Load8x8U
    /// pattern(s), if any. A single load can feed multiple distinct shuffle
    /// patterns (e.g. two different splats of the same 128-bit load).
    #[inline]
    pub unsafe fn get_load_shuffle_pack_nodes(this: *mut Self, node: OpIndex) -> *mut ZoneVector<*mut ShufflePackNode> {
        let it =
            UnorderedMapShufflePackNode::find(&raw mut (*this).revectorizable_load_shuffle_node.base, &raw const node);
        if !eq::<OpIndex, ZoneVector<*mut ShufflePackNode>>(
            it,
            UnorderedMapShufflePackNode::end(&raw mut (*this).revectorizable_load_shuffle_node.base),
        ) {
            return &raw mut (*it.arrow()).second;
        }
        std::ptr::null_mut::<ZoneVector<*mut ShufflePackNode>>()
    }

    #[inline]
    pub unsafe fn get_reduced_input(this: *mut Self, pnode: *const PackNode, index: usize) -> OpIndex {
        if index >= PackNode::get_operands_size(pnode) {
            return OpIndex::invalid();
        }
        PackNode::revectorized_node(PackNode::get_operand(pnode, index)).base
    }

    #[inline]
    pub unsafe fn get_start_operation(
        this: *mut Self,
        pnode: *const PackNode,
        node: OpIndex,
        op: *const Operation,
    ) -> *const Operation {
        let start = (*PackNode::nodes(pnode)).index(0);
        if start.eq(node) { op } else { Graph::get_mut((*this).graph, start) }
    }

    #[inline]
    pub unsafe fn uses(this: *mut Self, node: OpIndex) -> ConstVector<OpIndex> {
        UseMap::uses((*this).use_map as *const UseMap, node)
    }

    #[inline]
    pub unsafe fn has_reorder_input(this: *mut Self, node: OpIndex) -> bool {
        UnorderedSetOpIndexOpIndexZoneAllocator::contains(&raw const (*this).reorder_inputs.base, &raw const node)
    }

    #[inline]
    pub unsafe fn get_shared_op_index_set(this: *mut Self) -> *mut ZoneUnorderedSetOpIndex {
        &raw mut (*this).shared_set
    }

    #[inline]
    pub unsafe fn get_shared_op_index_deque(this: *mut Self) -> *mut ZoneDeque<OpIndex> {
        &raw mut (*this).shared_deque
    }
}

impl rt::Destroy for WasmRevecAnalyzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRevecAnalyzer) { WasmRevecAnalyzer::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRevecReducer {
    pub base: UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>,
    pub module: *const WasmModule,
    pub analyzer: *mut WasmRevecAnalyzer,
}

impl WasmRevecReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::construct::<(), (), (), (), ()>(
            this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>,
        );
        (*this).module = PipelineData::wasm_module(AssemblerWasmRevecReducer::data(Self::asm(this)));
        (*this).analyzer = PipelineData::wasm_revec_analyzer(AssemblerWasmRevecReducer::data(Self::asm(this)));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::destroy(
            this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmRevecReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerWasmRevecReducer
    }

    #[inline]
    pub unsafe fn get_extract_op_if_needed(
        this: *mut Self,
        pnode: *const PackNode,
        ig_index: OpIndex,
        og_index: OpIndex,
    ) -> OpIndex {
        if GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, ig_index, -1).valid() {
            // The op is already emitted while emitting ForcePackNode input trees.
            return OpIndex::invalid();
        }
        let lane = checked_cast_u8_isize(rt::ptr_diff(
            find::<OpIndex, OpIndex>(
                NodeGroup::begin(PackNode::nodes(pnode)),
                NodeGroup::end(PackNode::nodes(pnode)),
                &raw const ig_index,
            ),
            NodeGroup::begin(PackNode::nodes(pnode)),
        ));
        // We dont need to extract node for ForcePackNode.
        let range = WasmRevecAnalyzer::uses((*this).analyzer, ig_index);
        for use_ in rt::values(range.begin(), range.end()) {
            let use_pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, use_);
            if !use_pnode.is_null() && !PackNode::is_force_packing(use_pnode) {
                let use_op = Graph::get(AssemblerWasmRevecReducer::input_graph(Self::asm(this)), use_);
                // Extract128 is needed for the additional Simd128 store before
                // Simd256 store in case of OOB trap at the higher 128-bit address.
                let is_first_store = matches!((*use_op).opcode, Opcode::Store)
                    && (*PackNode::nodes(use_pnode)).index(0).eq(use_)
                    && (*PackNode::nodes(use_pnode)).index(0).lt((*PackNode::nodes(use_pnode)).index(1));
                // Packed extension unary/binary ops still use SIMD128 inputs
                // and need an Extract128 node.
                if !is_extension_op(use_op) && !is_first_store {
                    continue;
                }
            }
            return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_extract128_lane(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                V::<WordWithBits<256>>::from_op_index(og_index),
                lane,
            );
        }
        // We return invalid() to indicate that this node can be dropped, because
        // it has already been covered by some other replacement (as revectorization
        // typically converts two nodes to one).
        OpIndex::invalid()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_constant(
        this: *mut Self,
        ig_index: V<WordWithBits<128>>,
        constant_op: *const Simd128ConstantOp,
    ) -> V<WordWithBits<128>> {
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index.base);
        if pnode.is_null() {
            return V::from_op_index(
                UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_input_graph_simd128_constant_2::<
                    Self,
                    (),
                    0,
                    (),
                    (),
                >(
                    this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>,
                    ig_index.base,
                    constant_op,
                ),
            );
        }
        let mut og_index = PackNode::revectorized_node(pnode);
        // Skip revectorized node.
        if !og_index.base.valid() {
            let inputs = *PackNode::nodes(pnode);
            let op0 = Operation::cast_const::<Simd128ConstantOp>(Graph::get(
                AssemblerWasmRevecReducer::input_graph(Self::asm(this)),
                inputs.index(0),
            ));
            let op1 = Operation::cast_const::<Simd128ConstantOp>(Graph::get(
                AssemblerWasmRevecReducer::input_graph(Self::asm(this)),
                inputs.index(1),
            ));
            rt::local!(value, [u8; SIMD256_SIZE as usize]);
            rt::memcpy_inline(
                value as *mut rt::c_void,
                array::<u8, 16>::data_const(&raw const (*op0).value) as *const rt::c_void,
                SIMD128_SIZE as usize,
            );
            rt::memcpy_inline(
                (value as *mut u8).offset(SIMD128_SIZE as isize) as *mut rt::c_void,
                array::<u8, 16>::data_const(&raw const (*op1).value) as *const rt::c_void,
                SIMD128_SIZE as usize,
            );
            og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_constant(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                value as *const u8,
            );
            PackNode::set_revectorized_node(pnode, og_index);
        }
        V::from_op_index(Self::get_extract_op_if_needed(this, pnode, ig_index.base, og_index.base))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_load_transform(
        this: *mut Self,
        ig_index: V<WordWithBits<128>>,
        load_transform: *const Simd128LoadTransformOp,
    ) -> V<WordWithBits<128>> {
        // If this load transform is the shared k64Zero input of one or more
        // matched Load8x8U shuffle patterns, emit the vector load-transform(s)
        // here, at the load transform's own position, so they can't be
        // reordered past a store that may follow before the shuffles are
        // reached. A single load transform can feed multiple distinct shuffle
        // patterns.
        let shuffle_pnodes = WasmRevecAnalyzer::get_load_shuffle_pack_nodes((*this).analyzer, ig_index.base);
        if !shuffle_pnodes.is_null() {
            for shuffle_pnode in rt::values(
                ZoneVector::<*mut ShufflePackNode>::begin(shuffle_pnodes),
                ZoneVector::<*mut ShufflePackNode>::end(shuffle_pnodes),
            ) {
                if PackNode::revectorized_node(shuffle_pnode as *const PackNode).base.valid() {
                    continue;
                }
                let mut base = GraphVisitor::<Self>::map_to_new_graph_v_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer(&raw mut (*Self::asm(this)).base_reducer_stack, Simd128LoadTransformOp::base(load_transform), -1);
                let index = GraphVisitor::<Self>::map_to_new_graph_v_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer(&raw mut (*Self::asm(this)).base_reducer_stack, Simd128LoadTransformOp::index(load_transform), -1);
                let shuffle_og_index =
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_load_transform(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                        base,
                        index,
                        (*load_transform).load_kind,
                        Simd256LoadTransformOpTransformKind::_8x8U,
                        (*load_transform).offset,
                    );
                PackNode::set_revectorized_node(shuffle_pnode as *mut PackNode, shuffle_og_index);
            }
        }
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index.base);
        if pnode.is_null() || !PackNode::is_default_pack_node(pnode) {
            return V::from_op_index(UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_input_graph_simd128_load_transform_2::<Self, (), 0, (), ()>(this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>, ig_index.base, load_transform));
        }
        let mut og_index = PackNode::revectorized_node(pnode);
        // Skip revectorized node.
        if !og_index.base.valid() {
            let mut base = GraphVisitor::<Self>::map_to_new_graph_v_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer(&raw mut (*Self::asm(this)).base_reducer_stack, Simd128LoadTransformOp::base(load_transform), -1);
            let index = GraphVisitor::<Self>::map_to_new_graph_v_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer(&raw mut (*Self::asm(this)).base_reducer_stack, Simd128LoadTransformOp::index(load_transform), -1);
            let offset = (*load_transform).offset;
            if !is_splat(*PackNode::nodes(pnode)) && (*PackNode::nodes(pnode)).index(0).ne(ig_index.base) {
                // Needs to update offset and base to align with node0.
                let op0 = Operation::cast_const::<Simd128LoadTransformOp>(Graph::get(
                    AssemblerWasmRevecReducer::input_graph(Self::asm(this)),
                    (*PackNode::nodes(pnode)).index(0),
                ));
                let add_op0 = Operation::cast_const::<WordBinopOp>(Graph::get(
                    AssemblerWasmRevecReducer::input_graph(Self::asm(this)),
                    Simd128LoadTransformOp::base(op0).base,
                ));
                let offset0 = Operation::cast_const::<ConstantOp>(Graph::get(
                    AssemblerWasmRevecReducer::input_graph(Self::asm(this)),
                    WordBinopOp::right(add_op0).base,
                ));
                let add_op = Operation::cast::<WordBinopOp>(Graph::get_mut(
                    AssemblerWasmRevecReducer::output_graph(Self::asm(this)),
                    base.base,
                )) as *const WordBinopOp;
                let offset1 = Operation::cast::<ConstantOp>(Graph::get_mut(
                    AssemblerWasmRevecReducer::output_graph(Self::asm(this)),
                    WordBinopOp::right(add_op).base,
                )) as *const ConstantOp;
                if !ConstantOp::eq(offset0, offset1) {
                    let og_offset0 =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::word_ptr_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                            ConstantOp::word64(offset0),
                        );
                    base = V::<WordWithBits<64>>::cast::<UntaggedUnionWord32>(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmRevecReducer>,
                    >::word_binop(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                        WordBinopOp::left(add_op),
                        V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(og_offset0),
                        WordBinopOpKind::Add,
                        WordRepresentation::word64(),
                    ));
                }
            }
            og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_load_transform(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                base,
                index,
                (*load_transform).load_kind,
                Self::get256_load_transform_kind_from128((*load_transform).transform_kind),
                offset,
            );
            PackNode::set_revectorized_node(pnode, og_index);
        }
        V::from_op_index(Self::get_extract_op_if_needed(this, pnode, ig_index.base, og_index.base))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load(this: *mut Self, ig_index: OpIndex, load: *const LoadOp) -> OpIndex {
        // If this load is the shared input of one or more matched shuffle-splat
        // patterns (k32Splat/k64Splat), emit the vector load-transform(s) here,
        // at the load's own position, so they can't be reordered past a store
        // that may follow before the shuffle(s) are reached. A single load can
        // feed multiple distinct splat patterns (e.g. splatting two different
        // lanes of the same 128-bit load). The scalar load below is still
        // emitted normally afterward, since it may have other, non-packed uses.
        let shuffle_pnodes = WasmRevecAnalyzer::get_load_shuffle_pack_nodes((*this).analyzer, ig_index);
        if !shuffle_pnodes.is_null() {
            for shuffle_pnode in rt::values(
                ZoneVector::<*mut ShufflePackNode>::begin(shuffle_pnodes),
                ZoneVector::<*mut ShufflePackNode>::end(shuffle_pnodes),
            ) {
                if PackNode::revectorized_node(shuffle_pnode as *const PackNode).base.valid() {
                    continue;
                }
                let is_32 = matches!(
                    SpecificInfo::kind(ShufflePackNode::info(shuffle_pnode)),
                    SpecificInfoKind::S256Load32Transform
                );
                let bytes_per_lane: i32 = if is_32 { 4 } else { 8 };
                // Mask splat_index to get the lane offset within the 128-bit vector.
                // For 32-bit lanes: mask is 3 (bits 0-1), for 64-bit lanes: mask is 1
                // (bit 0).
                let lane_mask: i32 = if is_32 { 3 } else { 1 };
                // splat_index*bytes_per_lane is at most 12 (for 32-bit) or 8 (for
                // 64-bit); load.offset is the WASM memarg immediate (up to
                // INT32_MAX). Compute in int64 to avoid signed-int32 overflow that
                // would sign-extend to a negative base.
                let splat_offset =
                    (((*ShufflePackNode::info(shuffle_pnode)).splat_index() & lane_mask) * bytes_per_lane) as isize;
                let offset = splat_offset + (*load).offset as isize;
                let base = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::word_ptr_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>, ConstOrVWord64::from_op_index(GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, LoadOp::base(load), -1)), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>, offset)));
                let index = V::<WordWithBits<64>>::from_op_index(if LoadOp::index(load).has_value() {
                    GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, LoadOp::index(load).value(), -1)
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::int_ptr_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                        0,
                    )
                    .base
                });
                let transform_kind: Simd256LoadTransformOpTransformKind = if is_32 {
                    Simd256LoadTransformOpTransformKind::_32Splat
                } else {
                    Simd256LoadTransformOpTransformKind::_64Splat
                };
                let shuffle_og_index =
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_load_transform(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                        base,
                        index,
                        (*load).kind,
                        transform_kind,
                        0,
                    );
                PackNode::set_revectorized_node(shuffle_pnode as *mut PackNode, shuffle_og_index);
            }
        }
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index);
        if pnode.is_null() || !PackNode::is_default_pack_node(pnode) {
            return UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_input_graph_load_2::<
                Self,
                (),
                0,
                (),
                (),
            >(
                this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>, ig_index, load
            );
        }
        let mut og_index = PackNode::revectorized_node(pnode).base;
        // Skip revectorized node.
        if !og_index.valid() {
            let start = Operation::cast_const::<LoadOp>(WasmRevecAnalyzer::get_start_operation(
                (*this).analyzer,
                pnode,
                ig_index,
                &raw const (*load).base.base,
            ));
            let base = GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, LoadOp::base(load), -1);
            // We need to use {load}'s index here because there could be different
            // ChangeOps from the same index. If {start} != {load}, it's possible
            // that the ChangeOp of {start} has not been visited yet.
            let index = GraphVisitor::<Self>::map_to_new_graph_optional_op_index(
                &raw mut (*Self::asm(this)).base_reducer_stack,
                LoadOp::index(load),
                -1,
            );
            og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::load_optional_op_index(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                base,
                index,
                (*load).kind,
                MemoryRepresentation::simd256(),
                (*start).offset,
                0,
            );
            PackNode::set_revectorized_node(pnode, V::<WordWithBits<256>>::from_op_index(og_index));
        }
        // Emit extract op if needed.
        Self::get_extract_op_if_needed(this, pnode, ig_index, og_index)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store(this: *mut Self, ig_index: OpIndex, store: *const StoreOp) -> OpIndex {
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index);
        if pnode.is_null() {
            return UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_input_graph_store_2::<
                Self,
                (),
                0,
                (),
            >(
                this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>, ig_index, store
            );
        }
        let og_index = PackNode::revectorized_node(pnode).base;
        // Skip revectorized node.
        if !og_index.valid() {
            let start = Operation::cast_const::<StoreOp>(WasmRevecAnalyzer::get_start_operation(
                (*this).analyzer,
                pnode,
                ig_index,
                &raw const (*store).base.base,
            ));
            // It's possible that an OOB is trapped at the higher 128-bit address
            // after the lower 128-bit store is executed. To ensure a consistent
            // memory state before and after revectorization, emit the first 128-bit
            // store before the 256-bit revectorized store.
            if ig_index.eq((*PackNode::nodes(pnode)).index(0)) {
                UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_input_graph_store_2::<
                    Self,
                    (),
                    0,
                    (),
                >(
                    this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>, ig_index, store
                );
            }
            let base = GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::base(store), -1);
            // We need to use {store}'s index here because there could be different
            // ChangeOps from the same index. If {start} != {store}, it's possible
            // that the ChangeOp of {start} has not been visited yet.
            let index = GraphVisitor::<Self>::map_to_new_graph_optional_op_index(
                &raw mut (*Self::asm(this)).base_reducer_stack,
                StoreOp::index(store),
                -1,
            );
            let value =
                V::<WordWithBits<256>>::from_op_index(WasmRevecAnalyzer::get_reduced_input((*this).analyzer, pnode, 0));
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::store_optional_op_index_atomic_memory_order(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>, base, index, value.base, (*store).kind, MemoryRepresentation::simd256(), (*store).write_barrier, StoreOp::memory_order(store), (*start).offset, 0, false, TRUSTED_POINTER_NULL_TAG);
            // Set an arbitrary valid OpIndex here to skip reduce later.
            PackNode::set_revectorized_node(pnode, V::<WordWithBits<256>>::from_op_index(ig_index));
        }
        // No extract op needed for Store.
        OpIndex::invalid()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_phi(this: *mut Self, ig_index: OpIndex, phi: *const PhiOp) -> OpIndex {
        if representations::eq((*phi).rep.base, RegisterRepresentation::simd128().base) {
            let mut pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index);
            if !pnode.is_null() {
                let mut og_index = PackNode::revectorized_node(pnode).base;
                // Don't reduce revectorized node.
                if !og_index.valid() {
                    og_index = GraphVisitor::<Self>::resolve_phi::<ReduceInputGraphPhiClosure>(
                        &raw mut (*Self::asm(this)).base_reducer_stack,
                        phi,
                        &mut ReduceInputGraphPhiClosure { this_: this, pnode: &raw mut pnode },
                        RegisterRepresentation::simd256(),
                    );
                    PackNode::set_revectorized_node(pnode, V::<WordWithBits<256>>::from_op_index(og_index));
                }
                let extract_op_index = Self::get_extract_op_if_needed(this, pnode, ig_index, og_index);
                // If phis are not be mapped to anything in the new graph,
                // they will be skipped in fix_loop_phis in copying-phase.
                // Return og_index to create the mapping.
                if extract_op_index.eq(OpIndex::invalid()) {
                    return og_index;
                } else {
                    return extract_op_index;
                }
            }
        }
        UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_input_graph_phi_2::<
            Self,
            (),
            0,
            (),
            (),
            (),
            (),
            (),
        >(this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>, ig_index, phi)
    }

    #[inline]
    pub unsafe fn fix_loop_phi(
        this: *mut Self,
        input_phi: *const PhiOp,
        output_index: OpIndex,
        output_graph_loop: *mut Block,
    ) {
        if representations::eq((*input_phi).rep.base, RegisterRepresentation::simd128().base) {
            let phi_index = Graph::index(
                AssemblerWasmRevecReducer::input_graph(Self::asm(this)),
                &raw const (*input_phi).base.base,
            );
            let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, phi_index);
            if !pnode.is_null() {
                let pending_index = PackNode::revectorized_node(pnode);
                if Block::contains(output_graph_loop, pending_index.base) {
                    // Need to skip any replaced op.
                    let pending_phi = Operation::try_cast_mut::<
                        PendingLoopPhiOp,
                        { OperationT::<PendingLoopPhiOp>::OPCODE as u8 },
                    >(Graph::get_mut(
                        AssemblerWasmRevecReducer::output_graph(Self::asm(this)),
                        pending_index.base,
                    ));
                    if !pending_phi.is_null() {
                        Graph::replace::<RegisterRepresentation>(
                            AssemblerWasmRevecReducer::output_graph(Self::asm(this)),
                            pending_index.base,
                            vector_of_initializer_list::<OpIndex>(initializer_list::<OpIndex> {
                                __begin: &[
                                    PendingLoopPhiOp::first(pending_phi),
                                    WasmRevecAnalyzer::get_reduced_input((*this).analyzer, pnode, 1),
                                ] as *const [OpIndex; 2] as *const OpIndex,
                                __size: 2,
                            }),
                            RegisterRepresentation::simd256(),
                        );
                        return;
                    }
                }
            }
        }
        ReducerBase::<GraphEmitterWasmRevecReducer>::fix_loop_phi_wasm_revec_reducer(
            this as *mut ReducerBase<GraphEmitterWasmRevecReducer>,
            input_phi,
            output_index,
            output_graph_loop,
        );
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_unary(
        this: *mut Self,
        ig_index: V<WordWithBits<128>>,
        unary: *const Simd128UnaryOp,
    ) -> V<WordWithBits<128>> {
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index.base);
        if pnode.is_null() || !PackNode::is_default_pack_node(pnode) {
            return V::from_op_index(
                UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_input_graph_simd128_unary_2::<
                    Self,
                    (),
                    0,
                    (),
                    (),
                >(
                    this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>, ig_index.base, unary
                ),
            );
        }
        let mut og_index = PackNode::revectorized_node(pnode);
        // Skip revectorized node.
        if !og_index.base.valid() {
            let input =
                V::<WordWithBits<256>>::from_op_index(WasmRevecAnalyzer::get_reduced_input((*this).analyzer, pnode, 0));
            if !input.base.valid() {
                let input_128 = GraphVisitor::<Self>::map_to_new_graph_v_simd128(
                    &raw mut (*Self::asm(this)).base_reducer_stack,
                    Simd128UnaryOp::input(unary),
                    -1,
                );
                og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_unary_simd128(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                    input_128,
                    Self::get_simd256_unary_kind((*unary).kind),
                );
            } else {
                og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_unary(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                    input,
                    Self::get_simd256_unary_kind((*unary).kind),
                );
            }
            PackNode::set_revectorized_node(pnode, og_index);
        }
        V::from_op_index(Self::get_extract_op_if_needed(this, pnode, ig_index.base, og_index.base))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_binop(
        this: *mut Self,
        ig_index: V<WordWithBits<128>>,
        op: *const Simd128BinopOp,
    ) -> V<WordWithBits<128>> {
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index.base);
        if pnode.is_null() || !PackNode::is_default_pack_node(pnode) {
            return V::from_op_index(
                UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_input_graph_simd128_binop_2::<
                    Self,
                    (),
                    0,
                    (),
                    (),
                >(
                    this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>, ig_index.base, op
                ),
            );
        }
        let mut og_index = PackNode::revectorized_node(pnode);
        // Skip revectorized node.
        if !og_index.base.valid() {
            if PackNode::get_operands_size(pnode) < 2 {
                let left = GraphVisitor::<Self>::map_to_new_graph_v_simd128(
                    &raw mut (*Self::asm(this)).base_reducer_stack,
                    Simd128BinopOp::left(op),
                    -1,
                );
                let right = GraphVisitor::<Self>::map_to_new_graph_v_simd128(
                    &raw mut (*Self::asm(this)).base_reducer_stack,
                    Simd128BinopOp::right(op),
                    -1,
                );
                og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_binop_simd128(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                    left,
                    right,
                    Self::get_simd256_bin_op_kind((*op).kind),
                );
            } else {
                let left = V::<WordWithBits<256>>::from_op_index(WasmRevecAnalyzer::get_reduced_input(
                    (*this).analyzer,
                    pnode,
                    0,
                ));
                let right = V::<WordWithBits<256>>::from_op_index(WasmRevecAnalyzer::get_reduced_input(
                    (*this).analyzer,
                    pnode,
                    1,
                ));
                og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_binop(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                    left,
                    right,
                    Self::get_simd256_bin_op_kind((*op).kind),
                );
            }
            PackNode::set_revectorized_node(pnode, og_index);
        }
        V::from_op_index(Self::get_extract_op_if_needed(this, pnode, ig_index.base, og_index.base))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_shift(
        this: *mut Self,
        ig_index: V<WordWithBits<128>>,
        op: *const Simd128ShiftOp,
    ) -> V<WordWithBits<128>> {
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index.base);
        if pnode.is_null() {
            return V::from_op_index(
                UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_input_graph_simd128_shift_2::<
                    Self,
                    (),
                    0,
                    (),
                    (),
                >(
                    this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>, ig_index.base, op
                ),
            );
        }
        let mut og_index = PackNode::revectorized_node(pnode);
        // Skip revectorized node.
        if !og_index.base.valid() {
            let input =
                V::<WordWithBits<256>>::from_op_index(WasmRevecAnalyzer::get_reduced_input((*this).analyzer, pnode, 0));
            let shift = GraphVisitor::<Self>::map_to_new_graph_v(
                &raw mut (*Self::asm(this)).base_reducer_stack,
                Simd128ShiftOp::shift(op),
                -1,
            );
            og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_shift(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                input,
                shift,
                Self::get_simd256_shift_op_kind((*op).kind),
            );
            PackNode::set_revectorized_node(pnode, og_index);
        }
        V::from_op_index(Self::get_extract_op_if_needed(this, pnode, ig_index.base, og_index.base))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_ternary(
        this: *mut Self,
        ig_index: V<WordWithBits<128>>,
        ternary: *const Simd128TernaryOp,
    ) -> V<WordWithBits<128>> {
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index.base);
        if pnode.is_null() {
            return V::from_op_index(
                UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_input_graph_simd128_ternary_2::<
                    Self,
                    (),
                    0,
                    (),
                    (),
                >(
                    this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>, ig_index.base, ternary
                ),
            );
        }
        let mut og_index = PackNode::revectorized_node(pnode);
        // Skip revectorized node.
        if !og_index.base.valid() {
            let first =
                V::<WordWithBits<256>>::from_op_index(WasmRevecAnalyzer::get_reduced_input((*this).analyzer, pnode, 0));
            let second =
                V::<WordWithBits<256>>::from_op_index(WasmRevecAnalyzer::get_reduced_input((*this).analyzer, pnode, 1));
            let third =
                V::<WordWithBits<256>>::from_op_index(WasmRevecAnalyzer::get_reduced_input((*this).analyzer, pnode, 2));
            og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_ternary(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                first,
                second,
                third,
                Self::get_simd256_ternary_kind((*ternary).kind),
            );
            PackNode::set_revectorized_node(pnode, og_index);
        }
        V::from_op_index(Self::get_extract_op_if_needed(this, pnode, ig_index.base, og_index.base))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_splat(
        this: *mut Self,
        ig_index: V<WordWithBits<128>>,
        op: *const Simd128SplatOp,
    ) -> V<WordWithBits<128>> {
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index.base);
        if pnode.is_null() {
            return V::from_op_index(
                UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_input_graph_simd128_splat_2::<
                    Self,
                    (),
                    0,
                    (),
                    (),
                >(
                    this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>, ig_index.base, op
                ),
            );
        }
        let mut og_index = PackNode::revectorized_node(pnode);
        // Skip revectorized node.
        if !og_index.base.valid() {
            og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_splat(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                GraphVisitor::<Self>::map_to_new_graph_v_any(
                    &raw mut (*Self::asm(this)).base_reducer_stack,
                    Simd128SplatOp::input(op),
                    -1,
                )
                .base,
                Self::get256_splat_op_kind_from128((*op).kind),
            );
            PackNode::set_revectorized_node(pnode, og_index);
        }
        V::from_op_index(Self::get_extract_op_if_needed(this, pnode, ig_index.base, og_index.base))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_shuffle(
        this: *mut Self,
        ig_index: V<WordWithBits<128>>,
        op: *const Simd128ShuffleOp,
    ) -> V<WordWithBits<128>> {
        let p = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index.base);
        if p.is_null() {
            return V::from_op_index(
                UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_input_graph_simd128_shuffle_2::<
                    Self,
                    (),
                    0,
                    (),
                    (),
                >(
                    this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>, ig_index.base, op
                ),
            );
        }
        let pnode = PackNode::as_shuffle_pack_node(p);
        let mut og_index = PackNode::revectorized_node(pnode as *const PackNode);
        // Skip revectorized node.
        if !og_index.base.valid() {
            let kind = SpecificInfo::kind(ShufflePackNode::info(pnode));
            match kind {
                // The vector load-transform for these two kinds is emitted when the
                // reducer visits the shared Load/Simd128LoadTransform itself (see
                // REDUCE_INPUT_GRAPH(Load) and REDUCE_INPUT_GRAPH
                // (simd128_load_transform)), which always happens before this shuffle
                // is visited. So revectorized_node() is already valid by the time we
                // get here, and the `!og_index.valid()` check above already skipped
                // this switch entirely.
                SpecificInfoKind::S256Load32Transform
                | SpecificInfoKind::S256Load64Transform
                | SpecificInfoKind::S256Load8x8U => {
                    unreachable!();
                }
                SpecificInfoKind::Shufd => {
                    let og_left = V::<WordWithBits<256>>::from_op_index(WasmRevecAnalyzer::get_reduced_input(
                        (*this).analyzer,
                        pnode as *const PackNode,
                        0,
                    ));
                    og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_shufd(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                        og_left,
                        (*ShufflePackNode::info(pnode)).shufd_control(),
                    );
                    PackNode::set_revectorized_node(pnode as *mut PackNode, og_index);
                }
                SpecificInfoKind::Shufps => {
                    let og_left = V::<WordWithBits<256>>::from_op_index(WasmRevecAnalyzer::get_reduced_input(
                        (*this).analyzer,
                        pnode as *const PackNode,
                        0,
                    ));
                    let og_right = V::<WordWithBits<256>>::from_op_index(WasmRevecAnalyzer::get_reduced_input(
                        (*this).analyzer,
                        pnode as *const PackNode,
                        1,
                    ));
                    og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_shufps(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                        og_left,
                        og_right,
                        (*ShufflePackNode::info(pnode)).shufps_control(),
                    );
                    PackNode::set_revectorized_node(pnode as *mut PackNode, og_index);
                }
                SpecificInfoKind::S32x8UnpackLow => {
                    let og_left = V::<WordWithBits<256>>::from_op_index(WasmRevecAnalyzer::get_reduced_input(
                        (*this).analyzer,
                        pnode as *const PackNode,
                        0,
                    ));
                    let og_right = V::<WordWithBits<256>>::from_op_index(WasmRevecAnalyzer::get_reduced_input(
                        (*this).analyzer,
                        pnode as *const PackNode,
                        1,
                    ));
                    og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_unpack(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                        og_left,
                        og_right,
                        Simd256UnpackOpKind::_32x8Low,
                    );
                    PackNode::set_revectorized_node(pnode as *mut PackNode, og_index);
                }
                SpecificInfoKind::S32x8UnpackHigh => {
                    let og_left = V::<WordWithBits<256>>::from_op_index(WasmRevecAnalyzer::get_reduced_input(
                        (*this).analyzer,
                        pnode as *const PackNode,
                        0,
                    ));
                    let og_right = V::<WordWithBits<256>>::from_op_index(WasmRevecAnalyzer::get_reduced_input(
                        (*this).analyzer,
                        pnode as *const PackNode,
                        1,
                    ));
                    og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_unpack(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                        og_left,
                        og_right,
                        Simd256UnpackOpKind::_32x8High,
                    );
                    PackNode::set_revectorized_node(pnode as *mut PackNode, og_index);
                }
            }
        }
        V::from_op_index(Self::get_extract_op_if_needed(this, pnode as *const PackNode, ig_index.base, og_index.base))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_replace_lane(
        this: *mut Self,
        ig_index: OpIndex,
        replace: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        let pnode = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index);
        if pnode.is_null() || !PackNode::is_bundle_pack_node(pnode) {
            return UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_input_graph_simd128_replace_lane_2::<Self, (), 0, (), ()>(this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>, ig_index, replace);
        }
        let mut og_index = PackNode::revectorized_node(pnode);
        // Don't reduce revectorized node.
        if !og_index.base.valid() {
            let bundle_pnode = PackNode::as_bundle_pack_node(pnode) as *const BundlePackNode;
            let base_index = V::<WordWithBits<128>>::from_op_index(GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, BundlePackNode::base(bundle_pnode), -1));
            let mut i16x8_index = base_index;
            let i32x8_index: V<WordWithBits<256>> = if BundlePackNode::is_sign_extract(bundle_pnode) {
                if BundlePackNode::lane_size(bundle_pnode) == 1 {
                    if BundlePackNode::offset(bundle_pnode) == 0 {
                        i16x8_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd128_unary(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                            base_index,
                            Simd128UnaryOpKind::I16x8SConvertI8x16Low,
                        );
                    } else {
                        i16x8_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd128_unary(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                            base_index,
                            Simd128UnaryOpKind::I16x8SConvertI8x16High,
                        );
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_unary_simd128(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                    i16x8_index,
                    Simd256UnaryOpKind::I32x8SConvertI16x8,
                )
            } else {
                if BundlePackNode::lane_size(bundle_pnode) == 1 {
                    if BundlePackNode::offset(bundle_pnode) == 0 {
                        i16x8_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd128_unary(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                            base_index,
                            Simd128UnaryOpKind::I16x8UConvertI8x16Low,
                        );
                    } else {
                        i16x8_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd128_unary(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                            base_index,
                            Simd128UnaryOpKind::I16x8UConvertI8x16High,
                        );
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_unary_simd128(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                    i16x8_index,
                    Simd256UnaryOpKind::I32x8UConvertI16x8,
                )
            };
            if BundlePackNode::is_sign_convert(bundle_pnode) {
                og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_unary(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                    i32x8_index,
                    Simd256UnaryOpKind::F32x8SConvertI32x8,
                );
            } else {
                og_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd256_unary(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                    i32x8_index,
                    Simd256UnaryOpKind::F32x8UConvertI32x8,
                );
            }
            PackNode::set_revectorized_node(pnode, og_index);
        }
        Self::get_extract_op_if_needed(this, pnode, ig_index, og_index.base)
    }

    #[inline]
    pub unsafe fn reduce_inputs_of_op(this: *mut Self, start_marker: OpIndex, op_index: OpIndex) {
        // Reduce all the operations of op_index's input tree which are
        // bigger than the start_marker. The traversal is done in BFS to ensure all
        // inputs are visited. Inputs will be sorted to keep the original order.
        let current_input_block =
            GraphVisitor::<Self>::current_input_block(&raw mut (*Self::asm(this)).base_reducer_stack);
        let inputs = WasmRevecAnalyzer::get_shared_op_index_deque((*this).analyzer);
        let visited = WasmRevecAnalyzer::get_shared_op_index_set((*this).analyzer);
        DequeRecyclingZoneAllocator::<OpIndex>::push_back::<128>(
            inputs as *mut DequeRecyclingZoneAllocator<OpIndex>,
            &raw const op_index,
        );
        while !DequeRecyclingZoneAllocator::<OpIndex>::empty(inputs as *const DequeRecyclingZoneAllocator<OpIndex>) {
            let mut idx = *DequeRecyclingZoneAllocator::<OpIndex>::front::<128>(
                inputs as *mut DequeRecyclingZoneAllocator<OpIndex>,
            );
            DequeRecyclingZoneAllocator::<OpIndex>::pop_front::<128>(
                inputs as *mut DequeRecyclingZoneAllocator<OpIndex>,
            );
            let op = Graph::get(AssemblerWasmRevecReducer::input_graph(Self::asm(this)), idx);
            let range = Operation::inputs(op);
            for input in rt::values(range.begin(), range.end()) {
                if input.gt(start_marker) {
                    if !UnorderedSetOpIndexOpIndexZoneAllocator::insert_x(
                        visited as *mut UnorderedSetOpIndexOpIndexZoneAllocator,
                        &raw const input,
                    )
                    .second
                    {
                        continue;
                    }
                    DequeRecyclingZoneAllocator::<OpIndex>::push_back::<128>(
                        inputs as *mut DequeRecyclingZoneAllocator<OpIndex>,
                        &raw const input,
                    );
                }
            }
        }
        // Reduce inputs in original order.
        let mut idx = Graph::next_index(AssemblerWasmRevecReducer::input_graph(Self::asm(this)), start_marker);
        while idx.lt(op_index) {
            if UnorderedSetOpIndexOpIndexZoneAllocator::contains(
                visited as *const UnorderedSetOpIndexOpIndexZoneAllocator,
                &raw const idx,
            ) {
                GraphVisitor::<Self>::visit_op_and_update_mapping::<AssemblerWasmRevecReducer>(
                    &raw mut (*Self::asm(this)).base_reducer_stack,
                    idx,
                    current_input_block,
                );
            }
            idx = Graph::next_index(AssemblerWasmRevecReducer::input_graph(Self::asm(this)), idx);
        }
        UnorderedSetOpIndexOpIndexZoneAllocator::clear(visited as *mut UnorderedSetOpIndexOpIndexZoneAllocator);
    }

    #[inline]
    pub unsafe fn reduce_force_or_intersect_pack_node<Op: Copy, Continuation: Copy>(
        this: *mut Self,
        pnode: *mut PackNode,
        ig_index: OpIndex,
        og_index: *mut OpIndex,
    ) where
        Continuation: ReduceInputGraph<Op, (), (), (), (), (), ()> + New<EmitProjectionReducerWasmRevecReducer>,
    {
        let mut og_inputs = array::<OpIndex, 2>::new();
        // The operation order in pnode is determined by the store or reduce
        // seed when building the SLPTree. It is not guaranteed to align with
        // the visiting order in each basic block from the input graph. E.g. we
        // can have a block including operations {a1, a2, b1, b2}, and the
        // SLPTree can be pnode1: (a2, a1), pnode2: (b1, b2) if a2 is input
        // of b1, and a1 is input of b2.
        let swap_order = (*PackNode::nodes(pnode)).index(0).gt((*PackNode::nodes(pnode)).index(1));
        let mut idx: usize = 0;
        while idx < (*PackNode::nodes(pnode)).size() {
            'next: {
                let i: usize = if swap_order { 1usize.wrapping_sub(idx) } else { idx };
                let cur_index = (*PackNode::nodes(pnode)).index(i);
                if (*og_index).valid() && cur_index.eq(ig_index) {
                    *array::<OpIndex, 2>::index(&raw mut og_inputs, i) = *og_index;
                } else {
                    // The current index may already be reduced by the IntersectPackNode.
                    *array::<OpIndex, 2>::index(&raw mut og_inputs, i) = GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, cur_index, -1);
                }
                if (*array::<OpIndex, 2>::index(&raw mut og_inputs, i)).valid() {
                    break 'next;
                }
                if cur_index.ne(ig_index) {
                    Self::reduce_inputs_of_op(this, ig_index, cur_index);
                }
                let op = Operation::cast_const::<Op>(Graph::get(
                    AssemblerWasmRevecReducer::input_graph(Self::asm(this)),
                    cur_index,
                ));
                *array::<OpIndex, 2>::index(&raw mut og_inputs, i) =
                    <Continuation as ReduceInputGraph<Op, (), (), (), (), (), ()>>::reduce_input_graph(
                        &mut <Continuation as New<EmitProjectionReducerWasmRevecReducer>>::new(
                            this as *mut EmitProjectionReducerWasmRevecReducer,
                        ),
                        cur_index,
                        op,
                    );
                if cur_index.eq(ig_index) {
                    *og_index = *array::<OpIndex, 2>::index(&raw mut og_inputs, i);
                } else {
                    // We have to create the mapping as cur_index may exist in other
                    // IntersectPackNode and reduce again.
                    GraphVisitor::<Self>::create_old_to_new_mapping_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer(&raw mut (*Self::asm(this)).base_reducer_stack, cur_index, *array::<OpIndex, 2>::index(&raw mut og_inputs, i));
                }
            }
            idx += 1;
        }
        let revec_index = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd_pack128_to256(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
            V::<WordWithBits<128>>::from_op_index(*array::<OpIndex, 2>::index(&raw mut og_inputs, 0)),
            V::<WordWithBits<128>>::from_op_index(*array::<OpIndex, 2>::index(&raw mut og_inputs, 1)),
        )
        .base;
        PackNode::set_revectorized_node(pnode, V::<WordWithBits<256>>::from_op_index(revec_index));
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation<Op: Copy, Continuation: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Op,
    ) -> OpIndex
    where
        Continuation: New<EmitProjectionReducerWasmRevecReducer> + ReduceInputGraph<Op, (), (), (), (), (), ()>,
    {
        let mut og_index = OpIndex::new();
        // Reduce ForcePackNode.
        let p = WasmRevecAnalyzer::get_pack_node((*this).analyzer, ig_index);
        if !p.is_null() && PackNode::is_force_pack_node(p) {
            let pnode = PackNode::as_force_pack_node(p);
            if !PackNode::revectorized_node(pnode as *const PackNode).base.valid() {
                match ForcePackNode::force_pack_type(pnode) {
                    ForcePackType::Splat => {
                        // The og_index may already be reduced by an IntersectPackNode.
                        let mut reduced_index = GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, ig_index, -1);
                        if !reduced_index.valid() {
                            let mut t = <Continuation as New<EmitProjectionReducerWasmRevecReducer>>::new(
                                this as *mut EmitProjectionReducerWasmRevecReducer,
                            );
                            reduced_index =
                                <Continuation as ReduceInputGraph<Op, (), (), (), (), (), ()>>::reduce_input_graph(
                                    &raw mut t, ig_index, op,
                                );
                            og_index = reduced_index;
                        }
                        let revec_index =
                            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmRevecReducer>>::simd_pack128_to256(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                                V::<WordWithBits<128>>::from_op_index(reduced_index),
                                V::<WordWithBits<128>>::from_op_index(reduced_index),
                            )
                            .base;
                        PackNode::set_revectorized_node(
                            pnode as *mut PackNode,
                            V::<WordWithBits<256>>::from_op_index(revec_index),
                        );
                    }
                    ForcePackType::General => {
                        Self::reduce_force_or_intersect_pack_node::<Op, Continuation>(
                            this,
                            pnode as *mut PackNode,
                            ig_index,
                            &raw mut og_index,
                        );
                    }
                }
            }
        }
        // Reduce IntersectPackNode.
        let intersect_packnodes = WasmRevecAnalyzer::get_intersect_pack_nodes((*this).analyzer, ig_index);
        if !intersect_packnodes.is_null() {
            for pnode in rt::values(
                ZoneVector::<*mut PackNode>::begin(intersect_packnodes),
                ZoneVector::<*mut PackNode>::end(intersect_packnodes),
            ) {
                if !PackNode::revectorized_node(pnode).base.valid() {
                    Self::reduce_force_or_intersect_pack_node::<Op, Continuation>(
                        this,
                        pnode,
                        ig_index,
                        &raw mut og_index,
                    );
                }
            }
        }
        if og_index.valid() {
            return og_index;
        }
        if GraphVisitor::<Self>::map_to_new_graph_op_index_op_index_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, ig_index, -1).valid() {
            // The op is already emitted while emitting ForcePackNode input trees.
            return OpIndex::invalid();
        }
        <Continuation as ReduceInputGraph<Op, (), (), (), (), (), ()>>::reduce_input_graph(
            &mut <Continuation as New<EmitProjectionReducerWasmRevecReducer>>::new(
                this as *mut EmitProjectionReducerWasmRevecReducer,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn get_simd256_unary_kind(simd128_kind: Simd128UnaryOpKind) -> Simd256UnaryOpKind {
        match simd128_kind {
            Simd128UnaryOpKind::S128Not => Simd256UnaryOpKind::S256Not,
            Simd128UnaryOpKind::I8x16Abs => Simd256UnaryOpKind::I8x32Abs,
            Simd128UnaryOpKind::I8x16Neg => Simd256UnaryOpKind::I8x32Neg,
            Simd128UnaryOpKind::I16x8ExtAddPairwiseI8x16S => Simd256UnaryOpKind::I16x16ExtAddPairwiseI8x32S,
            Simd128UnaryOpKind::I16x8ExtAddPairwiseI8x16U => Simd256UnaryOpKind::I16x16ExtAddPairwiseI8x32U,
            Simd128UnaryOpKind::I32x4ExtAddPairwiseI16x8S => Simd256UnaryOpKind::I32x8ExtAddPairwiseI16x16S,
            Simd128UnaryOpKind::I32x4ExtAddPairwiseI16x8U => Simd256UnaryOpKind::I32x8ExtAddPairwiseI16x16U,
            Simd128UnaryOpKind::I16x8Abs => Simd256UnaryOpKind::I16x16Abs,
            Simd128UnaryOpKind::I16x8Neg => Simd256UnaryOpKind::I16x16Neg,
            Simd128UnaryOpKind::I32x4Abs => Simd256UnaryOpKind::I32x8Abs,
            Simd128UnaryOpKind::I32x4Neg => Simd256UnaryOpKind::I32x8Neg,
            Simd128UnaryOpKind::F32x4Abs => Simd256UnaryOpKind::F32x8Abs,
            Simd128UnaryOpKind::F32x4Neg => Simd256UnaryOpKind::F32x8Neg,
            Simd128UnaryOpKind::F32x4Sqrt => Simd256UnaryOpKind::F32x8Sqrt,
            Simd128UnaryOpKind::F64x2Abs => Simd256UnaryOpKind::F64x4Abs,
            Simd128UnaryOpKind::F64x2Neg => Simd256UnaryOpKind::F64x4Neg,
            Simd128UnaryOpKind::F64x2Sqrt => Simd256UnaryOpKind::F64x4Sqrt,
            Simd128UnaryOpKind::I32x4UConvertF32x4 => Simd256UnaryOpKind::I32x8UConvertF32x8,
            Simd128UnaryOpKind::I32x4SConvertF32x4 => Simd256UnaryOpKind::I32x8SConvertF32x8,
            Simd128UnaryOpKind::F32x4UConvertI32x4 => Simd256UnaryOpKind::F32x8UConvertI32x8,
            Simd128UnaryOpKind::F32x4SConvertI32x4 => Simd256UnaryOpKind::F32x8SConvertI32x8,
            Simd128UnaryOpKind::I32x4RelaxedTruncF32x4S => Simd256UnaryOpKind::I32x8RelaxedTruncF32x8S,
            Simd128UnaryOpKind::I32x4RelaxedTruncF32x4U => Simd256UnaryOpKind::I32x8RelaxedTruncF32x8U,
            Simd128UnaryOpKind::F32x4Ceil => Simd256UnaryOpKind::F32x8Ceil,
            Simd128UnaryOpKind::F32x4Floor => Simd256UnaryOpKind::F32x8Floor,
            Simd128UnaryOpKind::F32x4Trunc => Simd256UnaryOpKind::F32x8Trunc,
            Simd128UnaryOpKind::F32x4NearestInt => Simd256UnaryOpKind::F32x8NearestInt,
            Simd128UnaryOpKind::I64x2SConvertI32x4Low | Simd128UnaryOpKind::I64x2SConvertI32x4High => {
                Simd256UnaryOpKind::I64x4SConvertI32x4
            }
            Simd128UnaryOpKind::I64x2UConvertI32x4Low | Simd128UnaryOpKind::I64x2UConvertI32x4High => {
                Simd256UnaryOpKind::I64x4UConvertI32x4
            }
            Simd128UnaryOpKind::I32x4SConvertI16x8Low | Simd128UnaryOpKind::I32x4SConvertI16x8High => {
                Simd256UnaryOpKind::I32x8SConvertI16x8
            }
            Simd128UnaryOpKind::I32x4UConvertI16x8Low | Simd128UnaryOpKind::I32x4UConvertI16x8High => {
                Simd256UnaryOpKind::I32x8UConvertI16x8
            }
            Simd128UnaryOpKind::I16x8SConvertI8x16Low | Simd128UnaryOpKind::I16x8SConvertI8x16High => {
                Simd256UnaryOpKind::I16x16SConvertI8x16
            }
            Simd128UnaryOpKind::I16x8UConvertI8x16Low | Simd128UnaryOpKind::I16x8UConvertI8x16High => {
                Simd256UnaryOpKind::I16x16UConvertI8x16
            }
            _ => unimplemented!(),
        }
    }

    #[inline]
    pub unsafe fn get_simd256_bin_op_kind(kind: Simd128BinopOpKind) -> Simd256BinopOpKind {
        match kind {
            Simd128BinopOpKind::I8x16Eq => Simd256BinopOpKind::I8x32Eq,
            Simd128BinopOpKind::I8x16Ne => Simd256BinopOpKind::I8x32Ne,
            Simd128BinopOpKind::I8x16GtS => Simd256BinopOpKind::I8x32GtS,
            Simd128BinopOpKind::I8x16GtU => Simd256BinopOpKind::I8x32GtU,
            Simd128BinopOpKind::I8x16GeS => Simd256BinopOpKind::I8x32GeS,
            Simd128BinopOpKind::I8x16GeU => Simd256BinopOpKind::I8x32GeU,
            Simd128BinopOpKind::I16x8Eq => Simd256BinopOpKind::I16x16Eq,
            Simd128BinopOpKind::I16x8Ne => Simd256BinopOpKind::I16x16Ne,
            Simd128BinopOpKind::I16x8GtS => Simd256BinopOpKind::I16x16GtS,
            Simd128BinopOpKind::I16x8GtU => Simd256BinopOpKind::I16x16GtU,
            Simd128BinopOpKind::I16x8GeS => Simd256BinopOpKind::I16x16GeS,
            Simd128BinopOpKind::I16x8GeU => Simd256BinopOpKind::I16x16GeU,
            Simd128BinopOpKind::I32x4Eq => Simd256BinopOpKind::I32x8Eq,
            Simd128BinopOpKind::I32x4Ne => Simd256BinopOpKind::I32x8Ne,
            Simd128BinopOpKind::I32x4GtS => Simd256BinopOpKind::I32x8GtS,
            Simd128BinopOpKind::I32x4GtU => Simd256BinopOpKind::I32x8GtU,
            Simd128BinopOpKind::I32x4GeS => Simd256BinopOpKind::I32x8GeS,
            Simd128BinopOpKind::I32x4GeU => Simd256BinopOpKind::I32x8GeU,
            Simd128BinopOpKind::F32x4Eq => Simd256BinopOpKind::F32x8Eq,
            Simd128BinopOpKind::F32x4Ne => Simd256BinopOpKind::F32x8Ne,
            Simd128BinopOpKind::F32x4Lt => Simd256BinopOpKind::F32x8Lt,
            Simd128BinopOpKind::F32x4Le => Simd256BinopOpKind::F32x8Le,
            Simd128BinopOpKind::F64x2Eq => Simd256BinopOpKind::F64x4Eq,
            Simd128BinopOpKind::F64x2Ne => Simd256BinopOpKind::F64x4Ne,
            Simd128BinopOpKind::F64x2Lt => Simd256BinopOpKind::F64x4Lt,
            Simd128BinopOpKind::F64x2Le => Simd256BinopOpKind::F64x4Le,
            Simd128BinopOpKind::S128And => Simd256BinopOpKind::S256And,
            Simd128BinopOpKind::S128AndNot => Simd256BinopOpKind::S256AndNot,
            Simd128BinopOpKind::S128Or => Simd256BinopOpKind::S256Or,
            Simd128BinopOpKind::S128Xor => Simd256BinopOpKind::S256Xor,
            Simd128BinopOpKind::I8x16SConvertI16x8 => Simd256BinopOpKind::I8x32SConvertI16x16,
            Simd128BinopOpKind::I8x16UConvertI16x8 => Simd256BinopOpKind::I8x32UConvertI16x16,
            Simd128BinopOpKind::I8x16Add => Simd256BinopOpKind::I8x32Add,
            Simd128BinopOpKind::I8x16AddSatS => Simd256BinopOpKind::I8x32AddSatS,
            Simd128BinopOpKind::I8x16AddSatU => Simd256BinopOpKind::I8x32AddSatU,
            Simd128BinopOpKind::I8x16Sub => Simd256BinopOpKind::I8x32Sub,
            Simd128BinopOpKind::I8x16SubSatS => Simd256BinopOpKind::I8x32SubSatS,
            Simd128BinopOpKind::I8x16SubSatU => Simd256BinopOpKind::I8x32SubSatU,
            Simd128BinopOpKind::I8x16MinS => Simd256BinopOpKind::I8x32MinS,
            Simd128BinopOpKind::I8x16MinU => Simd256BinopOpKind::I8x32MinU,
            Simd128BinopOpKind::I8x16MaxS => Simd256BinopOpKind::I8x32MaxS,
            Simd128BinopOpKind::I8x16MaxU => Simd256BinopOpKind::I8x32MaxU,
            Simd128BinopOpKind::I8x16RoundingAverageU => Simd256BinopOpKind::I8x32RoundingAverageU,
            Simd128BinopOpKind::I16x8SConvertI32x4 => Simd256BinopOpKind::I16x16SConvertI32x8,
            Simd128BinopOpKind::I16x8UConvertI32x4 => Simd256BinopOpKind::I16x16UConvertI32x8,
            Simd128BinopOpKind::I16x8Add => Simd256BinopOpKind::I16x16Add,
            Simd128BinopOpKind::I16x8AddSatS => Simd256BinopOpKind::I16x16AddSatS,
            Simd128BinopOpKind::I16x8AddSatU => Simd256BinopOpKind::I16x16AddSatU,
            Simd128BinopOpKind::I16x8Sub => Simd256BinopOpKind::I16x16Sub,
            Simd128BinopOpKind::I16x8SubSatS => Simd256BinopOpKind::I16x16SubSatS,
            Simd128BinopOpKind::I16x8SubSatU => Simd256BinopOpKind::I16x16SubSatU,
            Simd128BinopOpKind::I16x8Mul => Simd256BinopOpKind::I16x16Mul,
            Simd128BinopOpKind::I16x8MinS => Simd256BinopOpKind::I16x16MinS,
            Simd128BinopOpKind::I16x8MinU => Simd256BinopOpKind::I16x16MinU,
            Simd128BinopOpKind::I16x8MaxS => Simd256BinopOpKind::I16x16MaxS,
            Simd128BinopOpKind::I16x8MaxU => Simd256BinopOpKind::I16x16MaxU,
            Simd128BinopOpKind::I16x8RoundingAverageU => Simd256BinopOpKind::I16x16RoundingAverageU,
            Simd128BinopOpKind::I32x4Add => Simd256BinopOpKind::I32x8Add,
            Simd128BinopOpKind::I32x4Sub => Simd256BinopOpKind::I32x8Sub,
            Simd128BinopOpKind::I32x4Mul => Simd256BinopOpKind::I32x8Mul,
            Simd128BinopOpKind::I32x4MinS => Simd256BinopOpKind::I32x8MinS,
            Simd128BinopOpKind::I32x4MinU => Simd256BinopOpKind::I32x8MinU,
            Simd128BinopOpKind::I32x4MaxS => Simd256BinopOpKind::I32x8MaxS,
            Simd128BinopOpKind::I32x4MaxU => Simd256BinopOpKind::I32x8MaxU,
            Simd128BinopOpKind::I32x4DotI16x8S => Simd256BinopOpKind::I32x8DotI16x16S,
            Simd128BinopOpKind::I64x2Add => Simd256BinopOpKind::I64x4Add,
            Simd128BinopOpKind::I64x2Sub => Simd256BinopOpKind::I64x4Sub,
            Simd128BinopOpKind::I64x2Mul => Simd256BinopOpKind::I64x4Mul,
            Simd128BinopOpKind::I64x2Eq => Simd256BinopOpKind::I64x4Eq,
            Simd128BinopOpKind::I64x2Ne => Simd256BinopOpKind::I64x4Ne,
            Simd128BinopOpKind::I64x2GtS => Simd256BinopOpKind::I64x4GtS,
            Simd128BinopOpKind::I64x2GeS => Simd256BinopOpKind::I64x4GeS,
            Simd128BinopOpKind::F32x4Add => Simd256BinopOpKind::F32x8Add,
            Simd128BinopOpKind::F32x4Sub => Simd256BinopOpKind::F32x8Sub,
            Simd128BinopOpKind::F32x4Mul => Simd256BinopOpKind::F32x8Mul,
            Simd128BinopOpKind::F32x4Div => Simd256BinopOpKind::F32x8Div,
            Simd128BinopOpKind::F32x4Min => Simd256BinopOpKind::F32x8Min,
            Simd128BinopOpKind::F32x4Max => Simd256BinopOpKind::F32x8Max,
            Simd128BinopOpKind::F32x4Pmin => Simd256BinopOpKind::F32x8Pmin,
            Simd128BinopOpKind::F32x4Pmax => Simd256BinopOpKind::F32x8Pmax,
            Simd128BinopOpKind::F64x2Add => Simd256BinopOpKind::F64x4Add,
            Simd128BinopOpKind::F64x2Sub => Simd256BinopOpKind::F64x4Sub,
            Simd128BinopOpKind::F64x2Mul => Simd256BinopOpKind::F64x4Mul,
            Simd128BinopOpKind::F64x2Div => Simd256BinopOpKind::F64x4Div,
            Simd128BinopOpKind::F64x2Min => Simd256BinopOpKind::F64x4Min,
            Simd128BinopOpKind::F64x2Max => Simd256BinopOpKind::F64x4Max,
            Simd128BinopOpKind::F64x2Pmin => Simd256BinopOpKind::F64x4Pmin,
            Simd128BinopOpKind::F64x2Pmax => Simd256BinopOpKind::F64x4Pmax,
            Simd128BinopOpKind::F32x4RelaxedMin => Simd256BinopOpKind::F32x8RelaxedMin,
            Simd128BinopOpKind::F32x4RelaxedMax => Simd256BinopOpKind::F32x8RelaxedMax,
            Simd128BinopOpKind::F64x2RelaxedMin => Simd256BinopOpKind::F64x4RelaxedMin,
            Simd128BinopOpKind::F64x2RelaxedMax => Simd256BinopOpKind::F64x4RelaxedMax,
            Simd128BinopOpKind::I16x8DotI8x16I7x16S => Simd256BinopOpKind::I16x16DotI8x32I7x32S,
            Simd128BinopOpKind::I16x8ExtMulLowI8x16S | Simd128BinopOpKind::I16x8ExtMulHighI8x16S => {
                Simd256BinopOpKind::I16x16ExtMulI8x16S
            }
            Simd128BinopOpKind::I16x8ExtMulLowI8x16U | Simd128BinopOpKind::I16x8ExtMulHighI8x16U => {
                Simd256BinopOpKind::I16x16ExtMulI8x16U
            }
            Simd128BinopOpKind::I32x4ExtMulLowI16x8S | Simd128BinopOpKind::I32x4ExtMulHighI16x8S => {
                Simd256BinopOpKind::I32x8ExtMulI16x8S
            }
            Simd128BinopOpKind::I32x4ExtMulLowI16x8U | Simd128BinopOpKind::I32x4ExtMulHighI16x8U => {
                Simd256BinopOpKind::I32x8ExtMulI16x8U
            }
            Simd128BinopOpKind::I64x2ExtMulLowI32x4S | Simd128BinopOpKind::I64x2ExtMulHighI32x4S => {
                Simd256BinopOpKind::I64x4ExtMulI32x4S
            }
            Simd128BinopOpKind::I64x2ExtMulLowI32x4U | Simd128BinopOpKind::I64x2ExtMulHighI32x4U => {
                Simd256BinopOpKind::I64x4ExtMulI32x4U
            }
            _ => unimplemented!(),
        }
    }

    #[inline]
    pub unsafe fn get_simd256_shift_op_kind(kind: Simd128ShiftOpKind) -> Simd256ShiftOpKind {
        match kind {
            Simd128ShiftOpKind::I16x8Shl => Simd256ShiftOpKind::I16x16Shl,
            Simd128ShiftOpKind::I16x8ShrS => Simd256ShiftOpKind::I16x16ShrS,
            Simd128ShiftOpKind::I16x8ShrU => Simd256ShiftOpKind::I16x16ShrU,
            Simd128ShiftOpKind::I32x4Shl => Simd256ShiftOpKind::I32x8Shl,
            Simd128ShiftOpKind::I32x4ShrS => Simd256ShiftOpKind::I32x8ShrS,
            Simd128ShiftOpKind::I32x4ShrU => Simd256ShiftOpKind::I32x8ShrU,
            Simd128ShiftOpKind::I64x2Shl => Simd256ShiftOpKind::I64x4Shl,
            Simd128ShiftOpKind::I64x2ShrU => Simd256ShiftOpKind::I64x4ShrU,
            _ => unimplemented!(),
        }
    }

    #[inline]
    pub unsafe fn get_simd256_ternary_kind(simd128_kind: Simd128TernaryOpKind) -> Simd256TernaryOpKind {
        match simd128_kind {
            Simd128TernaryOpKind::S128Select => Simd256TernaryOpKind::S256Select,
            Simd128TernaryOpKind::F32x4Qfma => Simd256TernaryOpKind::F32x8Qfma,
            Simd128TernaryOpKind::F32x4Qfms => Simd256TernaryOpKind::F32x8Qfms,
            Simd128TernaryOpKind::F64x2Qfma => Simd256TernaryOpKind::F64x4Qfma,
            Simd128TernaryOpKind::F64x2Qfms => Simd256TernaryOpKind::F64x4Qfms,
            Simd128TernaryOpKind::I8x16RelaxedLaneSelect => Simd256TernaryOpKind::I8x32RelaxedLaneSelect,
            Simd128TernaryOpKind::I16x8RelaxedLaneSelect => Simd256TernaryOpKind::I16x16RelaxedLaneSelect,
            Simd128TernaryOpKind::I32x4RelaxedLaneSelect => Simd256TernaryOpKind::I32x8RelaxedLaneSelect,
            Simd128TernaryOpKind::I64x2RelaxedLaneSelect => Simd256TernaryOpKind::I64x4RelaxedLaneSelect,
            Simd128TernaryOpKind::I32x4DotI8x16I7x16AddS => Simd256TernaryOpKind::I32x8DotI8x32I7x32AddS,
            _ => unimplemented!(),
        }
    }

    #[inline]
    pub unsafe fn get256_load_transform_kind_from128(
        simd128_kind: Simd128LoadTransformOpTransformKind,
    ) -> Simd256LoadTransformOpTransformKind {
        match simd128_kind {
            Simd128LoadTransformOpTransformKind::_8x8S => Simd256LoadTransformOpTransformKind::_8x16S,
            Simd128LoadTransformOpTransformKind::_8x8U => Simd256LoadTransformOpTransformKind::_8x16U,
            Simd128LoadTransformOpTransformKind::_16x4S => Simd256LoadTransformOpTransformKind::_16x8S,
            Simd128LoadTransformOpTransformKind::_16x4U => Simd256LoadTransformOpTransformKind::_16x8U,
            Simd128LoadTransformOpTransformKind::_32x2S => Simd256LoadTransformOpTransformKind::_32x4S,
            Simd128LoadTransformOpTransformKind::_32x2U => Simd256LoadTransformOpTransformKind::_32x4U,
            Simd128LoadTransformOpTransformKind::_8Splat => Simd256LoadTransformOpTransformKind::_8Splat,
            Simd128LoadTransformOpTransformKind::_16Splat => Simd256LoadTransformOpTransformKind::_16Splat,
            Simd128LoadTransformOpTransformKind::_32Splat => Simd256LoadTransformOpTransformKind::_32Splat,
            Simd128LoadTransformOpTransformKind::_64Splat => Simd256LoadTransformOpTransformKind::_64Splat,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn get256_splat_op_kind_from128(kind: Simd128SplatOpKind) -> Simd256SplatOpKind {
        match kind {
            Simd128SplatOpKind::I8x16 => Simd256SplatOpKind::I8x32,
            Simd128SplatOpKind::I16x8 => Simd256SplatOpKind::I16x16,
            Simd128SplatOpKind::I32x4 => Simd256SplatOpKind::I32x8,
            Simd128SplatOpKind::I64x2 => Simd256SplatOpKind::I64x4,
            Simd128SplatOpKind::F16x8 => Simd256SplatOpKind::F16x16,
            Simd128SplatOpKind::F32x4 => Simd256SplatOpKind::F32x8,
            Simd128SplatOpKind::F64x2 => Simd256SplatOpKind::F64x4,
        }
    }
}

impl Construct<(), (), (), (), (), ()> for WasmRevecReducer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { WasmRevecReducer::construct(this) }
}

impl Destroy for WasmRevecReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmRevecReducer::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceInputGraphPhiClosure {
    pub this_: *mut WasmRevecReducer,
    pub pnode: *mut *mut PackNode,
}

impl ReduceInputGraphPhiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ind: OpIndex, block_id: i32, old_block_id: i32) -> OpIndex {
        WasmRevecAnalyzer::get_reduced_input((*(*this).this_).analyzer, *(*this).pnode, old_block_id as usize)
    }
}

impl Call_50 for ReduceInputGraphPhiClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, ind: OpIndex, block_id: i32, old_block_id: i32) -> OpIndex {
        ReduceInputGraphPhiClosure::call(this, ind, block_id, old_block_id)
    }
}

impl<Op: Copy, Continuation: Copy>
    ReduceInputGraphOperation<Op, Continuation, (), 0, (), (), (), (), (), (), (), (), ()> for WasmRevecReducer
where
    Continuation: New<EmitProjectionReducerWasmRevecReducer> + ReduceInputGraph<Op, (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, op: *const Op) -> OpIndex {
        WasmRevecReducer::reduce_input_graph_operation::<Op, Continuation>(this, ig_index, op)
    }
}

macro_rules! trace {
    ($a:expr) => {
        if (*crate::src::flags::flags::V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            crate::src::utils::utils::print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"StoreLoadInfo".as_ptr(), 173i32));
            crate::src::utils::utils::print_f($a, rt::va!());
        }
    };
}
pub(crate) use trace;

pub unsafe fn is_extension_op(op: *const Operation) -> bool {
    let unop = Operation::try_cast::<Simd128UnaryOp, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>(op);
    if !unop.is_null() {
        return is_in_range_simd128_unary_op_kind(
            (*unop).kind,
            Simd128UnaryOpKind::FirstExtensionOp,
            Simd128UnaryOpKind::LastExtensionOp,
        );
    } else {
        let binop = Operation::try_cast::<Simd128BinopOp, { OperationT::<Simd128BinopOp>::OPCODE as u8 }>(op);
        if !binop.is_null() {
            return is_in_range_simd128_binop_op_kind(
                (*binop).kind,
                Simd128BinopOpKind::FirstExtensionOp,
                Simd128BinopOpKind::LastExtensionOp,
            );
        }
    }
    false
}

pub unsafe fn get_simd_opcode_name(ret: *mut basic_string<i8>, op: *const Operation) {
    rt::object!(oss = basic_ostringstream::construct());
    print_str(oss as *mut basic_ostream, opcode_name((*op).opcode));
    if Operation::is::<{ OperationT::<Simd128BinopOp>::OPCODE as u8 }>(op)
        || Operation::is::<{ OperationT::<Simd128UnaryOp>::OPCODE as u8 }>(op)
        || Operation::is::<{ OperationT::<Simd128ShiftOp>::OPCODE as u8 }>(op)
        || Operation::is::<{ OperationT::<Simd128TestOp>::OPCODE as u8 }>(op)
        || Operation::is::<{ OperationT::<Simd128TernaryOp>::OPCODE as u8 }>(op)
    {
        Operation::print_options(op, oss as *mut basic_ostream);
    }
    basic_ostringstream::str(ret, oss);
}

/// Compares the {kind} of two ops with the same SIMD opcode.
pub unsafe fn is_supported_same_simd128_op_kind(op0: *const Operation, op1: *const Operation) -> bool {
    match (*op0).opcode {
        // Nodes with kinds to compare:
        Opcode::Simd128Unary => {
            (*Operation::cast_const::<Simd128UnaryOp>(op0)).kind == (*Operation::cast_const::<Simd128UnaryOp>(op1)).kind
        }
        Opcode::Simd128Binop => {
            (*Operation::cast_const::<Simd128BinopOp>(op0)).kind == (*Operation::cast_const::<Simd128BinopOp>(op1)).kind
        }
        Opcode::Simd128Shift => {
            (*Operation::cast_const::<Simd128ShiftOp>(op0)).kind == (*Operation::cast_const::<Simd128ShiftOp>(op1)).kind
        }
        Opcode::Simd128Ternary => {
            (*Operation::cast_const::<Simd128TernaryOp>(op0)).kind
                == (*Operation::cast_const::<Simd128TernaryOp>(op1)).kind
        }
        Opcode::Simd128Splat => {
            (*Operation::cast_const::<Simd128SplatOp>(op0)).kind == (*Operation::cast_const::<Simd128SplatOp>(op1)).kind
        }
        Opcode::Load => (*Operation::cast_const::<LoadOp>(op0)).kind.eq((*Operation::cast_const::<LoadOp>(op1)).kind),
        Opcode::Store => {
            (*Operation::cast_const::<StoreOp>(op0)).kind.eq((*Operation::cast_const::<StoreOp>(op1)).kind)
        }
        // Force-pack only, ignore the lane kind.
        Opcode::Simd128LaneMemory => (*Operation::cast_const::<Simd128LaneMemoryOp>(op0))
            .kind
            .eq((*Operation::cast_const::<Simd128LaneMemoryOp>(op1)).kind),
        Opcode::Simd128Shuffle => {
            (*Operation::cast_const::<Simd128ShuffleOp>(op0)).kind
                == (*Operation::cast_const::<Simd128ShuffleOp>(op1)).kind
        }
        Opcode::Simd128LoadTransform => {
            // Support force-packing, check the transform_kind later.
            (*Operation::cast_const::<Simd128LoadTransformOp>(op0))
                .load_kind
                .eq((*Operation::cast_const::<Simd128LoadTransformOp>(op1)).load_kind)
        }
        // Support force-packing, check the lane kind later.
        // Nodes without kinds.
        Opcode::Simd128ReplaceLane | Opcode::Simd128Constant | Opcode::Phi => true,
        _ => {
            // simd128_test and simd128_extract_lane don't have Simd128 output.
            // Simd128Reduce and Simd128MoveLane are generated by machine optimizer.
            // They don't expect to occur here. Others (global_get, Parameter,
            // DidntThrow, Projection, struct_get, array_get, etc.) are not supported.
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"IsSupportedSameSimd128OpKind".as_ptr(), 79i32));
                {
                    rt::temp!(t, basic_string<i8>);
                    print_f(
                        c"Unsupported operation: %s\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str({
                            get_simd_opcode_name(t.p(), op0);
                            t.live()
                        })),
                    );
                }
            }
            false
        }
    }
}

pub unsafe fn is_compatible_op_and_kind(op0: *const Operation, op1: *const Operation) -> bool {
    if (*op0).opcode != (*op1).opcode {
        return false;
    }
    // For extension ops, allow differing kinds (low/high)
    if is_extension_op(op0) && is_extension_op(op1) {
        return true;
    }
    is_supported_same_simd128_op_kind(op0, op1)
}

/// Returns true if {op} is a SIMD128 operation, i.e. it produces a SIMD128
/// value or stores one. Used to compute the denominator for the SIMD256
/// conversion percentage.
pub unsafe fn is_simd128_operation(op: *const Operation) -> bool {
    let range = Operation::outputs_rep(op);
    for rep in rt::values(range.begin(), range.end()) {
        if representations::eq(rep.base, RegisterRepresentation::simd128().base) {
            return true;
        }
    }
    let store_op = Operation::try_cast::<StoreOp, { OperationT::<StoreOp>::OPCODE as u8 }>(op);
    if !store_op.is_null() {
        return eq_memory_representation((*store_op).stored_rep, MemoryRepresentation::simd128());
    }
    // Store-lane has no output and is not a StoreOp, but is a SIMD128 operation.
    Operation::is::<{ OperationT::<Simd128LaneMemoryOp>::OPCODE as u8 }>(op)
}

/// Save the result of a uint64_t subtraction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetDiff {
    /// abs(a-b)
    pub abs_diff: usize,
    /// sign(a-b)
    pub negative: bool,
}

impl OffsetDiff {
    #[inline]
    pub unsafe fn new(offset1: usize, offset2: usize) -> Self {
        let mut this = Self { abs_diff: 0, negative: false };
        if offset1 >= offset2 {
            this.abs_diff = offset1.wrapping_sub(offset2);
            this.negative = false;
        } else {
            this.abs_diff = offset2.wrapping_sub(offset1);
            this.negative = true;
        }
        this
    }

    #[inline]
    pub unsafe fn eq(self, other: isize) -> bool {
        self.negative == (other < 0) && self.abs_diff == abs(other) as usize
    }
}

/// This class is the wrapper for StoreOp/LoadOp, which is helpful for
/// calculating the relative offset between two StoreOp/LoadOp.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreLoadInfo<Op> {
    pub op: *const Op,
    pub base: *const Operation,
    pub index: *const Operation,
    pub offset: usize,
    pub indexc: usize,
}

impl StoreLoadInfo<LoadOp> {
    #[inline]
    pub unsafe fn new(graph: *const Graph, op: *const LoadOp) -> Self {
        let mut this = Self {
            op,
            base: std::ptr::null::<Operation>(),
            index: std::ptr::null::<Operation>(),
            offset: (*op).offset as usize,
            indexc: 0,
        };
        this.base = Graph::get(graph, LoadOp::base(op));
        if !LoadOp::index(op).has_value() {
            Self::set_invalid(&raw mut this);
            return this;
        }
        this.index = Graph::get(graph, LoadOp::index(op).value());
        // Explicit bounds check is introduced in WasmGraphBuilder, the type of
        // bounds-checked index is uintptr_t, index is converted to uintptr_t for
        // memory32.
        // Try to match memory32 with constant index: change_uint32_to_uint_ptr(const).
        let change_op = Operation::try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(this.index);
        if !change_op.is_null() {
            if !matches!((*change_op).kind, ChangeOpKind::ZeroExtend) {
                trace!(c"ChangeOp kind not supported for revectorization\n".as_ptr());
                Self::set_invalid(&raw mut this);
                return this;
            }
            this.index = Graph::get(
                graph,
                ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(change_op).base,
            );
            // If index is constant, fold it into offset.
            let const_op = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(this.index);
            if !const_op.is_null() {
                // Exceed uint32 limits.
                if this.offset > u32::MAX.wrapping_sub(ConstantOp::word32(const_op)) as usize {
                    Self::set_invalid(&raw mut this);
                    return this;
                }
                this.indexc = ConstantOp::word32(const_op) as usize;
                this.index = std::ptr::null::<Operation>();
            }
            // Try to match memory64 with constant index.
        } else {
            let const_op = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(this.index);
            if !const_op.is_null() {
                // Exceed uint64 limits.
                if this.offset > usize::MAX.wrapping_sub(ConstantOp::word64(const_op)) {
                    Self::set_invalid(&raw mut this);
                    return this;
                }
                this.indexc = ConstantOp::word64(const_op);
                this.index = std::ptr::null::<Operation>();
            }
        }
        this
    }

    #[inline]
    pub unsafe fn sub(this: *const Self, rhs: *const Self) -> optional<OffsetDiff> {
        if (*this).base != (*rhs).base {
            let load_lhs = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>((*this).base);
            let load_rhs = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>((*rhs).base);
            // We consider two immutable base loads equivalent if they load the same
            // offset from the same base. This in particular matches the load of the
            // memory0 start pointer from the WasmTrustedInstanceData.
            if load_lhs.is_null()
                || load_rhs.is_null()
                || !(*load_lhs).kind.is_immutable()
                || !OperationT::<LoadOp>::eq::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(
                    load_lhs as *const OperationT<LoadOp>,
                    load_rhs as *const OperationT<LoadOp>,
                )
            {
                return optional::new();
            }
        }
        if (*this).index != (*rhs).index {
            return optional::new();
        }
        // Normally consecutive loads and stores will share or have identical
        // constant index. It's rare we need to fold the constant index into offset
        // to calculate the diff. To support it, we need to update the offsets when
        // reduce loads or stores as we cannot quaranteer the lower 128-bit access
        // will always be reduced firstly. We can consider this when it's really
        // necessary.
        if (*this).index.is_null() && (*this).indexc != (*rhs).indexc {
            return optional::new();
        }
        optional::from_v(OffsetDiff::new((*this).offset, (*rhs).offset))
    }
}

impl StoreLoadInfo<Simd128LoadTransformOp> {
    #[inline]
    pub unsafe fn new(graph: *const Graph, op: *const Simd128LoadTransformOp) -> Self {
        let mut this = Self {
            op,
            base: std::ptr::null::<Operation>(),
            index: std::ptr::null::<Operation>(),
            offset: (*op).offset as usize,
            indexc: 0,
        };
        this.base = Graph::get(graph, Simd128LoadTransformOp::base(op).base);
        let add_op = Operation::try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(this.base);
        if add_op.is_null()
            || !matches!((*add_op).kind, WordBinopOpKind::Add)
            || ne((*add_op).rep.base.base, WordRepresentation::word64().base.base)
        {
            Self::set_invalid(&raw mut this);
            return this;
        }
        this.base = Graph::get(graph, WordBinopOp::left(add_op).base);
        let const_op = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(Graph::get(
            graph,
            WordBinopOp::right(add_op).base,
        ));
        if const_op.is_null() {
            Self::set_invalid(&raw mut this);
            return this;
        }
        this.offset = ConstantOp::word64(const_op);
        this.index = Graph::get(graph, Simd128LoadTransformOp::index(op).base);
        // Explicit bounds check is introduced in WasmGraphBuilder, the type of
        // bounds-checked index is uintptr_t, index is converted to uintptr_t for
        // memory32.
        // Try to match memory32 with constant index: change_uint32_to_uint_ptr(const).
        let change_op = Operation::try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(this.index);
        if !change_op.is_null() {
            if !matches!((*change_op).kind, ChangeOpKind::ZeroExtend) {
                trace!(c"ChangeOp kind not supported for revectorization\n".as_ptr());
                Self::set_invalid(&raw mut this);
                return this;
            }
            this.index = Graph::get(
                graph,
                ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(change_op).base,
            );
            // If index is constant, fold it into offset.
            let const_op = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(this.index);
            if !const_op.is_null() {
                // Exceed uint32 limits.
                if this.offset > u32::MAX.wrapping_sub(ConstantOp::word32(const_op)) as usize {
                    Self::set_invalid(&raw mut this);
                    return this;
                }
                this.indexc = ConstantOp::word32(const_op) as usize;
                this.index = std::ptr::null::<Operation>();
            }
            // Try to match memory64 with constant index.
        } else {
            let const_op = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(this.index);
            if !const_op.is_null() {
                // Exceed uint64 limits.
                if this.offset > usize::MAX.wrapping_sub(ConstantOp::word64(const_op)) {
                    Self::set_invalid(&raw mut this);
                    return this;
                }
                this.indexc = ConstantOp::word64(const_op);
                this.index = std::ptr::null::<Operation>();
            }
        }
        this
    }

    #[inline]
    pub unsafe fn sub(this: *const Self, rhs: *const Self) -> optional<OffsetDiff> {
        if (*this).base != (*rhs).base {
            let load_lhs = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>((*this).base);
            let load_rhs = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>((*rhs).base);
            // We consider two immutable base loads equivalent if they load the same
            // offset from the same base. This in particular matches the load of the
            // memory0 start pointer from the WasmTrustedInstanceData.
            if load_lhs.is_null()
                || load_rhs.is_null()
                || !(*load_lhs).kind.is_immutable()
                || !OperationT::<LoadOp>::eq::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(
                    load_lhs as *const OperationT<LoadOp>,
                    load_rhs as *const OperationT<LoadOp>,
                )
            {
                return optional::new();
            }
        }
        if (*this).index != (*rhs).index {
            return optional::new();
        }
        // Normally consecutive loads and stores will share or have identical
        // constant index. It's rare we need to fold the constant index into offset
        // to calculate the diff. To support it, we need to update the offsets when
        // reduce loads or stores as we cannot quaranteer the lower 128-bit access
        // will always be reduced firstly. We can consider this when it's really
        // necessary.
        if (*this).index.is_null() && (*this).indexc != (*rhs).indexc {
            return optional::new();
        }
        if (*(*this).op).transform_kind != (*(*rhs).op).transform_kind {
            return optional::new();
        }
        optional::from_v(OffsetDiff::new((*this).offset, (*rhs).offset))
    }
}

impl StoreLoadInfo<StoreOp> {
    #[inline]
    pub unsafe fn new(graph: *const Graph, op: *const StoreOp) -> Self {
        let mut this = Self {
            op,
            base: std::ptr::null::<Operation>(),
            index: std::ptr::null::<Operation>(),
            offset: (*op).offset as usize,
            indexc: 0,
        };
        this.base = Graph::get(graph, StoreOp::base(op));
        if !StoreOp::index(op).has_value() {
            Self::set_invalid(&raw mut this);
            return this;
        }
        this.index = Graph::get(graph, StoreOp::index(op).value());
        // Explicit bounds check is introduced in WasmGraphBuilder, the type of
        // bounds-checked index is uintptr_t, index is converted to uintptr_t for
        // memory32.
        // Try to match memory32 with constant index: change_uint32_to_uint_ptr(const).
        let change_op = Operation::try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(this.index);
        if !change_op.is_null() {
            if !matches!((*change_op).kind, ChangeOpKind::ZeroExtend) {
                trace!(c"ChangeOp kind not supported for revectorization\n".as_ptr());
                Self::set_invalid(&raw mut this);
                return this;
            }
            this.index = Graph::get(
                graph,
                ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(change_op).base,
            );
            // If index is constant, fold it into offset.
            let const_op = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(this.index);
            if !const_op.is_null() {
                // Exceed uint32 limits.
                if this.offset > u32::MAX.wrapping_sub(ConstantOp::word32(const_op)) as usize {
                    Self::set_invalid(&raw mut this);
                    return this;
                }
                this.indexc = ConstantOp::word32(const_op) as usize;
                this.index = std::ptr::null::<Operation>();
            }
            // Try to match memory64 with constant index.
        } else {
            let const_op = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(this.index);
            if !const_op.is_null() {
                // Exceed uint64 limits.
                if this.offset > usize::MAX.wrapping_sub(ConstantOp::word64(const_op)) {
                    Self::set_invalid(&raw mut this);
                    return this;
                }
                this.indexc = ConstantOp::word64(const_op);
                this.index = std::ptr::null::<Operation>();
            }
        }
        this
    }

    #[inline]
    pub unsafe fn sub(this: *const Self, rhs: *const Self) -> optional<OffsetDiff> {
        if (*this).base != (*rhs).base {
            let load_lhs = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>((*this).base);
            let load_rhs = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>((*rhs).base);
            // We consider two immutable base loads equivalent if they load the same
            // offset from the same base. This in particular matches the load of the
            // memory0 start pointer from the WasmTrustedInstanceData.
            if load_lhs.is_null()
                || load_rhs.is_null()
                || !(*load_lhs).kind.is_immutable()
                || !OperationT::<LoadOp>::eq::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(
                    load_lhs as *const OperationT<LoadOp>,
                    load_rhs as *const OperationT<LoadOp>,
                )
            {
                return optional::new();
            }
        }
        if (*this).index != (*rhs).index {
            return optional::new();
        }
        // Normally consecutive loads and stores will share or have identical
        // constant index. It's rare we need to fold the constant index into offset
        // to calculate the diff. To support it, we need to update the offsets when
        // reduce loads or stores as we cannot quaranteer the lower 128-bit access
        // will always be reduced firstly. We can consider this when it's really
        // necessary.
        if (*this).index.is_null() && (*this).indexc != (*rhs).indexc {
            return optional::new();
        }
        // TODO(v8:12716) If one store has a full write barrier and the other has
        // no write barrier, consider combining them with a full write barrier.
        if (*(*this).op).write_barrier != (*(*rhs).op).write_barrier {
            return optional::new();
        }
        optional::from_v(OffsetDiff::new((*this).offset, (*rhs).offset))
    }

    #[inline]
    pub unsafe fn op(this: *const Self) -> *const StoreOp { (*this).op }

    /// Comparison for ordering in StoreInfoSet. Must match operator-()
    /// compatibility check to ensure only compatible stores are grouped. ZoneSet
    /// discards entries that compare equal (neither < the other per strict weak
    /// ordering), so all distinguishing fields must be compared. E.g., without
    /// indexc comparison, stores with offset=0,indexc=0 and offset=0,indexc=64
    /// would compare equal and the second would be discarded from the set.
    #[inline]
    pub unsafe fn lt(this: *const Self, other: *const Self) -> bool {
        if (*this).base != (*other).base {
            let load_lhs = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>((*this).base);
            let load_rhs = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>((*other).base);
            let lhs_imm_load = !load_lhs.is_null() && (*load_lhs).kind.is_immutable();
            let rhs_imm_load = !load_rhs.is_null() && (*load_rhs).kind.is_immutable();
            if lhs_imm_load && rhs_imm_load {
                if !OperationT::<LoadOp>::eq::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(
                    load_lhs as *const OperationT<LoadOp>,
                    load_rhs as *const OperationT<LoadOp>,
                ) {
                    return LoadOp::lt(load_lhs, load_rhs);
                }
            } else if lhs_imm_load != rhs_imm_load {
                return !lhs_imm_load;
            } else {
                return (*this).base < (*other).base;
            }
        }
        if (*this).index != (*other).index {
            return (*this).index < (*other).index;
        }
        if (*this).indexc != (*other).indexc {
            return (*this).indexc < (*other).indexc;
        }
        (*this).offset < (*other).offset
    }
}

impl<Op: Copy> StoreLoadInfo<Op> {
    #[inline]
    pub unsafe fn is_valid(this: *const Self) -> bool { !(*this).op.is_null() }

    #[inline]
    pub unsafe fn set_invalid(this: *mut Self) { (*this).op = std::ptr::null::<Op>(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreInfoCompare {
    pub _empty: u8,
}

impl StoreInfoCompare {
    #[inline]
    pub unsafe fn call(self, lhs: *const StoreLoadInfo<StoreOp>, rhs: *const StoreLoadInfo<StoreOp>) -> bool {
        StoreLoadInfo::<StoreOp>::lt(lhs, rhs)
    }
}

impl PackNode {
    pub unsafe fn print(this: *const Self, graph: *mut Graph) {
        let op = Graph::get_mut(graph, (*this).nodes.index(0));
        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Print".as_ptr(), 296i32));
            {
                rt::temp!(t, basic_string<i8>);
                print_f(
                    c"%s(#%d, #%d)\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str({
                            get_simd_opcode_name(t.p(), op);
                            t.live()
                        }),
                        (*this).nodes.index(0).id(),
                        (*this).nodes.index(1).id()
                    ),
                );
            }
        }
    }
}

impl SLPTree {
    pub unsafe fn get_pack_node(this: *mut Self, node: OpIndex) -> *mut PackNode {
        let it = UnorderedMapPackNodePtr::find_op_index(&raw mut (*this).node_to_packnode.base, &raw const node);
        if !eq::<OpIndex, *mut PackNode>(it, UnorderedMapPackNodePtr::end(&raw mut (*this).node_to_packnode.base)) {
            return (*it.arrow()).second;
        }
        WasmRevecAnalyzer::get_pack_node((*this).analyzer, node)
    }

    pub unsafe fn get_intersect_pack_nodes(this: *mut Self, node: OpIndex) -> *mut ZoneVector<*mut PackNode> {
        let it =
            UnorderedMapPackNodePtrZoneVector::find(&raw mut (*this).node_to_intersect_packnodes.base, &raw const node);
        if !eq::<OpIndex, ZoneVector<*mut PackNode>>(
            it,
            UnorderedMapPackNodePtrZoneVector::end(&raw mut (*this).node_to_intersect_packnodes.base),
        ) {
            return &raw mut (*it.arrow()).second;
        }
        WasmRevecAnalyzer::get_intersect_pack_nodes((*this).analyzer, node)
    }
}

pub unsafe fn for_each<FunctionType: Copy>(callback: FunctionType, node_map: *const ZoneUnorderedMapPackNodePtr)
where
    FunctionType: Call,
{
    rt::scoped!(FlatHashSetPackNode, visited = FlatHashSetPackNode::new());
    let mut begin = UnorderedMapPackNodePtr::begin_const(node_map as *const UnorderedMapPackNodePtr);
    let end = UnorderedMapPackNodePtr::end_const(node_map as *const UnorderedMapPackNodePtr);
    while !eq_hash_const_iterator::<OpIndex, *mut PackNode>(begin, end) {
        'next: {
            let entry = begin.deref();
            let pnode = (*entry).second as *const PackNode;
            if pnode.is_null()
                || raw_hash_set::<FlatHashSetPolicy<*const PackNode>>::contains::<
                    *const PackNode,
                    *const PackNode,
                    (),
                    (),
                    HashEqHash<*const PackNode>,
                >(&raw const visited.base, &raw const pnode)
            {
                break 'next;
            }
            raw_hash_set::<FlatHashSetPolicy<*const PackNode>>::insert_2(&raw mut visited.base, pnode);
            <FunctionType as Call>::call(&raw const callback, pnode);
        }
        __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodePackNode>>::inc(&raw mut begin);
    }
}

pub unsafe fn for_each_2<FunctionType: Copy>(
    callback: FunctionType,
    node_map: *const ZoneUnorderedMapPackNodePtrZoneVector,
) where
    FunctionType: Call_2,
{
    rt::scoped!(FlatHashSetPackNode, visited = FlatHashSetPackNode::new());
    let mut begin =
        UnorderedMapPackNodePtrZoneVector::begin_const(node_map as *const UnorderedMapPackNodePtrZoneVector);
    let end = UnorderedMapPackNodePtrZoneVector::end_const(node_map as *const UnorderedMapPackNodePtrZoneVector);
    while !eq_hash_const_iterator::<OpIndex, ZoneVector<*mut PackNode>>(begin, end) {
        let entry = begin.deref();
        for at_2 in rt::each(
            ZoneVector::<*mut PackNode>::begin_const(&raw const (*entry).second),
            ZoneVector::<*mut PackNode>::end_const(&raw const (*entry).second),
        ) {
            let pnode = *at_2 as *const PackNode;
            if raw_hash_set::<FlatHashSetPolicy<*const PackNode>>::contains::<
                *const PackNode,
                *const PackNode,
                (),
                (),
                HashEqHash<*const PackNode>,
            >(&raw const visited.base, &raw const pnode)
            {
                continue;
            }
            raw_hash_set::<FlatHashSetPolicy<*const PackNode>>::insert_2(&raw mut visited.base, pnode);
            <FunctionType as Call_2>::call(&raw const callback, pnode);
        }
        __hash_map_const_iterator::<HashConstIteratorOpIndexHashValueTypeHashNodePtr>::inc(&raw mut begin);
    }
}

impl SLPTree {
    pub unsafe fn print(this: *mut Self, info: *const i8) {
        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Print".as_ptr(), 348i32));
            print_f(
                c"%s, %zu Packed node:\n".as_ptr(),
                rt::va!(info, UnorderedMapPackNodePtr::size(&raw const (*this).node_to_packnode.base)),
            );
        }
        if !(*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            return;
        }
        for_each::<SLPTreePrintClosure>(SLPTreePrintClosure { this_: this }, &raw const (*this).node_to_packnode);
        for_each_2::<SLPTreePrintClosure_2>(
            SLPTreePrintClosure_2 { this_: this },
            &raw const (*this).node_to_intersect_packnodes,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SLPTreePrintClosure {
    pub this_: *mut SLPTree,
}

impl SLPTreePrintClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, pnode: *const PackNode) { PackNode::print(pnode, (*(*this).this_).graph); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SLPTreePrintClosure_2 {
    pub this_: *mut SLPTree,
}

impl SLPTreePrintClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, pnode: *const PackNode) { PackNode::print(pnode, (*(*this).this_).graph); }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, pnode: *const PackNode);
}

impl Call for SLPTreePrintClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, pnode: *const PackNode) { SLPTreePrintClosure::call(this, pnode) }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, pnode: *const PackNode);
}

impl Call_2 for SLPTreePrintClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, pnode: *const PackNode) { SLPTreePrintClosure_2::call(this, pnode) }
}

impl SLPTree {
    pub unsafe fn has_reorder_input(this: *mut Self, node_group: *const NodeGroup) -> bool {
        UnorderedSetOpIndexOpIndexZoneAllocator::contains(
            &raw const (*this).reorder_inputs.base,
            &(*node_group).index(0),
        ) || UnorderedSetOpIndexOpIndexZoneAllocator::contains(
            &raw const (*this).reorder_inputs.base,
            &(*node_group).index(1),
        ) || WasmRevecAnalyzer::has_reorder_input((*this).analyzer, (*node_group).index(0))
            || WasmRevecAnalyzer::has_reorder_input((*this).analyzer, (*node_group).index(1))
    }

    /// Check if the nodes in the node_group depend on the result of each other.
    pub unsafe fn has_input_dependencies(this: *mut Self, node_group: *const NodeGroup) -> bool {
        // When reducing force-packing nodes, some of the inputs need to be reduced
        // earlier. It's possible that these inputs are force-packing nodes themselves
        // which breaks the assumption that nodes with smaller index in ForcePackNode
        // will be visited earlier. Since this pattern is rare in real-life, we will
        // not allow the reordering inputs to be force-packed.
        if Self::has_reorder_input(this, node_group) {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"HasInputDependencies".as_ptr(), 374i32));
                print_f(c"NodeGroup has force-pack inputs.\n".as_ptr(), rt::va!());
            }
            return true;
        }
        if (*node_group).index(0).eq((*node_group).index(1)) {
            return false;
        }
        let start: OpIndex;
        let end: OpIndex;
        if (*node_group).index(0).lt((*node_group).index(1)) {
            start = (*node_group).index(0);
            end = (*node_group).index(1);
        } else {
            start = (*node_group).index(1);
            end = (*node_group).index(0);
        }
        // Do BFS from the end node and see if there is a path to the start node.
        // Use a shared deque, as queue is an adaptor and does not support a clear()
        // function.
        let to_visit = WasmRevecAnalyzer::get_shared_op_index_deque((*this).analyzer);
        let inputs_set = WasmRevecAnalyzer::get_shared_op_index_set((*this).analyzer);
        DequeRecyclingZoneAllocator::<OpIndex>::push_back::<128>(
            to_visit as *mut DequeRecyclingZoneAllocator<OpIndex>,
            &raw const end,
        );
        let mut result = false;
        while !DequeRecyclingZoneAllocator::<OpIndex>::empty(to_visit as *const DequeRecyclingZoneAllocator<OpIndex>) {
            let to_visit_node = *DequeRecyclingZoneAllocator::<OpIndex>::front::<128>(
                to_visit as *mut DequeRecyclingZoneAllocator<OpIndex>,
            );
            let op = Graph::get_mut((*this).graph, to_visit_node);
            DequeRecyclingZoneAllocator::<OpIndex>::pop_front::<128>(
                to_visit as *mut DequeRecyclingZoneAllocator<OpIndex>,
            );
            let range = Operation::inputs(op);
            for input in rt::values(range.begin(), range.end()) {
                if input.eq(start) {
                    result = true;
                    break;
                } else if input.gt(start) {
                    if !UnorderedSetOpIndexOpIndexZoneAllocator::insert_x(
                        inputs_set as *mut UnorderedSetOpIndexOpIndexZoneAllocator,
                        &raw const input,
                    )
                    .second
                    {
                        continue;
                    }
                    // Check whether the input is already a force-packing node.
                    let pnode = Self::get_pack_node(this, input);
                    if (!pnode.is_null() && PackNode::is_force_pack_node(pnode))
                        || !Self::get_intersect_pack_nodes(this, input).is_null()
                    {
                        result = true;
                        break;
                    }
                    // Check side effect from input to start node.
                    if !Self::is_side_effect_free_range(this, start, input) {
                        result = true;
                        break;
                    }
                    // We should ensure that there is no back edge.
                    DequeRecyclingZoneAllocator::<OpIndex>::push_back::<128>(
                        to_visit as *mut DequeRecyclingZoneAllocator<OpIndex>,
                        &raw const input,
                    );
                }
            }
            if result {
                break;
            }
        }
        if result {
            DequeRecyclingZoneAllocator::<OpIndex>::clear::<128, 128>(
                to_visit as *mut DequeRecyclingZoneAllocator<OpIndex>,
            );
        } else {
            UnorderedSetOpIndexOpIndexZoneAllocator::merge(
                &raw mut (*this).reorder_inputs.base,
                inputs_set as *mut UnorderedSetOpIndexOpIndexZoneAllocator,
            );
        }
        UnorderedSetOpIndexOpIndexZoneAllocator::clear(inputs_set as *mut UnorderedSetOpIndexOpIndexZoneAllocator);
        result
    }

    /// Baseline: create a new PackNode, and return.
    pub unsafe fn new_pack_node(this: *mut Self, node_group: *const NodeGroup) -> *mut PackNode {
        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"NewPackNode".as_ptr(), 444i32));
            {
                rt::temp!(t, basic_string<i8>);
                print_f(
                    c"PackNode %s(#%d, #%d)\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str({
                            get_simd_opcode_name(t.p(), Graph::get_mut((*this).graph, (*node_group).index(0)));
                            t.live()
                        }),
                        (*node_group).index(0).id(),
                        (*node_group).index(1).id()
                    ),
                );
            }
        }
        let pnode = Zone::make::<PackNode>(
            (*this).phase_zone,
            PackNode::new((*this).phase_zone, *node_group, PackNodeNodeType::Default),
        );
        for node in rt::values(NodeGroup::begin(node_group), NodeGroup::end(node_group)) {
            *UnorderedMapPackNodePtr::index(&raw mut (*this).node_to_packnode.base, &raw const node) = pnode;
        }
        pnode
    }

    pub unsafe fn new_force_pack_node(
        this: *mut Self,
        node_group: *const NodeGroup,
        type_: ForcePackType,
        recursion_depth: u32,
    ) -> *mut ForcePackNode {
        // Currently we only support force packing two nodes.
        if recursion_depth < 1 {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"NewForcePackNode".as_ptr(), 461i32));
                {
                    rt::temp!(t, basic_string<i8>);
                    print_f(
                        c"Do not force pack at root #%d:%s\n".as_ptr(),
                        rt::va!(
                            (*node_group).index(0).id(),
                            <basic_string<i8>>::c_str({
                                get_simd_opcode_name(t.p(), Graph::get_mut((*this).graph, (*node_group).index(0)));
                                t.live()
                            })
                        ),
                    );
                }
            }
            return std::ptr::null_mut::<ForcePackNode>();
        }
        // We should guarantee that the one node in the NodeGroup does not rely on the
        // result of the other. Because it is costly to force pack such candidates.
        // For example, we have four nodes {A, B, C, D} which are connected by input
        // edges: A <-- B <-- C <-- D. If {B} and {D} are already packed into a
        // PackNode and we want to force pack {A} and {C}, we need to duplicate {B}
        // and the result will be {A, B, C}, {B, D}. This increases the cost of
        // ForcePack so currently we do not support it.
        if Self::has_input_dependencies(this, node_group) {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"NewForcePackNode".as_ptr(), 475i32));
                {
                    rt::temp!(t, basic_string<i8>);
                    print_f(
                        c"ForcePackNode %s(#%d, #%d) failed due to input dependencies.\n".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::c_str({
                                get_simd_opcode_name(t.p(), Graph::get_mut((*this).graph, (*node_group).index(0)));
                                t.live()
                            }),
                            (*node_group).index(0).id(),
                            (*node_group).index(1).id()
                        ),
                    );
                }
            }
            return std::ptr::null_mut::<ForcePackNode>();
        }
        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"NewForcePackNode".as_ptr(), 481i32));
            {
                rt::temp!(t, basic_string<i8>);
                print_f(
                    c"ForcePackNode %s(#%d, #%d)\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str({
                            get_simd_opcode_name(t.p(), Graph::get_mut((*this).graph, (*node_group).index(0)));
                            t.live()
                        }),
                        (*node_group).index(0).id(),
                        (*node_group).index(1).id()
                    ),
                );
            }
        }
        let pnode =
            Zone::make::<ForcePackNode>((*this).phase_zone, ForcePackNode::new((*this).phase_zone, *node_group, type_));
        for node in rt::values(NodeGroup::begin(node_group), NodeGroup::end(node_group)) {
            *UnorderedMapPackNodePtr::index(&raw mut (*this).node_to_packnode.base, &raw const node) =
                pnode as *mut PackNode;
        }
        pnode
    }

    pub unsafe fn new_bundle_pack_node(
        this: *mut Self,
        node_group: *const NodeGroup,
        base: OpIndex,
        offset: i8,
        lane_size: u8,
        is_sign_extract: bool,
        is_sign_convert: bool,
    ) -> *mut BundlePackNode {
        let op = Graph::get_mut((*this).graph, (*node_group).index(0));
        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"NewBundlePackNode".as_ptr(), 498i32));
            {
                rt::temp!(t, basic_string<i8>);
                print_f(
                    c"PackNode %s(#%d:, #%d)\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str({
                            get_simd_opcode_name(t.p(), op);
                            t.live()
                        }),
                        (*node_group).index(0).id(),
                        (*node_group).index(1).id()
                    ),
                );
            }
        }
        let pnode = Zone::make::<BundlePackNode>(
            (*this).phase_zone,
            BundlePackNode::new(
                (*this).phase_zone,
                *node_group,
                base,
                offset,
                lane_size,
                is_sign_extract,
                is_sign_convert,
            ),
        );
        for node in rt::values(NodeGroup::begin(node_group), NodeGroup::end(node_group)) {
            *UnorderedMapPackNodePtr::index(&raw mut (*this).node_to_packnode.base, &raw const node) =
                pnode as *mut PackNode;
        }
        pnode
    }

    /// Baseline: create a new IntersectPackNode that contains nodes existing in
    /// another PackNode, and return.
    pub unsafe fn new_intersect_pack_node(this: *mut Self, node_group: *const NodeGroup) -> *mut PackNode {
        // Similar to ForcePackNode, dependent inputs are not supported.
        if Self::has_input_dependencies(this, node_group) {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"NewIntersectPackNode".as_ptr(), 513i32));
                {
                    rt::temp!(t, basic_string<i8>);
                    print_f(
                        c"IntersectPackNode %s(#%d, #%d) failed due to input dependencies.\n".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::c_str({
                                get_simd_opcode_name(t.p(), Graph::get_mut((*this).graph, (*node_group).index(0)));
                                t.live()
                            }),
                            (*node_group).index(0).id(),
                            (*node_group).index(1).id()
                        ),
                    );
                }
            }
            return std::ptr::null_mut::<PackNode>();
        }
        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"NewIntersectPackNode".as_ptr(), 519i32));
            {
                rt::temp!(t, basic_string<i8>);
                print_f(
                    c"IntersectPackNode %s(#%d, #%d)\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str({
                            get_simd_opcode_name(t.p(), Graph::get_mut((*this).graph, (*node_group).index(0)));
                            t.live()
                        }),
                        (*node_group).index(0).id(),
                        (*node_group).index(1).id()
                    ),
                );
            }
        }
        let intersect_pnode = Zone::make::<PackNode>(
            (*this).phase_zone,
            PackNode::new((*this).phase_zone, *node_group, PackNodeNodeType::IntersectPackNode),
        );
        let mut i: usize = 0;
        while i < (*node_group).size() {
            'next: {
                let mut op_idx = (*node_group).index(i);
                if i > 0 && op_idx.eq((*node_group).index(0)) {
                    break 'next;
                }
                let mut it = UnorderedMapPackNodePtrZoneVector::find(
                    &raw mut (*this).node_to_intersect_packnodes.base,
                    &raw const op_idx,
                );
                if eq::<OpIndex, ZoneVector<*mut PackNode>>(
                    it,
                    UnorderedMapPackNodePtrZoneVector::end(&raw mut (*this).node_to_intersect_packnodes.base),
                ) {
                    let mut t = ZoneVector::<*mut PackNode>::new((*this).phase_zone);
                    let t_2 = UnorderedMapPackNodePtrZoneVector::emplace::<*mut OpIndex, ZoneVector<*mut PackNode>>(
                        &raw mut (*this).node_to_intersect_packnodes.base,
                        &raw mut op_idx,
                        &raw mut t,
                    );
                    it = t_2.first;
                    let result = t_2.second;
                }
                ZoneVector::<*mut PackNode>::push_back(&raw mut (*it.arrow()).second, &raw const intersect_pnode);
            }
            i += 1;
        }
        intersect_pnode
    }

    /// Registers {pnode} as one of the (possibly several) ShufflePackNodes
    /// that consume {load_idx} (a Load or simd128_load_transform) as their shared
    /// input, so the reducer can later emit the vector load-transform(s) when
    /// it visits {load_idx} itself.
    pub unsafe fn add_load_to_shuffle_pack_node(this: *mut Self, mut load_idx: OpIndex, pnode: *mut ShufflePackNode) {
        let mut it =
            UnorderedMapShufflePackNode::find(&raw mut (*this).load_to_shuffle_packnodes.base, &raw const load_idx);
        if eq::<OpIndex, ZoneVector<*mut ShufflePackNode>>(
            it,
            UnorderedMapShufflePackNode::end(&raw mut (*this).load_to_shuffle_packnodes.base),
        ) {
            let mut t = ZoneVector::<*mut ShufflePackNode>::new((*this).phase_zone);
            let t_2 = UnorderedMapShufflePackNode::emplace::<*mut OpIndex, ZoneVector<*mut ShufflePackNode>>(
                &raw mut (*this).load_to_shuffle_packnodes.base,
                &raw mut load_idx,
                &raw mut t,
            );
            it = t_2.first;
            let result = t_2.second;
        }
        ZoneVector::<*mut ShufflePackNode>::push_back(&raw mut (*it.arrow()).second, &raw const pnode);
    }

    pub unsafe fn new_commutative_pack_node_and_recurse(
        this: *mut Self,
        node_group: *const NodeGroup,
        depth: u32,
    ) -> *mut PackNode {
        let pnode = Self::new_pack_node(this, node_group);
        let op0 = Operation::cast::<Simd128BinopOp>(Graph::get_mut((*this).graph, (*node_group).index(0)))
            as *const Simd128BinopOp;
        let op1 = Operation::cast::<Simd128BinopOp>(Graph::get_mut((*this).graph, (*node_group).index(1)))
            as *const Simd128BinopOp;
        let compatible_kind = Simd128BinopOp::left(op0).base.eq(Simd128BinopOp::left(op1).base)
            || is_compatible_op_and_kind(
                Graph::get_mut((*this).graph, Simd128BinopOp::left(op0).base),
                Graph::get_mut((*this).graph, Simd128BinopOp::left(op1).base),
            );
        // If op0.left() and op1.left() don't have the compatible kinds, they'll
        // definitely fail in {build_tree_rec}, so swap op1's inputs if possible for
        // another chance at success.
        let swap_inputs = Simd128BinopOp::is_commutative((*op1).kind) && !compatible_kind;
        if swap_inputs {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"NewCommutativePackNodeAndRecurse".as_ptr(), 567i32));
                print_f(c"Change the order of binop operands\n".as_ptr(), rt::va!());
            }
        }
        for i in 0..2usize {
            // Swap the left and right input if necessary.
            let node1_input_index: usize = if swap_inputs { 1 - i } else { i };
            let operands = NodeGroup::new(
                OperationT::<Simd128BinopOp>::input_const_usize_3(&raw const (*op0).base.base, i).base,
                OperationT::<Simd128BinopOp>::input_const_usize_3(&raw const (*op1).base.base, node1_input_index).base,
            );
            let child = Self::build_tree_rec(this, &raw const operands, depth.wrapping_add(1));
            if child.is_null() {
                return std::ptr::null_mut::<PackNode>();
            }
            PackNode::set_operand(pnode, i, child);
        }
        pnode
    }

    /// Recursion: create a new PackNode and call build_tree_rec recursively
    pub unsafe fn new_pack_node_and_recurse(
        this: *mut Self,
        node_group: *const NodeGroup,
        start_index: usize,
        count: usize,
        depth: u32,
    ) -> *mut PackNode {
        let pnode = Self::new_pack_node(this, node_group);
        for i in 0..count {
            let input_index = i.wrapping_add(start_index);
            let operands = NodeGroup::new(
                Operation::input(Graph::get_mut((*this).graph, (*node_group).index(0)), input_index),
                Operation::input(Graph::get_mut((*this).graph, (*node_group).index(1)), input_index),
            );
            let child = Self::build_tree_rec(this, &raw const operands, depth.wrapping_add(1));
            if child.is_null() {
                return std::ptr::null_mut::<PackNode>();
            }
            PackNode::set_operand(pnode, i, child);
        }
        pnode
    }

    pub unsafe fn new_shuffle_pack_node(
        this: *mut Self,
        node_group: *const NodeGroup,
        kind: SpecificInfoKind,
    ) -> *mut ShufflePackNode {
        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"NewShufflePackNode".as_ptr(), 601i32));
            {
                rt::temp!(t, basic_string<i8>);
                print_f(
                    c"PackNode %s(#%d:, #%d)\n".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str({
                            get_simd_opcode_name(t.p(), Graph::get_mut((*this).graph, (*node_group).index(0)));
                            t.live()
                        }),
                        (*node_group).index(0).id(),
                        (*node_group).index(1).id()
                    ),
                );
            }
        }
        let pnode = Zone::make::<ShufflePackNode>(
            (*this).phase_zone,
            ShufflePackNode::new((*this).phase_zone, *node_group, kind),
        );
        for node in rt::values(NodeGroup::begin(node_group), NodeGroup::end(node_group)) {
            *UnorderedMapPackNodePtr::index(&raw mut (*this).node_to_packnode.base, &raw const node) =
                pnode as *mut PackNode;
        }
        pnode
    }

    /// Try match the following pattern:
    ///   1. simd128_load64zero(memargs)
    ///   2. simd128_const[0,0,0,0]
    ///   3. simd128_shuffle(1, 2, shuffle_arg0)
    ///   4. simd128_shuffle(1, 2, shuffle_arg1)
    /// To:
    ///   1. simd256_load8x8u(memargs)
    pub unsafe fn try256_shuffle_match_load8x8_u(
        this: *mut Self,
        node_group: *const NodeGroup,
        shuffle0: *const u8,
        shuffle1: *const u8,
    ) -> *mut ShufflePackNode {
        rt::local!(shuffle_copy0, [u8; SIMD128_SIZE as usize]);
        rt::local!(shuffle_copy1, [u8; SIMD128_SIZE as usize]);
        let op_idx0 = V::<WordWithBits<128>>::from_op_index((*node_group).index(0));
        let op_idx1 = V::<WordWithBits<128>>::from_op_index((*node_group).index(1));
        let op0 =
            Operation::cast::<Simd128ShuffleOp>(Graph::get_mut((*this).graph, op_idx0.base)) as *const Simd128ShuffleOp;
        let op1 =
            Operation::cast::<Simd128ShuffleOp>(Graph::get_mut((*this).graph, op_idx1.base)) as *const Simd128ShuffleOp;
        if Simd128ShuffleOp::left(op0).base.eq(Simd128ShuffleOp::right(op0).base)
            || Simd128ShuffleOp::left(op1).base.eq(Simd128ShuffleOp::right(op1).base)
        {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Try256ShuffleMatchLoad8x8U".as_ptr(), 625i32));
                print_f(c"Shuffle couldn't be swizzle when match load extend 8x8u!\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<ShufflePackNode>();
        }
        copy_chars_u8_u8(shuffle_copy0 as *mut u8, shuffle0, SIMD128_SIZE as usize);
        copy_chars_u8_u8(shuffle_copy1 as *mut u8, shuffle1, SIMD128_SIZE as usize);
        let mut need_swap = false;
        let mut is_swizzle = false;
        SimdShuffle::canonicalize_shuffle::<16>(
            false,
            shuffle_copy0 as *mut u8,
            &raw mut need_swap,
            &raw mut is_swizzle,
        );
        if is_swizzle {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Try256ShuffleMatchLoad8x8U".as_ptr(), 644i32));
                print_f(c"Shuffle couldn't be swizzle.\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<ShufflePackNode>();
        }
        let shuffle0_left_idx: V<WordWithBits<128>> =
            if need_swap { Simd128ShuffleOp::right(op0) } else { Simd128ShuffleOp::left(op0) };
        let shuffle0_right_idx: V<WordWithBits<128>> =
            if need_swap { Simd128ShuffleOp::left(op0) } else { Simd128ShuffleOp::right(op0) };
        SimdShuffle::canonicalize_shuffle::<16>(
            false,
            shuffle_copy1 as *mut u8,
            &raw mut need_swap,
            &raw mut is_swizzle,
        );
        if is_swizzle {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Try256ShuffleMatchLoad8x8U".as_ptr(), 645i32));
                print_f(c"Shuffle couldn't be swizzle.\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<ShufflePackNode>();
        }
        let shuffle1_left_idx: V<WordWithBits<128>> =
            if need_swap { Simd128ShuffleOp::right(op1) } else { Simd128ShuffleOp::left(op1) };
        let shuffle1_right_idx: V<WordWithBits<128>> =
            if need_swap { Simd128ShuffleOp::left(op1) } else { Simd128ShuffleOp::right(op1) };
        if shuffle0_left_idx.base.ne(shuffle1_left_idx.base) {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Try256ShuffleMatchLoad8x8U".as_ptr(), 649i32));
                print_f(c"Shuffles don't have the same left node.\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<ShufflePackNode>();
        }
        let load_transform =
            Operation::try_cast_mut::<Simd128LoadTransformOp, { OperationT::<Simd128LoadTransformOp>::OPCODE as u8 }>(
                Graph::get_mut((*this).graph, shuffle0_left_idx.base),
            ) as *const Simd128LoadTransformOp;
        if load_transform.is_null() {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Try256ShuffleMatchLoad8x8U".as_ptr(), 657i32));
                print_f(c"Shuffle's left input is not Simd128LoadTransformOp.\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<ShufflePackNode>();
        }
        let shuffle0_const = Operation::try_cast_mut::<
            Simd128ConstantOp,
            { OperationT::<Simd128ConstantOp>::OPCODE as u8 },
        >(Graph::get_mut((*this).graph, shuffle0_right_idx.base));
        let shuffle1_const = Operation::try_cast_mut::<
            Simd128ConstantOp,
            { OperationT::<Simd128ConstantOp>::OPCODE as u8 },
        >(Graph::get_mut((*this).graph, shuffle1_right_idx.base));
        if shuffle0_const.is_null()
            || shuffle1_const.is_null()
            || !Simd128ConstantOp::is_zero(shuffle0_const)
            || !Simd128ConstantOp::is_zero(shuffle1_const)
        {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Try256ShuffleMatchLoad8x8U".as_ptr(), 668i32));
                print_f(c"Shuffle's right input is not zero.\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<ShufflePackNode>();
        }
        if matches!((*load_transform).transform_kind, Simd128LoadTransformOpTransformKind::_64Zero) {
            // should look like this:
            // shuffle0 = 0,x,x,x,  1,x,x,x  2,x,x,x  3,x,x,x
            // shuffle1 = 4,x,x,x,  5,x,x,x  6,x,x,x  7,x,x,x
            // x >= 16

            for i in 0..SIMD128_SIZE / 4 {
                if *(shuffle_copy0 as *mut u8).offset((i * 4) as isize) as i32 != i
                    || *(shuffle_copy1 as *mut u8).offset((i * 4) as isize) as i32 != i + 4
                {
                    if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                        print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Try256ShuffleMatchLoad8x8U".as_ptr(), 683i32));
                        print_f(c"Shuffle's index does not match.\n".as_ptr(), rt::va!());
                    }
                    return std::ptr::null_mut::<ShufflePackNode>();
                }
                if (*(shuffle_copy0 as *mut u8).offset((i * 4 + 1) as isize) as i32) < SIMD128_SIZE
                    || (*(shuffle_copy0 as *mut u8).offset((i * 4 + 2) as isize) as i32) < SIMD128_SIZE
                    || (*(shuffle_copy0 as *mut u8).offset((i * 4 + 3) as isize) as i32) < SIMD128_SIZE
                    || (*(shuffle_copy1 as *mut u8).offset((i * 4 + 1) as isize) as i32) < SIMD128_SIZE
                    || (*(shuffle_copy1 as *mut u8).offset((i * 4 + 2) as isize) as i32) < SIMD128_SIZE
                    || (*(shuffle_copy1 as *mut u8).offset((i * 4 + 3) as isize) as i32) < SIMD128_SIZE
                {
                    if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                        print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Try256ShuffleMatchLoad8x8U".as_ptr(), 693i32));
                        print_f(c"Shuffle's index is not selecting from zero input.\n".as_ptr(), rt::va!());
                    }
                    return std::ptr::null_mut::<ShufflePackNode>();
                }
            }
            // The vector load-transform is emitted when the reducer visits the
            // shared load transform itself (see WasmRevecReducer::REDUCE_INPUT_GRAPH
            // (simd128_load_transform)), not when it visits the shuffles, so it can
            // never be reordered past an intervening store. This is only sound if
            // the load and the shuffles are reduced in the same relative order as
            // they appear here, which requires them to be in the same block.
            if Graph::block_index_of((*this).graph, shuffle0_left_idx.base)
                .ne(Graph::block_index_of((*this).graph, op_idx0.base))
            {
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Try256ShuffleMatchLoad8x8U".as_ptr(), 707i32));
                    print_f(c"Load transform and shuffle are not in the same block for k8x8U\n".as_ptr(), rt::va!());
                }
                return std::ptr::null_mut::<ShufflePackNode>();
            }
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Try256ShuffleMatchLoad8x8U".as_ptr(), 710i32));
                print_f(c"match load extend 8x8->32x8\n".as_ptr(), rt::va!());
            }
            let pnode = Self::new_shuffle_pack_node(this, node_group, SpecificInfoKind::S256Load8x8U);
            Self::add_load_to_shuffle_pack_node(this, shuffle0_left_idx.base, pnode);
            return pnode;
        }
        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Try256ShuffleMatchLoad8x8U".as_ptr(), 716i32));
            print_f(c"Shuffle's left input is not k64Zero load transform.\n".as_ptr(), rt::va!());
        }
        std::ptr::null_mut::<ShufflePackNode>()
    }

    /// The Simd Shuffle in Wasm is a high level representation. It can map to
    /// different x64 instructions depending on its shuffle array, and the
    /// performance of these intructions varies greatly.
    /// For example, if the shuffle array is totally random, there is a high
    /// probability to use a general shuffle. The general shuffle may consist
    /// of a sequence mov, vpinsrq, vpshufb. Its performance cost is high.
    /// However, if the shuffle array has a particular pattern, for example:
    ///   [0,  1,  2,  3,  32, 33, 34, 35, 4,  5,  6,  7,  36, 37, 38, 39,
    ///    16, 17, 18, 19, 48, 49, 50, 51, 20, 21, 22, 23, 52, 53, 54, 55]
    /// we can use a single vpunpckldq instruction, which is much faster.
    ///
    /// This function is used to try to match the shuffle array to the
    /// x64 instruction sequence with the best performance.
    pub unsafe fn x64_try_match256_shuffle(
        this: *mut Self,
        node_group: *const NodeGroup,
        shuffle0: *const u8,
        shuffle1: *const u8,
    ) -> *mut ShufflePackNode {
        let op_idx0 = (*node_group).index(0);
        let op_idx1 = (*node_group).index(1);
        let op0 =
            Operation::cast::<Simd128ShuffleOp>(Graph::get_mut((*this).graph, op_idx0)) as *const Simd128ShuffleOp;
        let op1 =
            Operation::cast::<Simd128ShuffleOp>(Graph::get_mut((*this).graph, op_idx1)) as *const Simd128ShuffleOp;
        rt::local!(shuffle8x32, [u8; 32]);
        if Simd128ShuffleOp::left(op0).base.eq(Simd128ShuffleOp::right(op0).base)
            && Simd128ShuffleOp::left(op1).base.eq(Simd128ShuffleOp::right(op1).base)
        {
            // Shuffles are swizzles.
            for i in 0..16i32 {
                *(shuffle8x32 as *mut u8).offset(i as isize) = (*shuffle0.offset(i as isize) as i32 % 16) as u8;
                *(shuffle8x32 as *mut u8).offset((i + 16) as isize) =
                    (16 + *shuffle1.offset(i as isize) as i32 % 16) as u8;
            }
            {
                rt::local!(shuffle32x8, [u8; 8]);
                if SimdShuffle::try_match32x8_shuffle(shuffle8x32 as *const u8, shuffle32x8 as *mut u8) {
                    let mut control: u8 = 0;
                    if SimdShuffle::try_match_vpshufd(shuffle32x8 as *const u8, &raw mut control) {
                        let pnode = Self::new_shuffle_pack_node(this, node_group, SpecificInfoKind::Shufd);
                        SpecificInfo::set_shufd_control(ShufflePackNode::info(pnode), control);
                        return pnode;
                    }
                }
            }
        } else if Simd128ShuffleOp::left(op0).base.ne(Simd128ShuffleOp::right(op0).base)
            && Simd128ShuffleOp::left(op1).base.ne(Simd128ShuffleOp::right(op1).base)
        {
            // Shuffles are not swizzles.
            for i in 0..16i32 {
                if *shuffle0.offset(i as isize) < 16 {
                    *(shuffle8x32 as *mut u8).offset(i as isize) = *shuffle0.offset(i as isize);
                } else {
                    *(shuffle8x32 as *mut u8).offset(i as isize) = (16 + *shuffle0.offset(i as isize) as i32) as u8;
                }
                if *shuffle1.offset(i as isize) < 16 {
                    *(shuffle8x32 as *mut u8).offset((i + 16) as isize) =
                        (16 + *shuffle1.offset(i as isize) as i32) as u8;
                } else {
                    *(shuffle8x32 as *mut u8).offset((i + 16) as isize) =
                        (32 + *shuffle1.offset(i as isize) as i32) as u8;
                }
            }
            let mut arch_shuffle = std::ptr::null::<ShuffleEntry32>();
            if SimdShuffle::try_match_arch_shuffle_32(shuffle8x32 as *const u8, false, &raw mut arch_shuffle) {
                let mut kind = SpecificInfoKind::S256Load32Transform;
                match (*arch_shuffle).opcode {
                    ArchOpcode::X64S32x8UnpackHigh => {
                        kind = SpecificInfoKind::S32x8UnpackHigh;
                    }
                    ArchOpcode::X64S32x8UnpackLow => {
                        kind = SpecificInfoKind::S32x8UnpackLow;
                    }
                    _ => {
                        unreachable!();
                    }
                }
                let pnode = Self::new_shuffle_pack_node(this, node_group, kind);
                return pnode;
            } else {
                {
                    rt::local!(shuffle32x8, [u8; 8]);
                    if SimdShuffle::try_match32x8_shuffle(shuffle8x32 as *const u8, shuffle32x8 as *mut u8) {
                        let mut control: u8 = 0;
                        if SimdShuffle::try_match_shufps256(shuffle32x8 as *const u8, &raw mut control) {
                            let pnode = Self::new_shuffle_pack_node(this, node_group, SpecificInfoKind::Shufps);
                            SpecificInfo::set_shufps_control(ShufflePackNode::info(pnode), control);
                            return pnode;
                        }
                    }
                }
            }
        }
        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"X64TryMatch256Shuffle".as_ptr(), 794i32));
            print_f(c"Cannot match Simd256Shuffle.\n".as_ptr(), rt::va!());
        }
        std::ptr::null_mut::<ShufflePackNode>()
    }

    /// Try to match i8x16/i16x8 to f32x4 conversion pattern.
    /// The following wasm snippet is an example for load i8x16,
    /// extend to i32x4 and convert to f32x4:
    ///  (f32x4.replace_lane 3
    ///     (f32x4.replace_lane 2
    ///       (f32x4.replace_lane 1
    ///         (f32x4.splat
    ///           (f32.convert_i32_u
    ///             (i8x16.extract_lane_u 0
    ///               (local.tee 7
    ///                 (v128.load align=1
    ///                   (local.get 0))))))
    ///         (f32.convert_i32_u
    ///           (i8x16.extract_lane_u 1
    ///             (local.get 7))))
    ///       (f32.convert_i32_u
    ///         (i8x16.extract_lane_u 2
    ///           (local.get 7))))
    ///     (f32.convert_i32_u
    ///       (i8x16.extract_lane_u 3
    ///         (local.get 7))))
    pub unsafe fn try_get_extend_int_to_f32x4_info(this: *mut Self, index: OpIndex) -> optional<ExtendIntToF32x4Info> {
        let mut current = index;
        let mut lane_extend_info = rt::room!([LaneExtendInfo; 4]);
        rt::construct_array(
            &raw mut lane_extend_info as *mut LaneExtendInfo,
            rt::len(&raw const lane_extend_info),
            |e_1| *e_1 = LaneExtendInfo::new(),
        );
        // Get information for lane 1 to lane 3.
        let mut lane_index: i32 = 3;
        while lane_index > 0 {
            let replace_lane = Operation::try_cast_mut_op_mask_t::<Simd128ReplaceLaneOp, { OpMaskT21474836526::VALUE }>(
                Graph::get_mut((*this).graph, current),
            ) as *const Simd128ReplaceLaneOp;
            if replace_lane.is_null() || (*replace_lane).lane as i32 != lane_index {
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"TryGetExtendIntToF32x4Info".as_ptr(), 831i32));
                    print_f(c"Mismatch in replace lane\n".as_ptr(), rt::va!());
                }
                return optional::new();
            }
            let change = Operation::try_cast_mut::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(Graph::get_mut(
                (*this).graph,
                Simd128ReplaceLaneOp::new_lane(replace_lane).base,
            )) as *const ChangeOp;
            if change.is_null() {
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"TryGetExtendIntToF32x4Info".as_ptr(), 837i32));
                    print_f(c"Mismatch in type convert\n".as_ptr(), rt::va!());
                }
                return optional::new();
            }
            let extract_lane = Operation::try_cast_mut::<
                Simd128ExtractLaneOp,
                { OperationT::<Simd128ExtractLaneOp>::OPCODE as u8 },
            >(Graph::get_mut(
                (*this).graph,
                ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(change).base,
            )) as *const Simd128ExtractLaneOp;
            if extract_lane.is_null() {
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"TryGetExtendIntToF32x4Info".as_ptr(), 843i32));
                    print_f(c"Mismatch in extract lane\n".as_ptr(), rt::va!());
                }
                return optional::new();
            }
            (*(&raw mut lane_extend_info as *mut LaneExtendInfo).offset(lane_index as isize)).replace_lane_index =
                (*replace_lane).lane;
            (*(&raw mut lane_extend_info as *mut LaneExtendInfo).offset(lane_index as isize)).change_kind =
                (*change).kind;
            (*(&raw mut lane_extend_info as *mut LaneExtendInfo).offset(lane_index as isize)).extract_from =
                Simd128ExtractLaneOp::input(extract_lane).base;
            (*(&raw mut lane_extend_info as *mut LaneExtendInfo).offset(lane_index as isize)).extract_kind =
                (*extract_lane).kind;
            (*(&raw mut lane_extend_info as *mut LaneExtendInfo).offset(lane_index as isize)).extract_lane_index =
                (*extract_lane).lane;
            current = Simd128ReplaceLaneOp::into(replace_lane).base;
            lane_index -= 1;
        }
        // Get information for lane 0 (splat).
        let splat = Operation::try_cast_mut::<Simd128SplatOp, { OperationT::<Simd128SplatOp>::OPCODE as u8 }>(
            Graph::get_mut((*this).graph, current),
        ) as *const Simd128SplatOp;
        if splat.is_null() || !matches!((*splat).kind, Simd128SplatOpKind::F32x4) {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"TryGetExtendIntToF32x4Info".as_ptr(), 858i32));
                print_f(c"Mismatch in splat\n".as_ptr(), rt::va!());
            }
            return optional::new();
        }
        let change = Operation::try_cast_mut::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(Graph::get_mut(
            (*this).graph,
            Simd128SplatOp::input(splat).base,
        )) as *const ChangeOp;
        if change.is_null() || !matches!((*change).kind, ChangeOpKind::SignedToFloat | ChangeOpKind::UnsignedToFloat) {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"TryGetExtendIntToF32x4Info".as_ptr(), 864i32));
                print_f(c"Mismatch in splat type convert\n".as_ptr(), rt::va!());
            }
            return optional::new();
        }
        let extract_lane = Operation::try_cast_mut::<
            Simd128ExtractLaneOp,
            { OperationT::<Simd128ExtractLaneOp>::OPCODE as u8 },
        >(Graph::get_mut(
            (*this).graph,
            ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(change).base,
        )) as *const Simd128ExtractLaneOp;
        if extract_lane.is_null()
            || !matches!(
                (*extract_lane).kind,
                Simd128ExtractLaneOpKind::I8x16S
                    | Simd128ExtractLaneOpKind::I8x16U
                    | Simd128ExtractLaneOpKind::I16x8S
                    | Simd128ExtractLaneOpKind::I16x8U
            )
        {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"TryGetExtendIntToF32x4Info".as_ptr(), 874i32));
                print_f(c"Mismatch in splat extract lane\n".as_ptr(), rt::va!());
            }
            return optional::new();
        }
        lane_extend_info[0].replace_lane_index = 0;
        lane_extend_info[0].change_kind = (*change).kind;
        lane_extend_info[0].extract_from = Simd128ExtractLaneOp::input(extract_lane).base;
        lane_extend_info[0].extract_kind = (*extract_lane).kind;
        lane_extend_info[0].extract_lane_index = (*extract_lane).lane;
        // Pattern matching for f32x4.convert_i32x4(i32x4.extract_lane): check if
        // lanes 1-3 match lane 0.
        for i in 1..4i32 {
            if (*(&raw mut lane_extend_info as *mut LaneExtendInfo).offset(i as isize)).change_kind
                != lane_extend_info[0].change_kind
            {
                return optional::new();
            }
            if (*(&raw mut lane_extend_info as *mut LaneExtendInfo).offset(i as isize))
                .extract_from
                .ne(lane_extend_info[0].extract_from)
            {
                return optional::new();
            }
            if (*(&raw mut lane_extend_info as *mut LaneExtendInfo).offset(i as isize)).extract_kind
                != lane_extend_info[0].extract_kind
            {
                return optional::new();
            }
            if (*(&raw mut lane_extend_info as *mut LaneExtendInfo).offset(i as isize)).extract_lane_index as i32
                != lane_extend_info[0].extract_lane_index as i32 + i
            {
                return optional::new();
            }
        }
        let mut info = ExtendIntToF32x4Info::new();
        info.extend_from = lane_extend_info[0].extract_from;
        info.start_lane = lane_extend_info[0].extract_lane_index;
        if matches!(lane_extend_info[0].extract_kind, Simd128ExtractLaneOpKind::I8x16S)
            || matches!(lane_extend_info[0].extract_kind, Simd128ExtractLaneOpKind::I8x16U)
        {
            info.lane_size = 1;
        } else {
            info.lane_size = 2;
        }
        info.is_sign_extract = matches!(lane_extend_info[0].extract_kind, Simd128ExtractLaneOpKind::I8x16S)
            || matches!(lane_extend_info[0].extract_kind, Simd128ExtractLaneOpKind::I16x8S);
        info.is_sign_convert = matches!(lane_extend_info[0].change_kind, ChangeOpKind::SignedToFloat);
        optional::from_v(info)
    }

    pub unsafe fn try_match_extend_int_to_f32x4(
        this: *mut Self,
        node_group: *const NodeGroup,
        info: *mut ExtendIntToF32x4Info,
    ) -> bool {
        let node0 = (*node_group).index(0);
        let node1 = (*node_group).index(1);
        let mut info0 = Self::try_get_extend_int_to_f32x4_info(this, node0);
        let mut info1 = Self::try_get_extend_int_to_f32x4_info(this, node1);
        if !info0.base.base.base.base.base.has_value() || !info1.base.base.base.base.base.has_value() {
            return false;
        }
        if (*optional::<ExtendIntToF32x4Info>::value_mut(&raw mut info0)).extend_from.ne((*optional::<
            ExtendIntToF32x4Info,
        >::value_mut(
            &raw mut info1
        ))
        .extend_from)
            || (*optional::<ExtendIntToF32x4Info>::value_mut(&raw mut info0)).is_sign_extract
                != (*optional::<ExtendIntToF32x4Info>::value_mut(&raw mut info1)).is_sign_extract
            || (*optional::<ExtendIntToF32x4Info>::value_mut(&raw mut info0)).lane_size
                != (*optional::<ExtendIntToF32x4Info>::value_mut(&raw mut info1)).lane_size
            || (*optional::<ExtendIntToF32x4Info>::value_mut(&raw mut info0)).is_sign_convert
                != (*optional::<ExtendIntToF32x4Info>::value_mut(&raw mut info1)).is_sign_convert
        {
            return false;
        }
        // The group is revectorized into a single 256-bit conversion of the eight
        // lanes starting at {start_lane}, whose lower half feeds node_group[0] and
        // whose upper half feeds node_group[1] (see get_extract_op_if_needed). So node0
        // has to extend from the lower four lanes and node1 from the upper four.
        // The reversed order would need an extra shuffle and is not supported.
        let start_lane = (*optional::<ExtendIntToF32x4Info>::value_mut(&raw mut info0)).start_lane;
        if (*optional::<ExtendIntToF32x4Info>::value_mut(&raw mut info1)).start_lane as i32 != start_lane as i32 + 4 {
            return false;
        }
        if (*optional::<ExtendIntToF32x4Info>::value_mut(&raw mut info0)).lane_size == 1 {
            if start_lane != 0 && start_lane != 8 {
                return false;
            }
        } else if start_lane != 0 {
            return false;
        }
        *info = *optional::<ExtendIntToF32x4Info>::value_mut(&raw mut info0);
        true
    }
}

pub unsafe fn refine_effects(op: *mut Operation) -> OpEffects {
    let mut effects = Operation::effects(op);
    let word_binop =
        Operation::try_cast_mut::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(op) as *const WordBinopOp;
    if !word_binop.is_null()
        && matches!(
            (*word_binop).kind,
            WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits
                | WordBinopOpKind::BitwiseAnd
                | WordBinopOpKind::BitwiseOr
                | WordBinopOpKind::BitwiseXor
                | WordBinopOpKind::Sub
        )
    {
        // word_binop consumes control flow effect to avoid division by 0.
        effects.consumes.set_control_flow(false);
    }
    effects
}

impl SLPTree {
    /// Checks that no operation strictly between {from} and {to} has an effect
    /// that conflicts with {to}'s effects, so that {to} can safely be hoisted
    /// earlier, next to {from} (e.g. merging two isomorphic ops for packing).
    pub unsafe fn is_side_effect_free_range(this: *mut Self, from: OpIndex, to: OpIndex) -> bool {
        if from.eq(to) {
            return true;
        }
        let effects = refine_effects(Graph::get_mut(Self::graph(this), to));
        let to_is_trapping_load = Operation::is_trapping_load(Graph::get_mut(Self::graph(this), to));
        let mut prev_node = Graph::previous_index(Self::graph(this), to);
        while prev_node.ne(from) {
            let prev_effects = refine_effects(Graph::get_mut(Self::graph(this), prev_node));
            if if to_is_trapping_load && Operation::is_trapping_load(Graph::get_mut(Self::graph(this), prev_node)) {
                cannot_swap_trapping_loads(prev_effects, effects)
            } else {
                cannot_swap_operations(prev_effects, effects)
            } {
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"IsSideEffectFreeRange".as_ptr(), 989i32));
                    print_f(c"break side effect %d, %d\n".as_ptr(), rt::va!(prev_node.id(), to.id()));
                }
                return false;
            }
            prev_node = Graph::previous_index(Self::graph(this), prev_node);
        }
        true
    }

    pub unsafe fn is_equal(this: *mut Self, node0: OpIndex, node1: OpIndex) -> bool {
        if node0.eq(node1) {
            return true;
        }
        let const0 =
            Operation::try_cast_mut::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(Graph::get_mut((*this).graph, node0))
                as *const ConstantOp;
        if !const0.is_null() {
            let const1 = Operation::try_cast_mut::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(Graph::get_mut(
                (*this).graph,
                node1,
            )) as *const ConstantOp;
            if !const1.is_null() {
                return ConstantOp::eq(const0, const1);
            }
        }
        false
    }

    pub unsafe fn build_tree(this: *mut Self, roots: *const NodeGroup) -> *mut PackNode {
        (*this).root = Self::build_tree_rec(this, roots, 0);
        (*this).root
    }

    /// This is the recursive part of build_tree.
    pub unsafe fn build_tree_rec(this: *mut Self, node_group: *const NodeGroup, recursion_depth: u32) -> *mut PackNode {
        let node0 = (*node_group).index(0);
        let node1 = (*node_group).index(1);
        let op0 = Graph::get_mut((*this).graph, node0);
        let op1 = Graph::get_mut((*this).graph, node1);
        if recursion_depth as usize == Self::MAX_RECURSION_DEPTH {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1021i32));
                print_f(c"Failed due to max recursion depth!\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<PackNode>();
        }
        // Check if this node group can be packed.
        if Graph::block_index_of((*this).graph, node0).ne(Graph::block_index_of((*this).graph, node1)) {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1027i32));
                print_f(c"Can't pack operations in different basic blocks\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<PackNode>();
        }
        if !is_compatible_op_and_kind(op0, op1) {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1033i32));
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    print_f(
                        c"(%s, %s) have incompatible kinds\n".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::c_str({
                                get_simd_opcode_name(t.p(), op0);
                                t.live()
                            }),
                            <basic_string<i8>>::c_str({
                                get_simd_opcode_name(t_2.p(), op1);
                                t_2.live()
                            })
                        ),
                    );
                }
            }
            return std::ptr::null_mut::<PackNode>();
        }
        if if node0.offset() <= node1.offset() {
            !Self::is_side_effect_free_range(this, node0, node1)
        } else {
            !Self::is_side_effect_free_range(this, node1, node0)
        } {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1039i32));
                print_f(c"Can't pack nodes with side effects between them\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<PackNode>();
        }
        // Check if this is a duplicate of another entry.
        let mut is_intersected = false;
        // For revisited node_group, we only need to match from node0.
        let pnode = Self::get_pack_node(this, node0);
        if !pnode.is_null() {
            if PackNode::is_same(pnode, *node_group) {
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1049i32));
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_f(
                            c"Perfect diamond merge at #%d,%s\n".as_ptr(),
                            rt::va!(
                                node0.id(),
                                <basic_string<i8>>::c_str({
                                    get_simd_opcode_name(t.p(), op0);
                                    t.live()
                                })
                            ),
                        );
                    }
                }
                return pnode;
            }
            // TODO(yolanda): Support other intersect PackNode e.g. overlapped loads.
            if !PackNode::is_force_pack_node(pnode) {
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1056i32));
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_f(
                            c"Unsupported partial overlap at #%d,%s!\n".as_ptr(),
                            rt::va!(
                                node0.id(),
                                <basic_string<i8>>::c_str({
                                    get_simd_opcode_name(t.p(), op0);
                                    t.live()
                                })
                            ),
                        );
                    }
                }
                return std::ptr::null_mut::<PackNode>();
            }
            is_intersected = true;
        }
        // Match intersect packnodes from current tree.
        let intersect_packnodes = Self::get_intersect_pack_nodes(this, node0);
        if !intersect_packnodes.is_null() {
            for intersect_pnode in rt::values(
                ZoneVector::<*mut PackNode>::begin(intersect_packnodes),
                ZoneVector::<*mut PackNode>::end(intersect_packnodes),
            ) {
                if PackNode::is_same(intersect_pnode, *node_group) {
                    if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                        print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1069i32));
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_f(
                                c"Perfect diamond merge at intersect pack node #%d,%s, #%d\n".as_ptr(),
                                rt::va!(
                                    node0.id(),
                                    <basic_string<i8>>::c_str({
                                        get_simd_opcode_name(t.p(), op0);
                                        t.live()
                                    }),
                                    node1.id()
                                ),
                            );
                        }
                    }
                    return intersect_pnode;
                }
            }
            is_intersected = true;
        }
        // Match intersect packnodes from analyzer.
        let intersect_packnodes = WasmRevecAnalyzer::get_intersect_pack_nodes((*this).analyzer, node0);
        if !intersect_packnodes.is_null() {
            for intersect_pnode in rt::values(
                ZoneVector::<*mut PackNode>::begin(intersect_packnodes),
                ZoneVector::<*mut PackNode>::end(intersect_packnodes),
            ) {
                if PackNode::is_same(intersect_pnode, *node_group) {
                    if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                        print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1083i32));
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_f(
                                c"Perfect diamond merge at intersect pack node #%d,%s, #%d\n".as_ptr(),
                                rt::va!(
                                    node0.id(),
                                    <basic_string<i8>>::c_str({
                                        get_simd_opcode_name(t.p(), op0);
                                        t.live()
                                    }),
                                    node1.id()
                                ),
                            );
                        }
                    }
                    return intersect_pnode;
                }
            }
            is_intersected = true;
        }
        if is_intersected {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1093i32));
                {
                    rt::temp!(t, basic_string<i8>);
                    print_f(
                        c"Partial overlap at #%d,%s!\n".as_ptr(),
                        rt::va!(
                            node0.id(),
                            <basic_string<i8>>::c_str({
                                get_simd_opcode_name(t.p(), op0);
                                t.live()
                            })
                        ),
                    );
                }
            }
            // node0 already triggered intersection above, but node1 may
            // independently belong to a PackNode that does not support
            // intersecting (e.g. a DefaultPackNode). Reject that case instead of
            // silently creating an IntersectPackNode that conflicts with it.
            let pnode1 = Self::get_pack_node(this, node1);
            if !pnode1.is_null() {
                if !PackNode::is_force_pack_node(pnode1) {
                    if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                        print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1101i32));
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_f(
                                c"Unsupported partial overlap at #%d,%s!\n".as_ptr(),
                                rt::va!(
                                    node1.id(),
                                    <basic_string<i8>>::c_str({
                                        get_simd_opcode_name(t.p(), op1);
                                        t.live()
                                    })
                                ),
                            );
                        }
                    }
                    return std::ptr::null_mut::<PackNode>();
                }
            }
        } else {
            // Match overlapped PackNode on the second node.
            let pnode = Self::get_pack_node(this, node1);
            if !pnode.is_null() {
                if !PackNode::is_force_pack_node(pnode) {
                    if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                        print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1110i32));
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_f(
                                c"Unsupported partial overlap at #%d,%s!\n".as_ptr(),
                                rt::va!(
                                    node1.id(),
                                    <basic_string<i8>>::c_str({
                                        get_simd_opcode_name(t.p(), op1);
                                        t.live()
                                    })
                                ),
                            );
                        }
                    }
                    return std::ptr::null_mut::<PackNode>();
                }
                is_intersected = true;
                // Check elsewise as we've verified no matched IntersectPackNode
                // from node0 for early return.
            } else if !Self::get_intersect_pack_nodes(this, node1).is_null()
                || !WasmRevecAnalyzer::get_intersect_pack_nodes((*this).analyzer, node1).is_null()
            {
                is_intersected = true;
            }
            if is_intersected {
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1123i32));
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_f(
                            c"Partial overlap at #%d,%s!\n".as_ptr(),
                            rt::va!(
                                node1.id(),
                                <basic_string<i8>>::c_str({
                                    get_simd_opcode_name(t.p(), op1);
                                    t.live()
                                })
                            ),
                        );
                    }
                }
            }
        }
        if is_intersected {
            if recursion_depth < 1 {
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1130i32));
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_f(
                            c"Do not intersect at root #%d:%s\n".as_ptr(),
                            rt::va!(
                                node0.id(),
                                <basic_string<i8>>::c_str({
                                    get_simd_opcode_name(t.p(), Graph::get_mut((*this).graph, node0));
                                    t.live()
                                })
                            ),
                        );
                    }
                }
                return std::ptr::null_mut::<PackNode>();
            }
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1134i32));
                print_f(c"Create IntersectPackNode due to partial overlap!\n".as_ptr(), rt::va!());
            }
            let pnode = Self::new_intersect_pack_node(this, node_group);
            return pnode;
        }
        let value_in_count = (*op0).input_count as usize;
        match (*op0).opcode {
            Opcode::Simd128Constant => {
                let p = Self::new_pack_node(this, node_group);
                p
            }
            Opcode::Simd128LoadTransform => {
                let transform_op0 = Operation::cast::<Simd128LoadTransformOp>(op0) as *const Simd128LoadTransformOp;
                let transform_op1 = Operation::cast::<Simd128LoadTransformOp>(op1) as *const Simd128LoadTransformOp;
                let info0 = StoreLoadInfo::<Simd128LoadTransformOp>::new((*this).graph, transform_op0);
                let info1 = StoreLoadInfo::<Simd128LoadTransformOp>::new((*this).graph, transform_op1);
                if !StoreLoadInfo::<Simd128LoadTransformOp>::is_valid(&raw const info0)
                    || !StoreLoadInfo::<Simd128LoadTransformOp>::is_valid(&raw const info1)
                {
                    return Self::new_force_pack_node(this, node_group, ForcePackType::General, recursion_depth)
                        as *mut PackNode;
                }
                let mut stride = StoreLoadInfo::<Simd128LoadTransformOp>::sub(&raw const info1, &raw const info0);
                match (*transform_op0).transform_kind {
                    Simd128LoadTransformOpTransformKind::_8x8S
                    | Simd128LoadTransformOpTransformKind::_8x8U
                    | Simd128LoadTransformOpTransformKind::_16x4S
                    | Simd128LoadTransformOpTransformKind::_16x4U
                    | Simd128LoadTransformOpTransformKind::_32x2S
                    | Simd128LoadTransformOpTransformKind::_32x2U => {
                        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1166i32));
                            print_f(c"Simd128LoadTransform: LoadExtend\n".as_ptr(), rt::va!());
                        }
                        if OptionalStorageBaseOffsetDiff::has_value_3(&raw const stride.base.base.base.base.base) {
                            let value = *optional::<OffsetDiff>::value_mut_2(&raw mut stride);
                            if value.eq((SIMD128_SIZE / 2) as isize) {
                                return Self::new_pack_node(this, node_group);
                            } else if value.eq(0) {
                                return Self::new_force_pack_node(
                                    this,
                                    node_group,
                                    ForcePackType::Splat,
                                    recursion_depth,
                                ) as *mut PackNode;
                            }
                        }
                        Self::new_force_pack_node(this, node_group, ForcePackType::General, recursion_depth)
                            as *mut PackNode
                    }
                    Simd128LoadTransformOpTransformKind::_8Splat
                    | Simd128LoadTransformOpTransformKind::_16Splat
                    | Simd128LoadTransformOpTransformKind::_32Splat
                    | Simd128LoadTransformOpTransformKind::_64Splat => {
                        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1183i32));
                            print_f(c"Simd128LoadTransform: LoadSplat\n".as_ptr(), rt::va!());
                        }
                        if is_splat(*node_group)
                            || (OptionalStorageBaseOffsetDiff::has_value_3(&raw const stride.base.base.base.base.base)
                                && (*optional::<OffsetDiff>::value_mut_2(&raw mut stride)).eq(0))
                        {
                            return Self::new_pack_node(this, node_group);
                        }
                        Self::new_force_pack_node(this, node_group, ForcePackType::General, recursion_depth)
                            as *mut PackNode
                    }
                    Simd128LoadTransformOpTransformKind::_32Zero | Simd128LoadTransformOpTransformKind::_64Zero => {
                        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1193i32));
                            print_f(c"Simd128LoadTransform: k64Zero/k32Zero\n".as_ptr(), rt::va!());
                        }
                        if OptionalStorageBaseOffsetDiff::has_value_3(&raw const stride.base.base.base.base.base)
                            && (*optional::<OffsetDiff>::value_mut_2(&raw mut stride)).eq(0)
                        {
                            return Self::new_force_pack_node(this, node_group, ForcePackType::Splat, recursion_depth)
                                as *mut PackNode;
                        }
                        Self::new_force_pack_node(this, node_group, ForcePackType::General, recursion_depth)
                            as *mut PackNode
                    }
                }
            }
            Opcode::Load => {
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1206i32));
                    print_f(c"Load leaf node\n".as_ptr(), rt::va!());
                }
                let load0 = Operation::cast::<LoadOp>(op0) as *const LoadOp;
                let load1 = Operation::cast::<LoadOp>(op1) as *const LoadOp;
                if ne_memory_representation((*load0).loaded_rep, MemoryRepresentation::simd128())
                    || ne_memory_representation((*load1).loaded_rep, MemoryRepresentation::simd128())
                {
                    if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                        print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1211i32));
                        print_f(c"Failed due to non-simd load representation!\n".as_ptr(), rt::va!());
                    }
                    return std::ptr::null_mut::<PackNode>();
                }
                let info0 = StoreLoadInfo::<LoadOp>::new((*this).graph, load0);
                let info1 = StoreLoadInfo::<LoadOp>::new((*this).graph, load1);
                if StoreLoadInfo::<LoadOp>::is_valid(&raw const info0)
                    && StoreLoadInfo::<LoadOp>::is_valid(&raw const info1)
                {
                    let mut stride = StoreLoadInfo::<LoadOp>::sub(&raw const info1, &raw const info0);
                    if OptionalStorageBaseOffsetDiff::has_value_3(&raw const stride.base.base.base.base.base) {
                        let value = *optional::<OffsetDiff>::value_mut_2(&raw mut stride);
                        if value.eq(SIMD128_SIZE as isize) {
                            // TODO(jiepan): Sort load. We can support {value == -kSimd128Size}
                            // by swapping the two ops in {node_group}.
                            return Self::new_pack_node(this, node_group);
                        } else if value.eq(0) {
                            return Self::new_force_pack_node(this, node_group, ForcePackType::Splat, recursion_depth)
                                as *mut PackNode;
                        }
                    }
                }
                Self::new_force_pack_node(this, node_group, ForcePackType::General, recursion_depth) as *mut PackNode
            }
            Opcode::Simd128LaneMemory => Self::new_force_pack_node(
                this,
                node_group,
                if node0.eq(node1) { ForcePackType::Splat } else { ForcePackType::General },
                recursion_depth,
            ) as *mut PackNode,
            Opcode::Store => {
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1242i32));
                    print_f(c"Added a vector of stores.\n".as_ptr(), rt::va!());
                }
                // input: base, value, [index]
                let pnode = Self::new_pack_node_and_recurse(this, node_group, 1, 1, recursion_depth);
                pnode
            }
            Opcode::Phi => {
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1250i32));
                    print_f(c"Added a vector of phi nodes.\n".as_ptr(), rt::va!());
                }
                let phi = Operation::cast::<PhiOp>(op0) as *const PhiOp;
                if ne((*phi).rep.base, RegisterRepresentation::simd128().base)
                    || (*op0).input_count != (*op1).input_count
                {
                    if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                        print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1254i32));
                        print_f(c"Failed due to invalid phi\n".as_ptr(), rt::va!());
                    }
                    return std::ptr::null_mut::<PackNode>();
                }
                let pnode = Self::new_pack_node_and_recurse(this, node_group, 0, value_in_count, recursion_depth);
                pnode
            }
            Opcode::Simd128Unary => {
                let on = (*Operation::cast::<Simd128UnaryOp>(op0)).kind;
                match on {
                    Simd128UnaryOpKind::I64x2SConvertI32x4Low | Simd128UnaryOpKind::I64x2SConvertI32x4High => {
                        if on == Simd128UnaryOpKind::I64x2SConvertI32x4Low {
                            let unop1 = Operation::try_cast_mut_op_mask_t::<
                                Simd128UnaryOp,
                                { OpMaskT184683593767::VALUE },
                            >(op1) as *const Simd128UnaryOp;
                            if !unop1.is_null()
                                && Simd128UnaryOp::input(Operation::cast::<Simd128UnaryOp>(op0))
                                    .base
                                    .eq(Simd128UnaryOp::input(unop1).base)
                            {
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if is_splat(*node_group) {
                            let load_transform0 = Operation::try_cast_mut::<
                                Simd128LoadTransformOp,
                                { OperationT::<Simd128LoadTransformOp>::OPCODE as u8 },
                            >(Graph::get_mut(
                                (*this).graph,
                                Simd128UnaryOp::input(Operation::cast::<Simd128UnaryOp>(op0)).base,
                            )) as *const Simd128LoadTransformOp;
                            if !load_transform0.is_null()
                                && matches!(
                                    (*load_transform0).transform_kind,
                                    Simd128LoadTransformOpTransformKind::_8Splat
                                        | Simd128LoadTransformOpTransformKind::_16Splat
                                        | Simd128LoadTransformOpTransformKind::_32Splat
                                        | Simd128LoadTransformOpTransformKind::_64Splat
                                )
                            {
                                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1301i32));
                                    print_f(
                                        c"Added a vector of unary extension with load splat.\n".as_ptr(),
                                        rt::va!(),
                                    );
                                }
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if (*Operation::cast::<Simd128UnaryOp>(op1)).kind
                            == (*Operation::cast::<Simd128UnaryOp>(op0)).kind
                        {
                            let force_pack_type: ForcePackType =
                                if node0.eq(node1) { ForcePackType::Splat } else { ForcePackType::General };
                            Self::new_force_pack_node(this, node_group, force_pack_type, recursion_depth)
                                as *mut PackNode
                        } else {
                            std::ptr::null_mut::<PackNode>()
                        }
                    }
                    Simd128UnaryOpKind::I64x2UConvertI32x4Low | Simd128UnaryOpKind::I64x2UConvertI32x4High => {
                        if on == Simd128UnaryOpKind::I64x2UConvertI32x4Low {
                            let unop1 = Operation::try_cast_mut_op_mask_t::<
                                Simd128UnaryOp,
                                { OpMaskT193273528359::VALUE },
                            >(op1) as *const Simd128UnaryOp;
                            if !unop1.is_null()
                                && Simd128UnaryOp::input(Operation::cast::<Simd128UnaryOp>(op0))
                                    .base
                                    .eq(Simd128UnaryOp::input(unop1).base)
                            {
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if is_splat(*node_group) {
                            let load_transform0 = Operation::try_cast_mut::<
                                Simd128LoadTransformOp,
                                { OperationT::<Simd128LoadTransformOp>::OPCODE as u8 },
                            >(Graph::get_mut(
                                (*this).graph,
                                Simd128UnaryOp::input(Operation::cast::<Simd128UnaryOp>(op0)).base,
                            )) as *const Simd128LoadTransformOp;
                            if !load_transform0.is_null()
                                && matches!(
                                    (*load_transform0).transform_kind,
                                    Simd128LoadTransformOpTransformKind::_8Splat
                                        | Simd128LoadTransformOpTransformKind::_16Splat
                                        | Simd128LoadTransformOpTransformKind::_32Splat
                                        | Simd128LoadTransformOpTransformKind::_64Splat
                                )
                            {
                                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1301i32));
                                    print_f(
                                        c"Added a vector of unary extension with load splat.\n".as_ptr(),
                                        rt::va!(),
                                    );
                                }
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if (*Operation::cast::<Simd128UnaryOp>(op1)).kind
                            == (*Operation::cast::<Simd128UnaryOp>(op0)).kind
                        {
                            let force_pack_type: ForcePackType =
                                if node0.eq(node1) { ForcePackType::Splat } else { ForcePackType::General };
                            Self::new_force_pack_node(this, node_group, force_pack_type, recursion_depth)
                                as *mut PackNode
                        } else {
                            std::ptr::null_mut::<PackNode>()
                        }
                    }
                    Simd128UnaryOpKind::I32x4SConvertI16x8Low | Simd128UnaryOpKind::I32x4SConvertI16x8High => {
                        if on == Simd128UnaryOpKind::I32x4SConvertI16x8Low {
                            let unop1 = Operation::try_cast_mut_op_mask_t::<
                                Simd128UnaryOp,
                                { OpMaskT167503724583::VALUE },
                            >(op1) as *const Simd128UnaryOp;
                            if !unop1.is_null()
                                && Simd128UnaryOp::input(Operation::cast::<Simd128UnaryOp>(op0))
                                    .base
                                    .eq(Simd128UnaryOp::input(unop1).base)
                            {
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if is_splat(*node_group) {
                            let load_transform0 = Operation::try_cast_mut::<
                                Simd128LoadTransformOp,
                                { OperationT::<Simd128LoadTransformOp>::OPCODE as u8 },
                            >(Graph::get_mut(
                                (*this).graph,
                                Simd128UnaryOp::input(Operation::cast::<Simd128UnaryOp>(op0)).base,
                            )) as *const Simd128LoadTransformOp;
                            if !load_transform0.is_null()
                                && matches!(
                                    (*load_transform0).transform_kind,
                                    Simd128LoadTransformOpTransformKind::_8Splat
                                        | Simd128LoadTransformOpTransformKind::_16Splat
                                        | Simd128LoadTransformOpTransformKind::_32Splat
                                        | Simd128LoadTransformOpTransformKind::_64Splat
                                )
                            {
                                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1301i32));
                                    print_f(
                                        c"Added a vector of unary extension with load splat.\n".as_ptr(),
                                        rt::va!(),
                                    );
                                }
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if (*Operation::cast::<Simd128UnaryOp>(op1)).kind
                            == (*Operation::cast::<Simd128UnaryOp>(op0)).kind
                        {
                            let force_pack_type: ForcePackType =
                                if node0.eq(node1) { ForcePackType::Splat } else { ForcePackType::General };
                            Self::new_force_pack_node(this, node_group, force_pack_type, recursion_depth)
                                as *mut PackNode
                        } else {
                            std::ptr::null_mut::<PackNode>()
                        }
                    }
                    Simd128UnaryOpKind::I32x4UConvertI16x8Low | Simd128UnaryOpKind::I32x4UConvertI16x8High => {
                        if on == Simd128UnaryOpKind::I32x4UConvertI16x8Low {
                            let unop1 = Operation::try_cast_mut_op_mask_t::<
                                Simd128UnaryOp,
                                { OpMaskT176093659175::VALUE },
                            >(op1) as *const Simd128UnaryOp;
                            if !unop1.is_null()
                                && Simd128UnaryOp::input(Operation::cast::<Simd128UnaryOp>(op0))
                                    .base
                                    .eq(Simd128UnaryOp::input(unop1).base)
                            {
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if is_splat(*node_group) {
                            let load_transform0 = Operation::try_cast_mut::<
                                Simd128LoadTransformOp,
                                { OperationT::<Simd128LoadTransformOp>::OPCODE as u8 },
                            >(Graph::get_mut(
                                (*this).graph,
                                Simd128UnaryOp::input(Operation::cast::<Simd128UnaryOp>(op0)).base,
                            )) as *const Simd128LoadTransformOp;
                            if !load_transform0.is_null()
                                && matches!(
                                    (*load_transform0).transform_kind,
                                    Simd128LoadTransformOpTransformKind::_8Splat
                                        | Simd128LoadTransformOpTransformKind::_16Splat
                                        | Simd128LoadTransformOpTransformKind::_32Splat
                                        | Simd128LoadTransformOpTransformKind::_64Splat
                                )
                            {
                                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1301i32));
                                    print_f(
                                        c"Added a vector of unary extension with load splat.\n".as_ptr(),
                                        rt::va!(),
                                    );
                                }
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if (*Operation::cast::<Simd128UnaryOp>(op1)).kind
                            == (*Operation::cast::<Simd128UnaryOp>(op0)).kind
                        {
                            let force_pack_type: ForcePackType =
                                if node0.eq(node1) { ForcePackType::Splat } else { ForcePackType::General };
                            Self::new_force_pack_node(this, node_group, force_pack_type, recursion_depth)
                                as *mut PackNode
                        } else {
                            std::ptr::null_mut::<PackNode>()
                        }
                    }
                    Simd128UnaryOpKind::I16x8SConvertI8x16Low | Simd128UnaryOpKind::I16x8SConvertI8x16High => {
                        if on == Simd128UnaryOpKind::I16x8SConvertI8x16Low {
                            let unop1 = Operation::try_cast_mut_op_mask_t::<
                                Simd128UnaryOp,
                                { OpMaskT150323855399::VALUE },
                            >(op1) as *const Simd128UnaryOp;
                            if !unop1.is_null()
                                && Simd128UnaryOp::input(Operation::cast::<Simd128UnaryOp>(op0))
                                    .base
                                    .eq(Simd128UnaryOp::input(unop1).base)
                            {
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if is_splat(*node_group) {
                            let load_transform0 = Operation::try_cast_mut::<
                                Simd128LoadTransformOp,
                                { OperationT::<Simd128LoadTransformOp>::OPCODE as u8 },
                            >(Graph::get_mut(
                                (*this).graph,
                                Simd128UnaryOp::input(Operation::cast::<Simd128UnaryOp>(op0)).base,
                            )) as *const Simd128LoadTransformOp;
                            if !load_transform0.is_null()
                                && matches!(
                                    (*load_transform0).transform_kind,
                                    Simd128LoadTransformOpTransformKind::_8Splat
                                        | Simd128LoadTransformOpTransformKind::_16Splat
                                        | Simd128LoadTransformOpTransformKind::_32Splat
                                        | Simd128LoadTransformOpTransformKind::_64Splat
                                )
                            {
                                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1301i32));
                                    print_f(
                                        c"Added a vector of unary extension with load splat.\n".as_ptr(),
                                        rt::va!(),
                                    );
                                }
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if (*Operation::cast::<Simd128UnaryOp>(op1)).kind
                            == (*Operation::cast::<Simd128UnaryOp>(op0)).kind
                        {
                            let force_pack_type: ForcePackType =
                                if node0.eq(node1) { ForcePackType::Splat } else { ForcePackType::General };
                            Self::new_force_pack_node(this, node_group, force_pack_type, recursion_depth)
                                as *mut PackNode
                        } else {
                            std::ptr::null_mut::<PackNode>()
                        }
                    }
                    Simd128UnaryOpKind::I16x8UConvertI8x16Low | Simd128UnaryOpKind::I16x8UConvertI8x16High => {
                        if on == Simd128UnaryOpKind::I16x8UConvertI8x16Low {
                            let unop1 = Operation::try_cast_mut_op_mask_t::<
                                Simd128UnaryOp,
                                { OpMaskT158913789991::VALUE },
                            >(op1) as *const Simd128UnaryOp;
                            if !unop1.is_null()
                                && Simd128UnaryOp::input(Operation::cast::<Simd128UnaryOp>(op0))
                                    .base
                                    .eq(Simd128UnaryOp::input(unop1).base)
                            {
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if is_splat(*node_group) {
                            let load_transform0 = Operation::try_cast_mut::<
                                Simd128LoadTransformOp,
                                { OperationT::<Simd128LoadTransformOp>::OPCODE as u8 },
                            >(Graph::get_mut(
                                (*this).graph,
                                Simd128UnaryOp::input(Operation::cast::<Simd128UnaryOp>(op0)).base,
                            )) as *const Simd128LoadTransformOp;
                            if !load_transform0.is_null()
                                && matches!(
                                    (*load_transform0).transform_kind,
                                    Simd128LoadTransformOpTransformKind::_8Splat
                                        | Simd128LoadTransformOpTransformKind::_16Splat
                                        | Simd128LoadTransformOpTransformKind::_32Splat
                                        | Simd128LoadTransformOpTransformKind::_64Splat
                                )
                            {
                                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1301i32));
                                    print_f(
                                        c"Added a vector of unary extension with load splat.\n".as_ptr(),
                                        rt::va!(),
                                    );
                                }
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if (*Operation::cast::<Simd128UnaryOp>(op1)).kind
                            == (*Operation::cast::<Simd128UnaryOp>(op0)).kind
                        {
                            let force_pack_type: ForcePackType =
                                if node0.eq(node1) { ForcePackType::Splat } else { ForcePackType::General };
                            Self::new_force_pack_node(this, node_group, force_pack_type, recursion_depth)
                                as *mut PackNode
                        } else {
                            std::ptr::null_mut::<PackNode>()
                        }
                    }
                    Simd128UnaryOpKind::S128Not
                    | Simd128UnaryOpKind::I8x16Abs
                    | Simd128UnaryOpKind::I8x16Neg
                    | Simd128UnaryOpKind::I16x8ExtAddPairwiseI8x16S
                    | Simd128UnaryOpKind::I16x8ExtAddPairwiseI8x16U
                    | Simd128UnaryOpKind::I32x4ExtAddPairwiseI16x8S
                    | Simd128UnaryOpKind::I32x4ExtAddPairwiseI16x8U
                    | Simd128UnaryOpKind::I16x8Abs
                    | Simd128UnaryOpKind::I16x8Neg
                    | Simd128UnaryOpKind::I32x4Abs
                    | Simd128UnaryOpKind::I32x4Neg
                    | Simd128UnaryOpKind::F32x4Abs
                    | Simd128UnaryOpKind::F32x4Neg
                    | Simd128UnaryOpKind::F32x4Sqrt
                    | Simd128UnaryOpKind::F64x2Abs
                    | Simd128UnaryOpKind::F64x2Neg
                    | Simd128UnaryOpKind::F64x2Sqrt
                    | Simd128UnaryOpKind::I32x4UConvertF32x4
                    | Simd128UnaryOpKind::I32x4SConvertF32x4
                    | Simd128UnaryOpKind::F32x4UConvertI32x4
                    | Simd128UnaryOpKind::F32x4SConvertI32x4
                    | Simd128UnaryOpKind::I32x4RelaxedTruncF32x4S
                    | Simd128UnaryOpKind::I32x4RelaxedTruncF32x4U
                    | Simd128UnaryOpKind::F32x4Ceil
                    | Simd128UnaryOpKind::F32x4Floor
                    | Simd128UnaryOpKind::F32x4Trunc
                    | Simd128UnaryOpKind::F32x4NearestInt => {
                        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1303i32));
                            print_f(c"Added a vector of Unary\n".as_ptr(), rt::va!());
                        }
                        let pnode =
                            Self::new_pack_node_and_recurse(this, node_group, 0, value_in_count, recursion_depth);
                        pnode
                    }
                    _ => {
                        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1310i32));
                            {
                                rt::temp!(t, basic_string<i8>);
                                print_f(
                                    c"Unsupported Simd128Unary: %s\n".as_ptr(),
                                    rt::va!(<basic_string<i8>>::c_str({
                                        get_simd_opcode_name(t.p(), op0);
                                        t.live()
                                    })),
                                );
                            }
                        }
                        std::ptr::null_mut::<PackNode>()
                    }
                }
            }
            Opcode::Simd128Binop => {
                let binop0 = Operation::cast::<Simd128BinopOp>(op0) as *const Simd128BinopOp;
                let on = (*binop0).kind;
                match on {
                    Simd128BinopOpKind::I16x8ExtMulLowI8x16S | Simd128BinopOpKind::I16x8ExtMulHighI8x16S => {
                        if on == Simd128BinopOpKind::I16x8ExtMulLowI8x16S {
                            let binop1 = Operation::try_cast_mut_op_mask_t::<
                                Simd128BinopOp,
                                { OpMaskT412316860454::VALUE },
                            >(op1) as *const Simd128BinopOp;
                            if !binop1.is_null()
                                && Simd128BinopOp::left(binop0).base.eq(Simd128BinopOp::left(binop1).base)
                                && Simd128BinopOp::right(binop0).base.eq(Simd128BinopOp::right(binop1).base)
                            {
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if (*Operation::cast::<Simd128BinopOp>(op1)).kind == (*binop0).kind {
                            let force_pack_type: ForcePackType =
                                if node0.eq(node1) { ForcePackType::Splat } else { ForcePackType::General };
                            return Self::new_force_pack_node(this, node_group, force_pack_type, recursion_depth)
                                as *mut PackNode;
                        }
                        std::ptr::null_mut::<PackNode>()
                    }
                    Simd128BinopOpKind::I16x8ExtMulLowI8x16U | Simd128BinopOpKind::I16x8ExtMulHighI8x16U => {
                        if on == Simd128BinopOpKind::I16x8ExtMulLowI8x16U {
                            let binop1 = Operation::try_cast_mut_op_mask_t::<
                                Simd128BinopOp,
                                { OpMaskT420906795046::VALUE },
                            >(op1) as *const Simd128BinopOp;
                            if !binop1.is_null()
                                && Simd128BinopOp::left(binop0).base.eq(Simd128BinopOp::left(binop1).base)
                                && Simd128BinopOp::right(binop0).base.eq(Simd128BinopOp::right(binop1).base)
                            {
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if (*Operation::cast::<Simd128BinopOp>(op1)).kind == (*binop0).kind {
                            let force_pack_type: ForcePackType =
                                if node0.eq(node1) { ForcePackType::Splat } else { ForcePackType::General };
                            return Self::new_force_pack_node(this, node_group, force_pack_type, recursion_depth)
                                as *mut PackNode;
                        }
                        std::ptr::null_mut::<PackNode>()
                    }
                    Simd128BinopOpKind::I32x4ExtMulLowI16x8S | Simd128BinopOpKind::I32x4ExtMulHighI16x8S => {
                        if on == Simd128BinopOpKind::I32x4ExtMulLowI16x8S {
                            let binop1 = Operation::try_cast_mut_op_mask_t::<
                                Simd128BinopOp,
                                { OpMaskT429496729638::VALUE },
                            >(op1) as *const Simd128BinopOp;
                            if !binop1.is_null()
                                && Simd128BinopOp::left(binop0).base.eq(Simd128BinopOp::left(binop1).base)
                                && Simd128BinopOp::right(binop0).base.eq(Simd128BinopOp::right(binop1).base)
                            {
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if (*Operation::cast::<Simd128BinopOp>(op1)).kind == (*binop0).kind {
                            let force_pack_type: ForcePackType =
                                if node0.eq(node1) { ForcePackType::Splat } else { ForcePackType::General };
                            return Self::new_force_pack_node(this, node_group, force_pack_type, recursion_depth)
                                as *mut PackNode;
                        }
                        std::ptr::null_mut::<PackNode>()
                    }
                    Simd128BinopOpKind::I32x4ExtMulLowI16x8U | Simd128BinopOpKind::I32x4ExtMulHighI16x8U => {
                        if on == Simd128BinopOpKind::I32x4ExtMulLowI16x8U {
                            let binop1 = Operation::try_cast_mut_op_mask_t::<
                                Simd128BinopOp,
                                { OpMaskT438086664230::VALUE },
                            >(op1) as *const Simd128BinopOp;
                            if !binop1.is_null()
                                && Simd128BinopOp::left(binop0).base.eq(Simd128BinopOp::left(binop1).base)
                                && Simd128BinopOp::right(binop0).base.eq(Simd128BinopOp::right(binop1).base)
                            {
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if (*Operation::cast::<Simd128BinopOp>(op1)).kind == (*binop0).kind {
                            let force_pack_type: ForcePackType =
                                if node0.eq(node1) { ForcePackType::Splat } else { ForcePackType::General };
                            return Self::new_force_pack_node(this, node_group, force_pack_type, recursion_depth)
                                as *mut PackNode;
                        }
                        std::ptr::null_mut::<PackNode>()
                    }
                    Simd128BinopOpKind::I64x2ExtMulLowI32x4S | Simd128BinopOpKind::I64x2ExtMulHighI32x4S => {
                        if on == Simd128BinopOpKind::I64x2ExtMulLowI32x4S {
                            let binop1 = Operation::try_cast_mut_op_mask_t::<
                                Simd128BinopOp,
                                { OpMaskT446676598822::VALUE },
                            >(op1) as *const Simd128BinopOp;
                            if !binop1.is_null()
                                && Simd128BinopOp::left(binop0).base.eq(Simd128BinopOp::left(binop1).base)
                                && Simd128BinopOp::right(binop0).base.eq(Simd128BinopOp::right(binop1).base)
                            {
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if (*Operation::cast::<Simd128BinopOp>(op1)).kind == (*binop0).kind {
                            let force_pack_type: ForcePackType =
                                if node0.eq(node1) { ForcePackType::Splat } else { ForcePackType::General };
                            return Self::new_force_pack_node(this, node_group, force_pack_type, recursion_depth)
                                as *mut PackNode;
                        }
                        std::ptr::null_mut::<PackNode>()
                    }
                    Simd128BinopOpKind::I64x2ExtMulLowI32x4U | Simd128BinopOpKind::I64x2ExtMulHighI32x4U => {
                        if on == Simd128BinopOpKind::I64x2ExtMulLowI32x4U {
                            let binop1 = Operation::try_cast_mut_op_mask_t::<
                                Simd128BinopOp,
                                { OpMaskT455266533414::VALUE },
                            >(op1) as *const Simd128BinopOp;
                            if !binop1.is_null()
                                && Simd128BinopOp::left(binop0).base.eq(Simd128BinopOp::left(binop1).base)
                                && Simd128BinopOp::right(binop0).base.eq(Simd128BinopOp::right(binop1).base)
                            {
                                return Self::new_pack_node(this, node_group);
                            }
                        }
                        if (*Operation::cast::<Simd128BinopOp>(op1)).kind == (*binop0).kind {
                            let force_pack_type: ForcePackType =
                                if node0.eq(node1) { ForcePackType::Splat } else { ForcePackType::General };
                            return Self::new_force_pack_node(this, node_group, force_pack_type, recursion_depth)
                                as *mut PackNode;
                        }
                        std::ptr::null_mut::<PackNode>()
                    }
                    Simd128BinopOpKind::I8x16Eq
                    | Simd128BinopOpKind::I8x16Ne
                    | Simd128BinopOpKind::I8x16GtS
                    | Simd128BinopOpKind::I8x16GtU
                    | Simd128BinopOpKind::I8x16GeS
                    | Simd128BinopOpKind::I8x16GeU
                    | Simd128BinopOpKind::I16x8Eq
                    | Simd128BinopOpKind::I16x8Ne
                    | Simd128BinopOpKind::I16x8GtS
                    | Simd128BinopOpKind::I16x8GtU
                    | Simd128BinopOpKind::I16x8GeS
                    | Simd128BinopOpKind::I16x8GeU
                    | Simd128BinopOpKind::I32x4Eq
                    | Simd128BinopOpKind::I32x4Ne
                    | Simd128BinopOpKind::I32x4GtS
                    | Simd128BinopOpKind::I32x4GtU
                    | Simd128BinopOpKind::I32x4GeS
                    | Simd128BinopOpKind::I32x4GeU
                    | Simd128BinopOpKind::F32x4Eq
                    | Simd128BinopOpKind::F32x4Ne
                    | Simd128BinopOpKind::F32x4Lt
                    | Simd128BinopOpKind::F32x4Le
                    | Simd128BinopOpKind::F64x2Eq
                    | Simd128BinopOpKind::F64x2Ne
                    | Simd128BinopOpKind::F64x2Lt
                    | Simd128BinopOpKind::F64x2Le
                    | Simd128BinopOpKind::S128And
                    | Simd128BinopOpKind::S128AndNot
                    | Simd128BinopOpKind::S128Or
                    | Simd128BinopOpKind::S128Xor
                    | Simd128BinopOpKind::I8x16SConvertI16x8
                    | Simd128BinopOpKind::I8x16UConvertI16x8
                    | Simd128BinopOpKind::I8x16Add
                    | Simd128BinopOpKind::I8x16AddSatS
                    | Simd128BinopOpKind::I8x16AddSatU
                    | Simd128BinopOpKind::I8x16Sub
                    | Simd128BinopOpKind::I8x16SubSatS
                    | Simd128BinopOpKind::I8x16SubSatU
                    | Simd128BinopOpKind::I8x16MinS
                    | Simd128BinopOpKind::I8x16MinU
                    | Simd128BinopOpKind::I8x16MaxS
                    | Simd128BinopOpKind::I8x16MaxU
                    | Simd128BinopOpKind::I8x16RoundingAverageU
                    | Simd128BinopOpKind::I16x8SConvertI32x4
                    | Simd128BinopOpKind::I16x8UConvertI32x4
                    | Simd128BinopOpKind::I16x8Add
                    | Simd128BinopOpKind::I16x8AddSatS
                    | Simd128BinopOpKind::I16x8AddSatU
                    | Simd128BinopOpKind::I16x8Sub
                    | Simd128BinopOpKind::I16x8SubSatS
                    | Simd128BinopOpKind::I16x8SubSatU
                    | Simd128BinopOpKind::I16x8Mul
                    | Simd128BinopOpKind::I16x8MinS
                    | Simd128BinopOpKind::I16x8MinU
                    | Simd128BinopOpKind::I16x8MaxS
                    | Simd128BinopOpKind::I16x8MaxU
                    | Simd128BinopOpKind::I16x8RoundingAverageU
                    | Simd128BinopOpKind::I32x4Add
                    | Simd128BinopOpKind::I32x4Sub
                    | Simd128BinopOpKind::I32x4Mul
                    | Simd128BinopOpKind::I32x4MinS
                    | Simd128BinopOpKind::I32x4MinU
                    | Simd128BinopOpKind::I32x4MaxS
                    | Simd128BinopOpKind::I32x4MaxU
                    | Simd128BinopOpKind::I32x4DotI16x8S
                    | Simd128BinopOpKind::I64x2Add
                    | Simd128BinopOpKind::I64x2Sub
                    | Simd128BinopOpKind::I64x2Mul
                    | Simd128BinopOpKind::I64x2Eq
                    | Simd128BinopOpKind::I64x2Ne
                    | Simd128BinopOpKind::I64x2GtS
                    | Simd128BinopOpKind::I64x2GeS
                    | Simd128BinopOpKind::F32x4Add
                    | Simd128BinopOpKind::F32x4Sub
                    | Simd128BinopOpKind::F32x4Mul
                    | Simd128BinopOpKind::F32x4Div
                    | Simd128BinopOpKind::F32x4Min
                    | Simd128BinopOpKind::F32x4Max
                    | Simd128BinopOpKind::F32x4Pmin
                    | Simd128BinopOpKind::F32x4Pmax
                    | Simd128BinopOpKind::F64x2Add
                    | Simd128BinopOpKind::F64x2Sub
                    | Simd128BinopOpKind::F64x2Mul
                    | Simd128BinopOpKind::F64x2Div
                    | Simd128BinopOpKind::F64x2Min
                    | Simd128BinopOpKind::F64x2Max
                    | Simd128BinopOpKind::F64x2Pmin
                    | Simd128BinopOpKind::F64x2Pmax
                    | Simd128BinopOpKind::F32x4RelaxedMin
                    | Simd128BinopOpKind::F32x4RelaxedMax
                    | Simd128BinopOpKind::F64x2RelaxedMin
                    | Simd128BinopOpKind::F64x2RelaxedMax
                    | Simd128BinopOpKind::I16x8DotI8x16I7x16S => {
                        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1345i32));
                            print_f(c"Added a vector of Binop\n".as_ptr(), rt::va!());
                        }
                        let pnode = Self::new_commutative_pack_node_and_recurse(this, node_group, recursion_depth);
                        pnode
                    }
                    _ => {
                        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1354i32));
                            {
                                rt::temp!(t, basic_string<i8>);
                                print_f(
                                    c"Unsupported Simd128Binop: %s\n".as_ptr(),
                                    rt::va!(<basic_string<i8>>::c_str({
                                        get_simd_opcode_name(t.p(), op0);
                                        t.live()
                                    })),
                                );
                            }
                        }
                        std::ptr::null_mut::<PackNode>()
                    }
                }
            }
            Opcode::Simd128Shift => {
                let shift_op0 = Operation::cast::<Simd128ShiftOp>(op0);
                let shift_op1 = Operation::cast::<Simd128ShiftOp>(op1);
                if Self::is_equal(this, Simd128ShiftOp::shift(shift_op0).base, Simd128ShiftOp::shift(shift_op1).base) {
                    match (*shift_op0).kind {
                        Simd128ShiftOpKind::I16x8Shl
                        | Simd128ShiftOpKind::I16x8ShrS
                        | Simd128ShiftOpKind::I16x8ShrU
                        | Simd128ShiftOpKind::I32x4Shl
                        | Simd128ShiftOpKind::I32x4ShrS
                        | Simd128ShiftOpKind::I32x4ShrU
                        | Simd128ShiftOpKind::I64x2Shl
                        | Simd128ShiftOpKind::I64x2ShrU => {
                            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1367i32));
                                print_f(c"Added a vector of Shift op.\n".as_ptr(), rt::va!());
                            }
                            // We've already checked that the "shift by" input of both shifts is
                            // the same, and we'll only pack the 1st input of the shifts
                            // together anyways (since on both Simd128 and Simd256, the "shift
                            // by" input of shifts is a Word32). Thus we only need to check the
                            // 1st input of the shift when recursing.
                            let shift_value_in_count: i32 = 1;
                            let pnode = Self::new_pack_node_and_recurse(
                                this,
                                node_group,
                                0,
                                shift_value_in_count as usize,
                                recursion_depth,
                            );
                            return pnode;
                        }
                        _ => {
                            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1381i32));
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    print_f(
                                        c"Unsupported Simd128ShiftOp: %s\n".as_ptr(),
                                        rt::va!(<basic_string<i8>>::c_str({
                                            get_simd_opcode_name(t.p(), op0);
                                            t.live()
                                        })),
                                    );
                                }
                            }
                            return std::ptr::null_mut::<PackNode>();
                        }
                    }
                }
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1386i32));
                    print_f(c"Failed due to different shift amounts!\n".as_ptr(), rt::va!());
                }
                std::ptr::null_mut::<PackNode>()
            }
            Opcode::Simd128Ternary => match (*Operation::cast::<Simd128TernaryOp>(op0)).kind {
                Simd128TernaryOpKind::S128Select
                | Simd128TernaryOpKind::F32x4Qfma
                | Simd128TernaryOpKind::F32x4Qfms
                | Simd128TernaryOpKind::F64x2Qfma
                | Simd128TernaryOpKind::F64x2Qfms
                | Simd128TernaryOpKind::I8x16RelaxedLaneSelect
                | Simd128TernaryOpKind::I16x8RelaxedLaneSelect
                | Simd128TernaryOpKind::I32x4RelaxedLaneSelect
                | Simd128TernaryOpKind::I64x2RelaxedLaneSelect
                | Simd128TernaryOpKind::I32x4DotI8x16I7x16AddS => {
                    if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                        print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1393i32));
                        print_f(c"Added a vector of Ternary\n".as_ptr(), rt::va!());
                    }
                    let pnode = Self::new_pack_node_and_recurse(this, node_group, 0, value_in_count, recursion_depth);
                    pnode
                }
                _ => {
                    if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                        print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1401i32));
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_f(
                                c"Unsupported Simd128Ternary: %s\n".as_ptr(),
                                rt::va!(<basic_string<i8>>::c_str({
                                    get_simd_opcode_name(t.p(), op0);
                                    t.live()
                                })),
                            );
                        }
                    }
                    std::ptr::null_mut::<PackNode>()
                }
            },
            Opcode::Simd128Splat => {
                if !Self::is_equal(this, Operation::input(op0, 0), Operation::input(op1, 0)) {
                    if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                        print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1409i32));
                        print_f(c"Failed due to different splat input!\n".as_ptr(), rt::va!());
                    }
                    return std::ptr::null_mut::<PackNode>();
                }
                let pnode = Self::new_pack_node(this, node_group);
                pnode
            }
            Opcode::Simd128Shuffle => {
                let shuffle_op0 = Operation::cast::<Simd128ShuffleOp>(op0) as *const Simd128ShuffleOp;
                let shuffle_op1 = Operation::cast::<Simd128ShuffleOp>(op1) as *const Simd128ShuffleOp;
                if !matches!((*shuffle_op0).kind, Simd128ShuffleOpKind::I8x16)
                    || !matches!((*shuffle_op1).kind, Simd128ShuffleOpKind::I8x16)
                {
                    if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                        print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1421i32));
                        print_f(c"Failed due to unsupported Simd128Shuffle op kind!\n".as_ptr(), rt::va!());
                    }
                    return std::ptr::null_mut::<PackNode>();
                }
                // simd128_shuffle has no side effects, so emitting the vector
                // load-transform at the load's position (earlier in the program) is safe.
                // We pack shuffles only if it can match specific patterns. We should
                // avoid packing general shuffles because it will cause regression.
                let shuffle0 = array::<u8, 16>::data_const(&raw const (*shuffle_op0).shuffle);
                let shuffle1 = array::<u8, 16>::data_const(&raw const (*shuffle_op1).shuffle);
                if compare_chars_equal::<u8, u8>(shuffle0, shuffle1, SIMD128_SIZE as usize) {
                    if is_splat(*node_group) {
                        // Check if the shuffle can be replaced by a loadsplat.
                        // Take load32splat as an example:
                        // 1. Param0  # be used as load base
                        // 2. Param1  # be used as load index
                        // 3. Param2  # be used as store base
                        // 4. Param3  # be used as store index
                        // 5. Load128(base, index, offset=0)
                        // 6. AnyOp
                        // 7. Shuffle32x4 (1,2, [2,2,2,2])
                        // 8. Store128(3,4,7, offset=0)
                        // 9. Store128(3,4,7, offset=16)
                        //
                        // We can replace the load128 and shuffle with a loadsplat32:
                        // 1. Param0  # be used as load base
                        // 2. Param1  # be used as load index
                        // 3. Param2  # be used as store base
                        // 4. Param3  # be used as store index
                        // 5. Load32Splat256(base, index, offset=4)
                        // 6. Store256(3,4,7,offset=0)
                        let mut index: i32 = 0;
                        if SimdShuffle::try_match_splat::<4, 4>(shuffle0, &raw mut index)
                            && matches!(
                                (*Graph::get_mut((*this).graph, Operation::input(op0, (index >> 2) as usize))).opcode,
                                Opcode::Load
                            )
                        {
                            let load_index = Operation::input(op0, (index >> 2) as usize);
                            // The vector load-transform is emitted when the reducer visits
                            // the load itself (see WasmRevecReducer::REDUCE_INPUT_GRAPH
                            // (Load)), not when it visits the shuffle, so it can never be
                            // reordered past an intervening store. This is only sound if
                            // the load and the shuffle are reduced in the same relative
                            // order as they appear here, which requires them to be in the
                            // same block.
                            if Graph::block_index_of((*this).graph, load_index)
                                .ne(Graph::block_index_of((*this).graph, node0))
                            {
                                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1468i32));
                                    print_f(
                                        c"Load and shuffle are not in the same block for k32Splat\n".as_ptr(),
                                        rt::va!(),
                                    );
                                }
                                return std::ptr::null_mut::<PackNode>();
                            }
                            let pnode =
                                Self::new_shuffle_pack_node(this, node_group, SpecificInfoKind::S256Load32Transform);
                            SpecificInfo::set_splat_index(ShufflePackNode::info(pnode), index as u8);
                            Self::add_load_to_shuffle_pack_node(this, load_index, pnode);
                            return pnode as *mut PackNode;
                        } else if SimdShuffle::try_match_splat_2(shuffle0, &raw mut index)
                            && matches!(
                                (*Graph::get_mut((*this).graph, Operation::input(op0, (index >> 1) as usize))).opcode,
                                Opcode::Load
                            )
                        {
                            let load_index = Operation::input(op0, (index >> 1) as usize);
                            // The vector load-transform is emitted when the reducer visits
                            // the load itself (see WasmRevecReducer::REDUCE_INPUT_GRAPH
                            // (Load)), not when it visits the shuffle, so it can never be
                            // reordered past an intervening store. This is only sound if
                            // the load and the shuffle are reduced in the same relative
                            // order as they appear here, which requires them to be in the
                            // same block.
                            if Graph::block_index_of((*this).graph, load_index)
                                .ne(Graph::block_index_of((*this).graph, node0))
                            {
                                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1492i32));
                                    print_f(
                                        c"Load and shuffle are not in the same block for k64Splat\n".as_ptr(),
                                        rt::va!(),
                                    );
                                }
                                return std::ptr::null_mut::<PackNode>();
                            }
                            let pnode =
                                Self::new_shuffle_pack_node(this, node_group, SpecificInfoKind::S256Load64Transform);
                            SpecificInfo::set_splat_index(ShufflePackNode::info(pnode), index as u8);
                            Self::add_load_to_shuffle_pack_node(this, load_index, pnode);
                            return pnode as *mut PackNode;
                        }
                    }
                    let pnode = Self::x64_try_match256_shuffle(this, node_group, shuffle0, shuffle1);
                    if !pnode.is_null() {
                        for i in 0..value_in_count {
                            let operands = NodeGroup::new(
                                Operation::input(Graph::get_mut((*this).graph, (*node_group).index(0)), i),
                                Operation::input(Graph::get_mut((*this).graph, (*node_group).index(1)), i),
                            );
                            let child =
                                Self::build_tree_rec(this, &raw const operands, recursion_depth.wrapping_add(1));
                            if child.is_null() {
                                return std::ptr::null_mut::<PackNode>();
                            }
                            PackNode::set_operand(pnode as *mut PackNode, i, child);
                        }
                        return pnode as *mut PackNode;
                    }
                    if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                        print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1520i32));
                        print_f(c"Unsupported Simd128Shuffle\n".as_ptr(), rt::va!());
                    }
                    std::ptr::null_mut::<PackNode>()
                } else {
                    Self::try256_shuffle_match_load8x8_u(this, node_group, shuffle0, shuffle1) as *mut PackNode
                }
            }
            Opcode::Simd128ReplaceLane => {
                let mut info = ExtendIntToF32x4Info::new();
                if Self::try_match_extend_int_to_f32x4(this, node_group, &raw mut info) {
                    if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                        print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"BuildTreeRec".as_ptr(), 1530i32));
                        print_f(c"Match extend i8x4/i16x4 to f32x4\n".as_ptr(), rt::va!());
                    }
                    let p = Self::new_bundle_pack_node(
                        this,
                        node_group,
                        info.extend_from,
                        info.start_lane as i8,
                        info.lane_size,
                        info.is_sign_extract,
                        info.is_sign_convert,
                    ) as *mut PackNode;
                    return p;
                }
                Self::new_force_pack_node(
                    this,
                    node_group,
                    if node0.eq(node1) { ForcePackType::Splat } else { ForcePackType::General },
                    recursion_depth,
                ) as *mut PackNode
            }
            _ => unreachable!(),
        }
    }
}

impl WasmRevecAnalyzer {
    pub unsafe fn merge_slp_tree(this: *mut Self, slp_tree: *mut SLPTree) {
        // We ensured the SLP trees are mergable when build_tree_rec.
        let range = SLPTree::get_intersect_node_mapping(slp_tree);
        let mut begin = UnorderedMapPackNodePtrZoneVector::begin(range as *mut UnorderedMapPackNodePtrZoneVector);
        let end = UnorderedMapPackNodePtrZoneVector::end(range as *mut UnorderedMapPackNodePtrZoneVector);
        while !eq::<OpIndex, ZoneVector<*mut PackNode>>(begin, end) {
            let entry = begin.deref() as *const PairOpIndexConstPackNode;
            let mut it = UnorderedMapPackNodePtrZoneVector::find(
                &raw mut (*this).revectorizable_intersect_node.base,
                &raw const (*entry).first,
            );
            if eq::<OpIndex, ZoneVector<*mut PackNode>>(
                it,
                UnorderedMapPackNodePtrZoneVector::end(&raw mut (*this).revectorizable_intersect_node.base),
            ) {
                let mut t = ZoneVector::<*mut PackNode>::new((*this).phase_zone);
                let t_2 = UnorderedMapPackNodePtrZoneVector::emplace::<*const OpIndex, ZoneVector<*mut PackNode>>(
                    &raw mut (*this).revectorizable_intersect_node.base,
                    &raw const (*entry).first,
                    &raw mut t,
                );
                it = t_2.first;
                let result = t_2.second;
            }
            let intersect_pnodes = &raw mut (*it.arrow()).second;
            ZoneVector::<*mut PackNode>::insert_ptr(
                intersect_pnodes,
                ZoneVector::<*mut PackNode>::end(intersect_pnodes),
                ZoneVector::<*mut PackNode>::begin_const(&raw const (*entry).second),
                ZoneVector::<*mut PackNode>::end_const(&raw const (*entry).second),
            );
            __hash_map_iterator::<HashIteratorOpIndexHashValueTypeHashNodePtr>::inc(&raw mut begin);
        }
        // Different SLPTrees (rooted at different store seeds) can independently
        // match distinct shuffle patterns that share the same underlying load, so
        // accumulate into the existing vector rather than dropping on key
        // collision (as a plain unordered_map::merge would).
        let range_2 = SLPTree::get_load_to_shuffle_pack_nodes_mapping(slp_tree);
        let mut begin_2 = UnorderedMapShufflePackNode::begin(range_2 as *mut UnorderedMapShufflePackNode);
        let end_2 = UnorderedMapShufflePackNode::end(range_2 as *mut UnorderedMapShufflePackNode);
        while !eq::<OpIndex, ZoneVector<*mut ShufflePackNode>>(begin_2, end_2) {
            let entry = begin_2.deref() as *const PairOpIndexConstShufflePackNode;
            let mut it = UnorderedMapShufflePackNode::find(
                &raw mut (*this).revectorizable_load_shuffle_node.base,
                &raw const (*entry).first,
            );
            if eq::<OpIndex, ZoneVector<*mut ShufflePackNode>>(
                it,
                UnorderedMapShufflePackNode::end(&raw mut (*this).revectorizable_load_shuffle_node.base),
            ) {
                let mut t = ZoneVector::<*mut ShufflePackNode>::new((*this).phase_zone);
                let t_2 = UnorderedMapShufflePackNode::emplace::<*const OpIndex, ZoneVector<*mut ShufflePackNode>>(
                    &raw mut (*this).revectorizable_load_shuffle_node.base,
                    &raw const (*entry).first,
                    &raw mut t,
                );
                it = t_2.first;
                let result = t_2.second;
            }
            let shuffle_pnodes = &raw mut (*it.arrow()).second;
            ZoneVector::<*mut ShufflePackNode>::insert_ptr(
                shuffle_pnodes,
                ZoneVector::<*mut ShufflePackNode>::end(shuffle_pnodes),
                ZoneVector::<*mut ShufflePackNode>::begin_const(&raw const (*entry).second),
                ZoneVector::<*mut ShufflePackNode>::end_const(&raw const (*entry).second),
            );
            __hash_map_iterator::<HashIteratorOpIndexHashValueTypeHashNodePtr_2>::inc(&raw mut begin_2);
        }
        UnorderedMapPackNodePtr::merge(
            &raw mut (*this).revectorizable_node.base,
            SLPTree::get_node_mapping(slp_tree) as *mut UnorderedMapPackNodePtr,
        );
        UnorderedSetOpIndexOpIndexZoneAllocator::merge(
            &raw mut (*this).reorder_inputs.base,
            SLPTree::get_reorder_inputs(slp_tree) as *mut UnorderedSetOpIndexOpIndexZoneAllocator,
        );
    }

    pub unsafe fn is_supported_reduce_seed(this: *mut Self, op: *const Operation) -> bool {
        if !Operation::is::<{ OperationT::<Simd128BinopOp>::OPCODE as u8 }>(op) {
            return false;
        }
        match (*Operation::cast_const::<Simd128BinopOp>(op)).kind {
            Simd128BinopOpKind::I64x2Add
            | Simd128BinopOpKind::I32x4Add
            | Simd128BinopOpKind::I8x16Add
            | Simd128BinopOpKind::I16x8AddSatS
            | Simd128BinopOpKind::I16x8AddSatU
            | Simd128BinopOpKind::I8x16AddSatS
            | Simd128BinopOpKind::I8x16AddSatU
            | Simd128BinopOpKind::I16x8SConvertI32x4
            | Simd128BinopOpKind::I16x8UConvertI32x4
            | Simd128BinopOpKind::I8x16SConvertI16x8
            | Simd128BinopOpKind::I8x16UConvertI16x8 => true,
            _ => false,
        }
    }

    pub unsafe fn process_block(this: *mut Self, block: *const Block) {
        rt::object!(simd128_stores = ZoneSetStoreOp::construct((*this).phase_zone));
        let range = reversed_iterator_range::<
            *const iterator_range<OperationIterator<*mut Graph>>,
            OperationIterator<*mut Graph>,
        >(&Graph::operations((*this).graph, block));
        let mut begin = IteratorRangeOperationOperation::begin_2(&raw const range);
        let end = IteratorRangeOperationOperation::end_2(&raw const range);
        while ne_operation::<*mut Graph>(begin, end) {
            let op = begin.deref_7::<*mut Operation>() as *const Operation;
            if is_simd128_operation(op) {
                (*this).simd128_op_count = (*this).simd128_op_count.wrapping_add(1);
            }
            let store_op = Operation::try_cast::<StoreOp, { OperationT::<StoreOp>::OPCODE as u8 }>(op);
            if !store_op.is_null() {
                if eq_memory_representation((*store_op).stored_rep, MemoryRepresentation::simd128()) {
                    let info = StoreLoadInfo::<StoreOp>::new((*this).graph, store_op);
                    if StoreLoadInfo::<StoreOp>::is_valid(&raw const info) {
                        SetStoreOp::insert_6(simd128_stores as *mut SetStoreOp, &raw const info);
                    }
                }
            }
            // Try to find reduce op which can be used as revec seeds.
            if Self::is_supported_reduce_seed(this, op) {
                let binop = Operation::cast_const::<Simd128BinopOp>(op);
                let left_index = Simd128BinopOp::left(binop);
                let right_index = Simd128BinopOp::right(binop);
                let left_op = Graph::get_mut((*this).graph, left_index.base) as *const Operation;
                let right_op = Graph::get_mut((*this).graph, right_index.base) as *const Operation;
                if left_index.base.ne(right_index.base)
                    && (*left_op).opcode == (*right_op).opcode
                    && is_supported_same_simd128_op_kind(left_op, right_op)
                {
                    ZoneVectorOpIndexPairOpIndex::push_back_move_3(
                        &raw mut (*this).reduce_seeds,
                        &mut pair::<OpIndex, OpIndex>::with_u1_simd128(left_index, right_index),
                    );
                }
            }
            reverse_iterator::<OperationIterator<*mut Graph>>::inc(&raw mut begin);
        }
        if SetStoreOp::size(simd128_stores as *const SetStoreOp) >= 2 {
            let mut it = next::<TreeConstIteratorStoreOp>(
                SetStoreOp::cbegin::<TreeNodeStoreOp>(simd128_stores as *const SetStoreOp),
                1,
            );
            let end = SetStoreOp::cend(simd128_stores as *const SetStoreOp);
            while ne_tree_const_iterator::<StoreLoadInfo<StoreOp>, TreeNodeStoreOp>(it, end) {
                let info0 =
                    TreeConstIteratorStoreOp::deref::<StoreLoadInfo<StoreOp>>(&prev::<TreeConstIteratorStoreOp>(it));
                let info1 = TreeConstIteratorStoreOp::deref::<StoreLoadInfo<StoreOp>>(&raw const it);
                let mut diff = StoreLoadInfo::<StoreOp>::sub(info1, info0);
                if OptionalStorageBaseOffsetDiff::has_value_3(&raw const diff.base.base.base.base.base) {
                    let value = *optional::<OffsetDiff>::value_mut_2(&raw mut diff);
                    if value.eq(SIMD128_SIZE as isize) {
                        ZoneVectorOpIndexPairOpIndex::push_back_move_3(
                            &raw mut (*this).store_seeds,
                            &mut pair::<OpIndex, OpIndex>::with_u1(
                                Graph::index((*this).graph, StoreLoadInfo::<StoreOp>::op(info0) as *const Operation),
                                Graph::index((*this).graph, StoreLoadInfo::<StoreOp>::op(info1) as *const Operation),
                            ),
                        );
                        if distance_tree_const_iterator::<StoreLoadInfo<StoreOp>, TreeNodeStoreOp>(it, end) < 2 {
                            break;
                        }
                        advance_store_op(&raw mut it, 2);
                        continue;
                    }
                }
                TreeConstIteratorStoreOp::post_inc(&raw mut it, 0);
            }
        }
    }

    pub unsafe fn run(this: *mut Self) {
        let range = reversed_iterator_range::<iterator_range<DerefPtrIterator<*mut Block>>, DerefPtrIterator<*mut Block>>(
            Graph::blocks((*this).graph),
        );
        let mut begin = range.begin();
        let end = range.end();
        while ne_block::<*mut Block>(begin, end) {
            let block = begin.deref_6();
            Self::process_block(this, block);
            reverse_iterator::<DerefPtrIterator<*mut Block>>::inc(&raw mut begin);
        }
        if ZoneVectorOpIndexPairOpIndex::empty(&raw const (*this).store_seeds)
            && ZoneVectorOpIndexPairOpIndex::empty(&raw const (*this).reduce_seeds)
        {
            if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Run".as_ptr(), 1659i32));
                print_f(c"Empty seed\n".as_ptr(), rt::va!());
            }
            return;
        }
        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            print_f(c"store seeds:\n".as_ptr(), rt::va!());
            for pair in rt::values(
                ZoneVectorOpIndexPairOpIndex::begin(&raw mut (*this).store_seeds),
                ZoneVectorOpIndexPairOpIndex::end(&raw mut (*this).store_seeds),
            ) {
                print_f(c"{\n".as_ptr(), rt::va!());
                print_f(c"#%u ".as_ptr(), rt::va!(pair.first.id()));
                Operation::print(Graph::get_mut((*this).graph, pair.first));
                print_f(c"#%u ".as_ptr(), rt::va!(pair.second.id()));
                Operation::print(Graph::get_mut((*this).graph, pair.second));
                print_f(c"}\n".as_ptr(), rt::va!());
            }
            print_f(c"reduce seeds:\n".as_ptr(), rt::va!());
            for pair in rt::values(
                ZoneVectorOpIndexPairOpIndex::begin(&raw mut (*this).reduce_seeds),
                ZoneVectorOpIndexPairOpIndex::end(&raw mut (*this).reduce_seeds),
            ) {
                print_f(c"{ ".as_ptr(), rt::va!());
                print_f(c"#%u, ".as_ptr(), rt::va!(pair.first.id()));
                print_f(c"#%u ".as_ptr(), rt::va!(pair.second.id()));
                print_f(c"}\n".as_ptr(), rt::va!());
            }
        }
        let mut all_seeds = ZoneVectorOpIndexPairOpIndex::with_first_op_index(
            ZoneVectorOpIndexPairOpIndex::begin(&raw mut (*this).store_seeds),
            ZoneVectorOpIndexPairOpIndex::end(&raw mut (*this).store_seeds),
            (*this).phase_zone,
        );
        ZoneVectorOpIndexPairOpIndex::insert_op_index(
            &raw mut all_seeds,
            ZoneVectorOpIndexPairOpIndex::end(&raw mut all_seeds),
            ZoneVectorOpIndexPairOpIndex::begin(&raw mut (*this).reduce_seeds),
            ZoneVectorOpIndexPairOpIndex::end(&raw mut (*this).reduce_seeds),
        );
        for pair in rt::values(
            ZoneVectorOpIndexPairOpIndex::begin(&raw mut all_seeds),
            ZoneVectorOpIndexPairOpIndex::end(&raw mut all_seeds),
        ) {
            let roots = NodeGroup::new(pair.first, pair.second);
            rt::object!(slp_tree = SLPTree::construct((*this).graph, this, (*this).phase_zone));
            let root = SLPTree::build_tree(slp_tree, &raw const roots);
            if root.is_null() {
                if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                    print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Run".as_ptr(), 1692i32));
                    print_f(c"Building SLP tree failed!\n".as_ptr(), rt::va!());
                }
                continue;
            }
            SLPTree::print(slp_tree, c"After tree building".as_ptr());
            Self::merge_slp_tree(this, slp_tree);
        }
        if UnorderedMapPackNodePtr::empty(&raw const (*this).revectorizable_node.base) {
            return;
        }
        (*this).use_map = Zone::make_simd128_use_map((*this).phase_zone, (*this).graph, (*this).phase_zone);
        if Self::decide_vectorize(this) {
            (*this).should_reduce = true;
            let mut begin_2 = UnorderedMapPackNodePtr::begin(&raw mut (*this).revectorizable_node.base);
            let end_2 = UnorderedMapPackNodePtr::end(&raw mut (*this).revectorizable_node.base);
            while !eq::<OpIndex, *mut PackNode>(begin_2, end_2) {
                let entry = begin_2.deref() as *const pair<OpIndex, *mut PackNode>;
                // Force-packed and intersect nodes still execute as two SIMD128
                // operations plus a simd_pack128_to256, so they are not combined into a
                // SIMD256 operation and must not count towards the conversion ratio.
                if !PackNode::is_force_packing((*entry).second) {
                    (*this).revectorized_simd128_count = (*this).revectorized_simd128_count.wrapping_add(1);
                }
                __hash_map_iterator::<__hash_iterator<*mut HashNodePackNode>>::inc(&raw mut begin_2);
            }
            Self::print(this, c"Decided to vectorize".as_ptr());
        }
    }

    pub unsafe fn decide_vectorize(this: *mut Self) -> bool {
        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"DecideVectorize".as_ptr(), 1716i32));
            print_f(c"Entering\n".as_ptr(), rt::va!());
        }
        let mut save: i32 = 0;
        let mut cost: i32 = 0;
        for_each::<WasmRevecAnalyzerDecideVectorizeClosure_2>(
            WasmRevecAnalyzerDecideVectorizeClosure_2 { this_: this, save: &raw mut save, cost: &raw mut cost },
            &raw const (*this).revectorizable_node,
        );
        // Note: {cost += revectorizable_intersect_node.size()} would have
        // different behavior, because the map contains vectors, and {ForEach}
        // iterates over those vectors' elements.
        for_each_2::<WasmRevecAnalyzerDecideVectorizeClosure>(
            WasmRevecAnalyzerDecideVectorizeClosure { cost: &raw mut cost },
            &raw const (*this).revectorizable_intersect_node,
        );
        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"DecideVectorize".as_ptr(), 1781i32));
            print_f(c"Save: %d, cost: %d\n".as_ptr(), rt::va!(save, cost));
        }
        save > cost
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRevecAnalyzerDecideVectorizeClosure_2 {
    pub this_: *mut WasmRevecAnalyzer,
    pub save: *mut i32,
    pub cost: *mut i32,
}

impl WasmRevecAnalyzerDecideVectorizeClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, pnode: *const PackNode) {
        let nodes = PackNode::nodes(pnode);
        // An additional store is emitted in case of OOB trap at the higher
        // 128-bit address. Thus we don't save anything if the store at lower
        // address is executed first. Return directly as we don't need to check
        // external uses for stores.
        if matches!((*Graph::get_mut((*(*this).this_).graph, (*nodes).index(0))).opcode, Opcode::Store) {
            if (*nodes).index(0).gt((*nodes).index(1)) {
                *(*this).save = (*(*this).save).wrapping_add(1);
            }
            return;
        }
        if PackNode::is_force_pack_node(pnode) {
            *(*this).cost = (*(*this).cost).wrapping_add(1);
            return;
        }
        // Splat nodes will not cause a saving as it simply extends itself.
        if !is_splat(*nodes) {
            *(*this).save = (*(*this).save).wrapping_add(1);
        }
        // On x64 platform, we don't emit extract for lane 0 as the source ymm
        // register is an alias for the corresponding xmm register in its lower
        // 128 bits.
        let start: usize = 1;
        let mut i = start;
        while i < (*nodes).size() {
            'next: {
                if i > 0 && (*nodes).index(i).eq((*nodes).index(0)) {
                    break 'next;
                }
                let range = UseMap::uses((*(*this).this_).use_map as *const UseMap, (*nodes).index(i));
                for use_ in rt::values(range.begin(), range.end()) {
                    let use_op = Graph::get_mut((*(*this).this_).graph, use_) as *const Operation;
                    let use_pnode = WasmRevecAnalyzer::get_pack_node((*this).this_, use_) as *const PackNode;
                    // Packed extension unary/binary ops still use SIMD128
                    // inputs that need an extract node.
                    if use_pnode.is_null() || PackNode::is_force_packing(use_pnode) || is_extension_op(use_op) {
                        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
                            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"operator()".as_ptr(), 1759i32));
                            print_f(
                                c"External use edge: (%d:%s) -> (%d:%s)\n".as_ptr(),
                                rt::va!(
                                    use_.id(),
                                    opcode_name((*use_op).opcode),
                                    (*nodes).index(i).id(),
                                    opcode_name((*Graph::get_mut((*(*this).this_).graph, (*nodes).index(i))).opcode)
                                ),
                            );
                        }
                        *(*this).cost = (*(*this).cost).wrapping_add(1);
                        // We only need one Extract node and all other uses can share.
                        break;
                    }
                }
            }
            i += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRevecAnalyzerDecideVectorizeClosure {
    /// We always generate SimdPack128To256Op for IntersectPackNode.
    pub cost: *mut i32,
}

impl WasmRevecAnalyzerDecideVectorizeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, pnode: *const PackNode) {
        // We always generate SimdPack128To256Op for IntersectPackNode.
        *(*this).cost = (*(*this).cost).wrapping_add(1);
    }
}

impl Call for WasmRevecAnalyzerDecideVectorizeClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, pnode: *const PackNode) {
        WasmRevecAnalyzerDecideVectorizeClosure_2::call(this, pnode)
    }
}

impl Call_2 for WasmRevecAnalyzerDecideVectorizeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, pnode: *const PackNode) {
        WasmRevecAnalyzerDecideVectorizeClosure::call(this, pnode)
    }
}

impl WasmRevecAnalyzer {
    pub unsafe fn print(this: *mut Self, info: *const i8) {
        if !(*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            return;
        }
        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Print".as_ptr(), 1790i32));
            print_f(
                c"%s, %zu revectorizable nodes:\n".as_ptr(),
                rt::va!(info, UnorderedMapPackNodePtr::size(&raw const (*this).revectorizable_node.base)),
            );
        }
        for_each::<WasmRevecAnalyzerPrintClosure>(
            WasmRevecAnalyzerPrintClosure { this_: this },
            &raw const (*this).revectorizable_node,
        );
        if (*V8_FLAGS.p()).trace_wasm_revectorize.to_bool() {
            print_f(c"Revec: %s %d: ".as_ptr(), rt::va!(c"Print".as_ptr(), 1794i32));
            print_f(
                c"%s, %zu revectorizable intersect nodes:\n".as_ptr(),
                rt::va!(
                    info,
                    UnorderedMapPackNodePtrZoneVector::size(&raw const (*this).revectorizable_intersect_node.base)
                ),
            );
        }
        for_each_2::<WasmRevecAnalyzerPrintClosure_2>(
            WasmRevecAnalyzerPrintClosure_2 { this_: this },
            &raw const (*this).revectorizable_intersect_node,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRevecAnalyzerPrintClosure {
    pub this_: *mut WasmRevecAnalyzer,
}

impl WasmRevecAnalyzerPrintClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, pnode: *const PackNode) { PackNode::print(pnode, (*(*this).this_).graph); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRevecAnalyzerPrintClosure_2 {
    pub this_: *mut WasmRevecAnalyzer,
}

impl WasmRevecAnalyzerPrintClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, pnode: *const PackNode) { PackNode::print(pnode, (*(*this).this_).graph); }
}

impl Call for WasmRevecAnalyzerPrintClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, pnode: *const PackNode) { WasmRevecAnalyzerPrintClosure::call(this, pnode) }
}

impl Call_2 for WasmRevecAnalyzerPrintClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, pnode: *const PackNode) { WasmRevecAnalyzerPrintClosure_2::call(this, pnode) }
}
