// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/intrusive-set.h

use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducer, EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer,
    EmitProjectionReducerDataViewLoweringReducerVariableReducer, EmitProjectionReducerGraphVisitorGraphVisitor,
    EmitProjectionReducerGraphVisitorReschedulingReducer,
};
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer;
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer;
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducerStackBottom;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationReducerGraphEmitter, LateLoadEliminationReducer_2,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer;
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerStackBottom;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{LoopStackCheckElisionReducer, LoopUnrollingReducer};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer, MachineOptimizationReducerBranchEliminationReducer,
    MachineOptimizationReducerMemoryOptimizationReducer,
};
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::select_lowering_reducer::{
    SelectLoweringReducer,
    SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer,
};
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry, SnapshotTableKey, SnapshotTableKeyMaybeRedundantStoresKeyData, SnapshotTableKeyVariableData,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{
    GetActiveKeysIndex, MaybeRedundantStoresKeyData, StoreObservability, StoreStoreEliminationReducer,
};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerSimplifiedOptimizationReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducerGetActiveLoopVariablesIndex;
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecReducer;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleReducer;
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "builtins")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducerBytecodeHandlerReducer;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducerBranchEliminationReducerGraphVisitor, EmitProjectionReducerDeadCodeEliminationReducer,
    EmitProjectionReducerDuplicationOptimizationReducer,
    EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
    EmitProjectionReducerLateLoadEliminationReducer, EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor,
    EmitProjectionReducerMachineLoweringReducer, EmitProjectionReducerMachineOptimizationReducer,
    EmitProjectionReducerSelectLoweringReducer, EmitProjectionReducerStoreStoreEliminationReducer,
    EmitProjectionReducerVariableReducer, EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerValueNumberingReducer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSetIndex {
    pub value: usize,
}

impl IntrusiveSetIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::NOT_IN_SET } }

    pub const NOT_IN_SET: usize = usize::MAX;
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
    pub elements: ZoneVector<T>,
    pub index_functor: GetIntrusiveSetIndex,
}

pub type IntrusiveSetVariable =
    IntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AssertTypesReducer>>;

pub type IntrusiveSetVariable_2 =
    IntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<BlockInstrumentationReducer>>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_3 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_4 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_5 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>,
    >,
>;

#[cfg(feature = "builtins")]
pub type IntrusiveSetVariable_6 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerBytecodeHandlerReducer>,
>;

pub type IntrusiveSetVariable_7 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerGraphVisitorGraphVisitor>,
>;

pub type IntrusiveSetVariable_8 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerGraphVisitorReschedulingReducer>,
>;

pub type IntrusiveSetVariable_9 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
>;

pub type IntrusiveSetVariable_10 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerDataViewLoweringReducerVariableReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_11 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerVariableReducer>,
>;

pub type IntrusiveSetVariable_12 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_13 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>>,
>;

pub type IntrusiveSetVariable_14 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<IfElseCascadeToSwitchReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_15 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
        >,
    >,
>;

pub type IntrusiveSetVariable_16 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LateEscapeAnalysisReducerStackBottom>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_17 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_18 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>,
    >,
>;

pub type IntrusiveSetVariable_19 =
    IntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<LoopOptimizationReducer>>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_20 =
    IntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<LoopPeelingReducerAssembler>>;

pub type IntrusiveSetVariable_21 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopPeelingReducerStackBottom>,
>;

pub type IntrusiveSetVariable_22 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>>,
>;

pub type IntrusiveSetVariable_23 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LoopUnrollingReducer>>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_24 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>>,
>;

pub type IntrusiveSetVariable_25 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<MachineOptimizationReducerBranchEliminationReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_26 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>,
    >,
>;

pub type IntrusiveSetVariable_27 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<MachineOptimizationReducerMemoryOptimizationReducer>,
>;

pub type IntrusiveSetVariable_28 =
    IntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<MaglevAssertTypesReducer>>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_29 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>,
>;

pub type IntrusiveSetVariable_30 = IntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_31 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>,
    >,
>;

pub type IntrusiveSetVariable_32 =
    IntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<TypedOptimizationsReducer>>;

pub type IntrusiveSetVariable_33 =
    IntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<WasmInJSInliningReducer>>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_34 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>,
    >,
>;

pub type IntrusiveSetVariable_35 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>,
>;

pub type IntrusiveSetVariable_36 = IntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
>;

pub type IntrusiveSetVariable_37 =
    IntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<WasmRevecReducer>>;

pub type IntrusiveSetVariable_38 =
    IntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<WasmShuffleReducer>>;

/// Since C++17, it is possible to have a sentinel end-iterator that is not an
/// iterator itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSetEndIterator<T, GetIntrusiveSetIndex> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, GetIntrusiveSetIndex)>,
}

/// This iterator supports insertion (newly inserted elements will be visited
/// as part of the iteration) and removal of the current element while
/// iterating. Removing previously visited elements is undefined behavior.
/// ATTENTION! The memory the removed element points to needs to remain alive
/// until the end of the iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSetIterator<T, GetIntrusiveSetIndex> {
    pub set: *const IntrusiveSet<T, GetIntrusiveSetIndex>,
    pub index: usize,
    /// If the current element is removed, another element is swapped in to the
    /// same position. We notice this by remembering the index memory location of
    /// the last retrieved element.
    pub last_index_location: *const usize,
}

impl<T: Copy, U: Copy, GetIntrusiveSetIndex: Copy>
    IntrusiveSetIterator<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>
{
    #[inline]
    pub unsafe fn new(
        set: *const IntrusiveSet<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>,
    ) -> Self {
        Self { set, index: 0, last_index_location: std::ptr::null::<usize>() }
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>
    where
        IntrusiveSet<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>: Index<T, U>,
    {
        let result = *ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::index_const(
            &raw const (*(*this).set).elements,
            (*this).index,
        );
        (*this).last_index_location = <IntrusiveSet<
            SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>,
            GetIntrusiveSetIndex,
        > as Index<T, U>>::index((*this).set, result);
        result
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self
    where
        IntrusiveSet<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>: Index<T, U>,
    {
        // This iterator requires `operator*` being used before `operator++`.
        if (*this).index
            < ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::size(&raw const (*(*this).set).elements)
            && (*this).last_index_location
                == <IntrusiveSet<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex> as Index<
                    T,
                    U,
                >>::index(
                    (*this).set,
                    *ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::index_const(
                        &raw const (*(*this).set).elements,
                        (*this).index,
                    ),
                ) as *const usize
        {
            (*this).index = (*this).index.wrapping_add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn ne(
        this: *const Self,
        p1: IntrusiveSetEndIterator<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>,
    ) -> bool {
        (*this).index
            < ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::size(&raw const (*(*this).set).elements)
    }
}

impl<T: Copy, U: Copy, GetIntrusiveSetIndex: Copy>
    IntrusiveSet<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>
{
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        container: *mut ZoneVector<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>,
        index_functor: GetIntrusiveSetIndex,
    ) {
        ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::construct_move(
            &raw mut (*this).elements,
            container,
        );
    }

    /// Adding elements while iterating is allowed.
    #[inline]
    pub unsafe fn add(this: *mut Self, x: SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>)
    where
        Self: Index<T, U>,
    {
        *<Self as Index<T, U>>::index(this, x) =
            ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::size(&raw const (*this).elements);
        ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::push_back(
            &raw mut (*this).elements,
            &raw const x,
        );
    }

    /// Removing while iterating is allowed under very specific circumstances. See
    /// comment on `IntrusiveSet::iterator`.
    #[inline]
    pub unsafe fn remove(this: *mut Self, x: SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>)
    where
        Self: Index<T, U>,
    {
        let index = <Self as Index<T, U>>::index(this, x);
        *<Self as Index<T, U>>::index(
            this,
            *ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::back(&raw mut (*this).elements),
        ) = *index;
        *ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::index(&raw mut (*this).elements, *index) =
            *ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::back(&raw mut (*this).elements);
        *index = IntrusiveSetIndex::NOT_IN_SET;
        ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::pop_back(&raw mut (*this).elements);
    }

    /// These iterators are only intended for range-based for loops.
    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> IntrusiveSetIterator<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex> {
        IntrusiveSetIterator::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>::new(this)
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> IntrusiveSetEndIterator<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex> {
        IntrusiveSetEndIterator::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex> {
            _empty: 0,
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> IntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<T>> {
    #[inline]
    pub unsafe fn index(this: *const Self, x: SnapshotTableKeyVariableData) -> *mut usize {
        &raw mut (*(*this).index_functor.call(x)).value
    }
}

impl IntrusiveSet<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex> {
    #[inline]
    pub unsafe fn index_store_observability(
        this: *const Self,
        x: SnapshotTableKeyMaybeRedundantStoresKeyData,
    ) -> *mut usize {
        &raw mut (*(*this).index_functor.call(x)).value
    }
}

pub type IntrusiveSetEndIteratorVariable = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<AssertTypesReducer>,
>;

pub type IntrusiveSetEndIteratorVariable_2 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<BlockInstrumentationReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_3 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_4 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_5 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>,
    >,
>;

#[cfg(feature = "builtins")]
pub type IntrusiveSetEndIteratorVariable_6 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerBytecodeHandlerReducer>,
>;

pub type IntrusiveSetEndIteratorVariable_7 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerGraphVisitorGraphVisitor>,
>;

pub type IntrusiveSetEndIteratorVariable_8 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerGraphVisitorReschedulingReducer>,
>;

pub type IntrusiveSetEndIteratorVariable_9 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
>;

pub type IntrusiveSetEndIteratorVariable_10 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerDataViewLoweringReducerVariableReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_11 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerVariableReducer>,
>;

pub type IntrusiveSetEndIteratorVariable_12 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_13 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>>,
>;

pub type IntrusiveSetEndIteratorVariable_14 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<IfElseCascadeToSwitchReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_15 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
        >,
    >,
>;

pub type IntrusiveSetEndIteratorVariable_16 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LateEscapeAnalysisReducerStackBottom>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_17 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_18 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>,
    >,
>;

pub type IntrusiveSetEndIteratorVariable_19 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopOptimizationReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_20 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopPeelingReducerAssembler>,
>;

pub type IntrusiveSetEndIteratorVariable_21 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopPeelingReducerStackBottom>,
>;

pub type IntrusiveSetEndIteratorVariable_22 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>>,
>;

pub type IntrusiveSetEndIteratorVariable_23 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LoopUnrollingReducer>>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_24 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>>,
>;

pub type IntrusiveSetEndIteratorVariable_25 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<MachineOptimizationReducerBranchEliminationReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_26 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>,
    >,
>;

pub type IntrusiveSetEndIteratorVariable_27 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<MachineOptimizationReducerMemoryOptimizationReducer>,
>;

pub type IntrusiveSetEndIteratorVariable_28 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<MaglevAssertTypesReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_29 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>,
>;

pub type IntrusiveSetEndIteratorVariable_30 = IntrusiveSetEndIterator<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_31 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>,
    >,
>;

pub type IntrusiveSetEndIteratorVariable_32 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<TypedOptimizationsReducer>,
>;

pub type IntrusiveSetEndIteratorVariable_33 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<WasmInJSInliningReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_34 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>,
    >,
>;

pub type IntrusiveSetEndIteratorVariable_35 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>,
>;

pub type IntrusiveSetEndIteratorVariable_36 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
>;

pub type IntrusiveSetEndIteratorVariable_37 =
    IntrusiveSetEndIterator<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<WasmRevecReducer>>;

pub type IntrusiveSetEndIteratorVariable_38 = IntrusiveSetEndIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<WasmShuffleReducer>,
>;

pub type IntrusiveSetIteratorVariable =
    IntrusiveSetIterator<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AssertTypesReducer>>;

pub type IntrusiveSetIteratorVariable_2 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<BlockInstrumentationReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_3 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_4 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_5 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>,
    >,
>;

#[cfg(feature = "builtins")]
pub type IntrusiveSetIteratorVariable_6 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerBytecodeHandlerReducer>,
>;

pub type IntrusiveSetIteratorVariable_7 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerGraphVisitorGraphVisitor>,
>;

pub type IntrusiveSetIteratorVariable_8 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerGraphVisitorReschedulingReducer>,
>;

pub type IntrusiveSetIteratorVariable_9 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
>;

pub type IntrusiveSetIteratorVariable_10 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerDataViewLoweringReducerVariableReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_11 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerVariableReducer>,
>;

pub type IntrusiveSetIteratorVariable_12 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_13 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>>,
>;

pub type IntrusiveSetIteratorVariable_14 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<IfElseCascadeToSwitchReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_15 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
        >,
    >,
>;

pub type IntrusiveSetIteratorVariable_16 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LateEscapeAnalysisReducerStackBottom>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_17 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_18 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>,
    >,
>;

pub type IntrusiveSetIteratorVariable_19 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopOptimizationReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_20 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopPeelingReducerAssembler>,
>;

pub type IntrusiveSetIteratorVariable_21 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopPeelingReducerStackBottom>,
>;

pub type IntrusiveSetIteratorVariable_22 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>>,
>;

pub type IntrusiveSetIteratorVariable_23 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LoopUnrollingReducer>>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_24 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>>,
>;

pub type IntrusiveSetIteratorVariable_25 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<MachineOptimizationReducerBranchEliminationReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_26 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>,
    >,
>;

pub type IntrusiveSetIteratorVariable_27 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<MachineOptimizationReducerMemoryOptimizationReducer>,
>;

pub type IntrusiveSetIteratorVariable_28 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<MaglevAssertTypesReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_29 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>,
>;

pub type IntrusiveSetIteratorVariable_30 = IntrusiveSetIterator<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_31 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>,
    >,
>;

pub type IntrusiveSetIteratorVariable_32 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<TypedOptimizationsReducer>,
>;

pub type IntrusiveSetIteratorVariable_33 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<WasmInJSInliningReducer>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_34 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>,
    >,
>;

pub type IntrusiveSetIteratorVariable_35 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>,
>;

pub type IntrusiveSetIteratorVariable_36 = IntrusiveSetIterator<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
>;

pub type IntrusiveSetIteratorVariable_37 =
    IntrusiveSetIterator<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<WasmRevecReducer>>;

pub type IntrusiveSetIteratorVariable_38 =
    IntrusiveSetIterator<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<WasmShuffleReducer>>;

pub trait Index<T, U>: Sized {
    unsafe fn index(this: *const Self, x: SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>) -> *mut usize;
}

impl<T: Copy> Index<OpIndex, VariableData>
    for IntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<T>>
{
    #[inline(always)]
    unsafe fn index(this: *const Self, x: SnapshotTableKeyVariableData) -> *mut usize {
        IntrusiveSet::<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<T>>::index(this, x)
    }
}

impl Index<StoreObservability, MaybeRedundantStoresKeyData>
    for IntrusiveSet<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>
{
    #[inline(always)]
    unsafe fn index(this: *const Self, x: SnapshotTableKeyMaybeRedundantStoresKeyData) -> *mut usize {
        IntrusiveSet::<SnapshotTableKeyMaybeRedundantStoresKeyData, GetActiveKeysIndex>::index_store_observability(
            this, x,
        )
    }
}
