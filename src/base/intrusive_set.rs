// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/intrusive-set.h

use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducer, EmitProjectionReducer_06b8, EmitProjectionReducer_a479, EmitProjectionReducer_cfa1,
    EmitProjectionReducer_e842,
};
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer_be4f;
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer_813f;
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducer_fa49;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationReducer_9dc1, turboshaft_LateLoadEliminationReducer_5058f,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer_e641;
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_c5ed;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{LoopStackCheckElisionReducer, LoopUnrollingReducer_c2d0};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer, MachineOptimizationReducer_4207, MachineOptimizationReducer_de0b,
};
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer_48ed;
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::select_lowering_reducer::{SelectLoweringReducer, SelectLoweringReducer_4c77};
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableKey, SnapshotTableKey_0019, turboshaft_SnapshotTableEntry_13633,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{
    MaybeRedundantStoresTable_GetActiveKeysIndex, StoreStoreEliminationReducer,
};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f;
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer_5b99;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_ed69;
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer_17bd_GetActiveLoopVariablesIndex, VariableReducer_2da5_GetActiveLoopVariablesIndex,
    VariableReducer_44b5_GetActiveLoopVariablesIndex, VariableReducer_60fb_GetActiveLoopVariablesIndex,
    VariableReducer_6376_GetActiveLoopVariablesIndex, VariableReducer_71aa_GetActiveLoopVariablesIndex,
    VariableReducer_GetActiveLoopVariablesIndex, VariableReducer_e806_GetActiveLoopVariablesIndex,
};
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer_50fe;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer_25a5;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecReducer_77c2;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleReducer_c6d1;
use crate::src::zone::zone_containers::{ZoneVector, ZoneVector_Variable};
#[cfg(feature = "builtins")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducer_5904;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducer_1d92, EmitProjectionReducer_31bb, EmitProjectionReducer_3397, EmitProjectionReducer_4497,
    EmitProjectionReducer_5868, EmitProjectionReducer_6235, EmitProjectionReducer_6aec, EmitProjectionReducer_89b7,
    EmitProjectionReducer_a2c5, EmitProjectionReducer_a72d, EmitProjectionReducer_c39a, EmitProjectionReducer_dbf2,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_c194;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer_2c3b_GetActiveLoopVariablesIndex;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_ec23;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSetIndex {
    pub value: usize,
}

impl IntrusiveSetIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::kNotInSet } }

    pub const kNotInSet: usize = usize::MAX;
}

/// A set of pointer-like values (`T`) that point to memory containing the
/// position inside of the set (`IntrusiveSetIndex`), to allow for O(1) insertion
/// and removal without using a hash table. This set is intrusive in the sense
/// that elements need to know their position inside of the set by storing an
/// `IntrusiveSetIndex` somewhere. In particular, all copies of a `T` value
/// should point to the same `IntrusiveSetIndex` instance. `GetIntrusiveSetIndex`
/// has to be a functor that produces `IntrusiveSetIndex&` given a `T`. The
/// reference has to remain valid and refer to the same memory location while the
/// element is in the set and until we finish iterating over the data structure
/// if the element is removed during iteration.
///
/// Add(T):     amortized O(1)
/// Contain(T): O(1)
/// Remove(T):  O(1)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet<T, GetIntrusiveSetIndex> {
    pub elements_: ZoneVector<T>,
    pub index_functor_: GetIntrusiveSetIndex,
}

pub type IntrusiveSet_Variable_2ea6 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<AssertTypesReducer_be4f>,
>;

pub type IntrusiveSet_Variable_fedb = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<BlockInstrumentationReducer_813f>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_999d = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<BranchEliminationReducer<EmitProjectionReducer_a72d>>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_f279 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_2c3b_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_229d = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>,
>;

pub type IntrusiveSet_Variable_cef3 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_17bd_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_94b6 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>,
>;

#[cfg(feature = "builtins")]
pub type IntrusiveSet_Variable_fc91 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_5904>,
>;

pub type IntrusiveSet_Variable_097e = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_cfa1>,
>;

pub type IntrusiveSet_Variable_fdac = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_e842>,
>;

pub type IntrusiveSet_Variable_5ef7 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_06b8>,
>;

pub type IntrusiveSet_Variable_e895 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_a479>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_5e5a = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_dbf2>,
>;

pub type IntrusiveSet_Variable_a0e3 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer<ValueNumberingReducer_ed69>>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_989c = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer<ValueNumberingReducer_c194>>,
>;

pub type IntrusiveSet_Variable_c5c7 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<IfElseCascadeToSwitchReducer_84c6>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_92ed = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>,
>;

pub type IntrusiveSet_Variable_ccff = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LateEscapeAnalysisReducer_fa49>,
>;

pub type IntrusiveSet_Variable_ed50 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_60fb_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_3c00 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<
        turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>,
    >,
>;

pub type IntrusiveSet_Variable_dd68 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_2da5_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_4429 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>,
>;

pub type IntrusiveSet_Variable_e310 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_6376_GetActiveLoopVariablesIndex,
>;

pub type IntrusiveSet_Variable_8604 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopOptimizationReducer_e641>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_ca20 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopPeelingReducer_ec23>,
>;

pub type IntrusiveSet_Variable_3ad2 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopPeelingReducer_c5ed>,
>;

pub type IntrusiveSet_Variable_51f2 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>,
>;

pub type IntrusiveSet_Variable_1c44 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_bb63 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineLoweringReducer<EmitProjectionReducer_4497>>,
>;

pub type IntrusiveSet_Variable_cf3e = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineOptimizationReducer_4207>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_14fb = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineOptimizationReducer<EmitProjectionReducer_c39a>>,
>;

pub type IntrusiveSet_Variable_24a7 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_e806_GetActiveLoopVariablesIndex,
>;

pub type IntrusiveSet_Variable_67ec = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineOptimizationReducer_de0b>,
>;

pub type IntrusiveSet_Variable_9e3d = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MaglevAssertTypesReducer_48ed>,
>;

pub type IntrusiveSet_Variable_a7bd = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_44b5_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_c882 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<SelectLoweringReducer<EmitProjectionReducer_31bb>>,
>;

pub type IntrusiveSet_Variable_5dc6 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<SelectLoweringReducer_4c77>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_43bc = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>,
>;

pub type IntrusiveSet_Variable_89e3 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<TypedOptimizationsReducer_5b99>,
>;

pub type IntrusiveSet_Variable_c7a3 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmInJSInliningReducer_25a5>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_53cb = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>,
>;

pub type IntrusiveSet_Variable_84cd = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>,
>;

pub type IntrusiveSet_Variable_1ba9 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_71aa_GetActiveLoopVariablesIndex,
>;

pub type IntrusiveSet_Variable_5d99 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>,
>;

pub type IntrusiveSet_Variable_2e2e = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmRevecReducer_77c2>,
>;

pub type IntrusiveSet_Variable_e876 = IntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmShuffleReducer_c6d1>,
>;

impl<T: Copy, U: Copy, GetIntrusiveSetIndex: Copy>
    IntrusiveSet<SnapshotTableKey<T, U, turboshaft_SnapshotTableEntry_13633<T, U>>, GetIntrusiveSetIndex>
{
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut ZoneVector<SnapshotTableKey<T, U, turboshaft_SnapshotTableEntry_13633<T, U>>>,
        index_functor: GetIntrusiveSetIndex,
    ) {
        ZoneVector::<SnapshotTableKey<T, U, turboshaft_SnapshotTableEntry_13633<T, U>>>::internal_ctor_T_526a1(
            &raw mut (*this).elements_,
            container,
        );
    }

    /// These iterators are only intended for range-based for loops.
    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> IntrusiveSet_iterator<SnapshotTableKey<T, U, turboshaft_SnapshotTableEntry_13633<T, U>>, GetIntrusiveSetIndex>
    {
        IntrusiveSet_iterator::<SnapshotTableKey<T, U, turboshaft_SnapshotTableEntry_13633<T, U>>, GetIntrusiveSetIndex>::new(this)
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> IntrusiveSet_end_iterator<
        SnapshotTableKey<T, U, turboshaft_SnapshotTableEntry_13633<T, U>>,
        GetIntrusiveSetIndex,
    > {
        IntrusiveSet_end_iterator::<
            SnapshotTableKey<T, U, turboshaft_SnapshotTableEntry_13633<T, U>>,
            GetIntrusiveSetIndex,
        > {
            _empty: 0,
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy>
    IntrusiveSet<
        SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        VariableReducer_GetActiveLoopVariablesIndex<T>,
    >
{
    /// Adding elements while iterating is allowed.
    #[inline]
    pub unsafe fn Add(
        this: *mut Self,
        x: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    ) {
        *Self::Index(this, x) = ZoneVector_Variable::size(&raw const (*this).elements_);
        ZoneVector_Variable::internal_push_back_T_8c5cf(&raw mut (*this).elements_, &raw const x);
    }

    /// Removing while iterating is allowed under very specific circumstances. See
    /// comment on `IntrusiveSet::iterator`.
    #[inline]
    pub unsafe fn Remove(
        this: *mut Self,
        x: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    ) {
        let index = Self::Index(this, x);
        *Self::Index(this, *ZoneVector_Variable::back(&raw mut (*this).elements_)) = *index;
        *ZoneVector_Variable::op_index(&raw mut (*this).elements_, *index) =
            *ZoneVector_Variable::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        ZoneVector_Variable::internal_pop_back_25ff7(&raw mut (*this).elements_);
    }

    #[inline]
    pub unsafe fn Index(
        this: *const Self,
        x: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    ) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex> {
    #[inline]
    pub unsafe fn Add_SnapshotTableKey_0019(this: *mut Self, x: SnapshotTableKey_0019) {
        *Self::Index_SnapshotTableKey_0019(this, x) =
            ZoneVector::<SnapshotTableKey_0019>::size(&raw const (*this).elements_);
        ZoneVector::<SnapshotTableKey_0019>::internal_push_back_T_8c5cf(&raw mut (*this).elements_, &raw const x);
    }

    #[inline]
    pub unsafe fn Remove_SnapshotTableKey_0019(this: *mut Self, x: SnapshotTableKey_0019) {
        let index = Self::Index_SnapshotTableKey_0019(this, x);
        *Self::Index_SnapshotTableKey_0019(
            this,
            *ZoneVector::<SnapshotTableKey_0019>::back(&raw mut (*this).elements_),
        ) = *index;
        *ZoneVector::<SnapshotTableKey_0019>::op_index(&raw mut (*this).elements_, *index) =
            *ZoneVector::<SnapshotTableKey_0019>::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        ZoneVector::<SnapshotTableKey_0019>::internal_pop_back_25ff7(&raw mut (*this).elements_);
    }

    #[inline]
    pub unsafe fn Index_SnapshotTableKey_0019(this: *const Self, x: SnapshotTableKey_0019) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

/// Since C++17, it is possible to have a sentinel end-iterator that is not an
/// iterator itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_end_iterator<T, GetIntrusiveSetIndex> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, GetIntrusiveSetIndex)>,
}

pub type IntrusiveSet_Variable_2ea6_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<AssertTypesReducer_be4f>,
>;

pub type IntrusiveSet_Variable_fedb_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<BlockInstrumentationReducer_813f>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_999d_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<BranchEliminationReducer<EmitProjectionReducer_a72d>>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_f279_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_2c3b_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_229d_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>,
>;

pub type IntrusiveSet_Variable_cef3_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_17bd_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_94b6_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>,
>;

#[cfg(feature = "builtins")]
pub type IntrusiveSet_Variable_fc91_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_5904>,
>;

pub type IntrusiveSet_Variable_097e_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_cfa1>,
>;

pub type IntrusiveSet_Variable_fdac_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_e842>,
>;

pub type IntrusiveSet_Variable_5ef7_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_06b8>,
>;

pub type IntrusiveSet_Variable_e895_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_a479>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_5e5a_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_dbf2>,
>;

pub type IntrusiveSet_Variable_a0e3_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer<ValueNumberingReducer_ed69>>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_989c_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer<ValueNumberingReducer_c194>>,
>;

pub type IntrusiveSet_Variable_c5c7_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<IfElseCascadeToSwitchReducer_84c6>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_92ed_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>,
>;

pub type IntrusiveSet_Variable_ccff_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LateEscapeAnalysisReducer_fa49>,
>;

pub type IntrusiveSet_Variable_ed50_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_60fb_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_3c00_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<
        turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>,
    >,
>;

pub type IntrusiveSet_Variable_dd68_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_2da5_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_4429_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>,
>;

pub type IntrusiveSet_Variable_e310_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_6376_GetActiveLoopVariablesIndex,
>;

pub type IntrusiveSet_Variable_8604_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopOptimizationReducer_e641>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_ca20_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopPeelingReducer_ec23>,
>;

pub type IntrusiveSet_Variable_3ad2_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopPeelingReducer_c5ed>,
>;

pub type IntrusiveSet_Variable_51f2_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>,
>;

pub type IntrusiveSet_Variable_1c44_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_bb63_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineLoweringReducer<EmitProjectionReducer_4497>>,
>;

pub type IntrusiveSet_Variable_cf3e_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineOptimizationReducer_4207>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_14fb_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineOptimizationReducer<EmitProjectionReducer_c39a>>,
>;

pub type IntrusiveSet_Variable_24a7_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_e806_GetActiveLoopVariablesIndex,
>;

pub type IntrusiveSet_Variable_67ec_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineOptimizationReducer_de0b>,
>;

pub type IntrusiveSet_Variable_9e3d_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MaglevAssertTypesReducer_48ed>,
>;

pub type IntrusiveSet_Variable_a7bd_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_44b5_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_c882_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<SelectLoweringReducer<EmitProjectionReducer_31bb>>,
>;

pub type IntrusiveSet_Variable_5dc6_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<SelectLoweringReducer_4c77>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_43bc_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>,
>;

pub type IntrusiveSet_Variable_89e3_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<TypedOptimizationsReducer_5b99>,
>;

pub type IntrusiveSet_Variable_c7a3_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmInJSInliningReducer_25a5>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_53cb_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>,
>;

pub type IntrusiveSet_Variable_84cd_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>,
>;

pub type IntrusiveSet_Variable_1ba9_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_71aa_GetActiveLoopVariablesIndex,
>;

pub type IntrusiveSet_Variable_5d99_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>,
>;

pub type IntrusiveSet_Variable_2e2e_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmRevecReducer_77c2>,
>;

pub type IntrusiveSet_Variable_e876_end_iterator = IntrusiveSet_end_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmShuffleReducer_c6d1>,
>;

/// This iterator supports insertion (newly inserted elements will be visited
/// as part of the iteration) and removal of the current element while
/// iterating. Removing previously visited elements is undefined behavior.
/// ATTENTION! The memory the removed element points to needs to remain alive
/// until the end of the iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_iterator<T, GetIntrusiveSetIndex> {
    pub set_: *const IntrusiveSet<T, GetIntrusiveSetIndex>,
    pub index_: usize,
    /// If the current element is removed, another element is swapped in to the
    /// same position. We notice this by remembering the index memory location of
    /// the last retrieved element.
    pub last_index_location_: *const usize,
}

pub type IntrusiveSet_Variable_2ea6_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<AssertTypesReducer_be4f>,
>;

pub type IntrusiveSet_Variable_fedb_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<BlockInstrumentationReducer_813f>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_999d_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<BranchEliminationReducer<EmitProjectionReducer_a72d>>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_f279_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_2c3b_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_229d_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>,
>;

pub type IntrusiveSet_Variable_cef3_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_17bd_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_94b6_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>,
>;

#[cfg(feature = "builtins")]
pub type IntrusiveSet_Variable_fc91_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_5904>,
>;

pub type IntrusiveSet_Variable_097e_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_cfa1>,
>;

pub type IntrusiveSet_Variable_fdac_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_e842>,
>;

pub type IntrusiveSet_Variable_5ef7_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_06b8>,
>;

pub type IntrusiveSet_Variable_e895_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_a479>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_5e5a_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_dbf2>,
>;

pub type IntrusiveSet_Variable_a0e3_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer<ValueNumberingReducer_ed69>>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_989c_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer<ValueNumberingReducer_c194>>,
>;

pub type IntrusiveSet_Variable_c5c7_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<IfElseCascadeToSwitchReducer_84c6>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_92ed_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>,
>;

pub type IntrusiveSet_Variable_ccff_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LateEscapeAnalysisReducer_fa49>,
>;

pub type IntrusiveSet_Variable_ed50_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_60fb_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_3c00_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<
        turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>,
    >,
>;

pub type IntrusiveSet_Variable_dd68_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_2da5_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_4429_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>,
>;

pub type IntrusiveSet_Variable_e310_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_6376_GetActiveLoopVariablesIndex,
>;

pub type IntrusiveSet_Variable_8604_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopOptimizationReducer_e641>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_ca20_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopPeelingReducer_ec23>,
>;

pub type IntrusiveSet_Variable_3ad2_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopPeelingReducer_c5ed>,
>;

pub type IntrusiveSet_Variable_51f2_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>,
>;

pub type IntrusiveSet_Variable_1c44_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_bb63_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineLoweringReducer<EmitProjectionReducer_4497>>,
>;

pub type IntrusiveSet_Variable_cf3e_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineOptimizationReducer_4207>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_14fb_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineOptimizationReducer<EmitProjectionReducer_c39a>>,
>;

pub type IntrusiveSet_Variable_24a7_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_e806_GetActiveLoopVariablesIndex,
>;

pub type IntrusiveSet_Variable_67ec_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineOptimizationReducer_de0b>,
>;

pub type IntrusiveSet_Variable_9e3d_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MaglevAssertTypesReducer_48ed>,
>;

pub type IntrusiveSet_Variable_a7bd_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_44b5_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_c882_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<SelectLoweringReducer<EmitProjectionReducer_31bb>>,
>;

pub type IntrusiveSet_Variable_5dc6_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<SelectLoweringReducer_4c77>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_43bc_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>,
>;

pub type IntrusiveSet_Variable_89e3_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<TypedOptimizationsReducer_5b99>,
>;

pub type IntrusiveSet_Variable_c7a3_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmInJSInliningReducer_25a5>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSet_Variable_53cb_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>,
>;

pub type IntrusiveSet_Variable_84cd_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>,
>;

pub type IntrusiveSet_Variable_1ba9_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_71aa_GetActiveLoopVariablesIndex,
>;

pub type IntrusiveSet_Variable_5d99_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>,
>;

pub type IntrusiveSet_Variable_2e2e_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmRevecReducer_77c2>,
>;

pub type IntrusiveSet_Variable_e876_iterator = IntrusiveSet_iterator<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmShuffleReducer_c6d1>,
>;

impl<T: Copy, U: Copy, GetIntrusiveSetIndex: Copy>
    IntrusiveSet_iterator<SnapshotTableKey<T, U, turboshaft_SnapshotTableEntry_13633<T, U>>, GetIntrusiveSetIndex>
{
    #[inline]
    pub unsafe fn new(
        set: *const IntrusiveSet<
            SnapshotTableKey<T, U, turboshaft_SnapshotTableEntry_13633<T, U>>,
            GetIntrusiveSetIndex,
        >,
    ) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }

    #[inline]
    pub unsafe fn op_ne(
        this: *const Self,
        p1: IntrusiveSet_end_iterator<
            SnapshotTableKey<T, U, turboshaft_SnapshotTableEntry_13633<T, U>>,
            GetIntrusiveSetIndex,
        >,
    ) -> bool {
        (*this).index_
            < ZoneVector::<SnapshotTableKey<T, U, turboshaft_SnapshotTableEntry_13633<T, U>>>::size(
                &raw const (*(*this).set_).elements_,
            )
    }
}

impl<T: Copy>
    IntrusiveSet_iterator<
        SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        VariableReducer_GetActiveLoopVariablesIndex<T>,
    >
{
    #[inline]
    pub unsafe fn base_op_deref_562dd(
        this: *mut Self,
    ) -> SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>> {
        let result = *ZoneVector_Variable::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet::<
            SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
            VariableReducer_GetActiveLoopVariablesIndex<T>,
        >::Index((*this).set_, result);
        result
    }

    #[inline]
    pub unsafe fn base_op_inc_f5863(this: *mut Self) -> *mut Self {
        // This iterator requires `operator*` being used before `operator++`.
        if (*this).index_ < ZoneVector_Variable::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet::<
                    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
                    VariableReducer_GetActiveLoopVariablesIndex<T>,
                >::Index(
                    (*this).set_,
                    *ZoneVector_Variable::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_iterator<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex> {
    #[inline]
    pub unsafe fn base_op_deref_96390(this: *mut Self) -> SnapshotTableKey_0019 {
        let result =
            *ZoneVector::<SnapshotTableKey_0019>::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet::<
            SnapshotTableKey_0019,
            MaybeRedundantStoresTable_GetActiveKeysIndex,
        >::Index_SnapshotTableKey_0019((*this).set_, result);
        result
    }

    #[inline]
    pub unsafe fn base_op_inc_68063(this: *mut Self) -> *mut Self {
        // This iterator requires `operator*` being used before `operator++`.
        if (*this).index_ < ZoneVector::<SnapshotTableKey_0019>::size(&raw const (*(*this).set_).elements_) && (*this).last_index_location_ == IntrusiveSet::<SnapshotTableKey_0019, MaybeRedundantStoresTable_GetActiveKeysIndex>::Index_SnapshotTableKey_0019((*this).set_, *ZoneVector::<SnapshotTableKey_0019>::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_)) as *const usize {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}
