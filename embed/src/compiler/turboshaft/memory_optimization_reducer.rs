// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/memory-optimization-reducer.cc, src/compiler/turboshaft/memory-optimization-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/memory_optimization_reducer.rs, or alone.

use super::*;
use crate::src::base::logging::unreachable;

impl MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>> {
    #[inline]
    pub unsafe fn reduce_input_graph_store(this: *mut Self, ig_index: V<None_>, store: *const StoreOp) -> V<None_> {
        if !matches!((*store).write_barrier, WriteBarrierKind::AssertNoWriteBarrier) {
            // We cannot skip this optimization if we have to eliminate a
            // {AssertNoWriteBarrier}.
            if should_skip_optimization_step() {
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                >::reduce_input_graph_store(
                    this as *mut UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >,
                    ig_index.base,
                    store,
                ));
            }
        }
        if RawHashSetNone::count::<V<None_>, V<None_>, FlatHashSetPolicy<V<None_>>>(
            &raw const (*OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer)).skipped_write_barriers.base.base,
            &raw const ig_index,
        ) != 0
        {
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::store_optional_op_index_atomic_memory_order::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, (), ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_op_index_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), StoreOp::base(store), -1), GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_optional_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), StoreOp::index(store), -1), GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_op_index_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, (*this).skipped_write_barrier_kind, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::invalid();
        }
        // Checking if we can realx a FullWriteBarrier into a PointerWriteBarrier.
        // Note that it's important to do this here in REDUCE_INPUT_GRAPH rather
        // than in a REDUCE method, since this allows decide_object_is_smi to see
        // Allocates from the input_graph (which don't exist in the output graph
        // since the current reducer lowers them).
        if matches!((*store).write_barrier, WriteBarrierKind::FullWriteBarrier)
            && matches!(
                decide_object_is_smi(
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::input_graph(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(
                        this
                    )),
                    V::<Object>::from_op_index(StoreOp::value(store)),
                    0
                ),
                IsSmiDecision::False
            )
        {
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::store_optional_op_index_atomic_memory_order::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, (), ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_op_index_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), StoreOp::base(store), -1), GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_optional_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), StoreOp::index(store), -1), GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_op_index_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, WriteBarrierKind::PointerWriteBarrier, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph_store(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            ig_index.base,
            store,
        ))
    }

    #[inline]
    pub unsafe fn reduce_allocate(
        this: *mut Self,
        size: V<Word64>,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V<HeapObject> {
        if matches!(type_, AllocationType::SharedOld) {
            let allocate_builtin =
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::number_constant_f64::<
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >,
                    GraphEmitter<
                        StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                    >,
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    builtin::WasmAllocateInSharedHeap as f64,
                )
                .base;
            let allocated = AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::call::<AnyOrNone>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                V::<CallTarget>::from_op_index(allocate_builtin),
                initializer_list::of(&[
                    size.base,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::smi_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        Smi::from_int(alignment as i32),
                    )
                    .base,
                ]),
                Self::allocate_wasm_shared_builtin_descriptor::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this),
                OpEffects::new().can_call_anything(),
            )
            .base;
            return V::from_op_index(allocated);
        }
        if FlagValues::SINGLE_GENERATION.to_bool() && matches!(type_, AllocationType::Young) {
            type_ = AllocationType::Old;
        }
        let top_address = V::<Word64>::from_op_index(
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::isolate_field::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                if matches!(type_, AllocationType::Young) {
                    IsolateFieldId::NewAllocationInfoTop
                } else {
                    IsolateFieldId::OldAllocationInfoTop
                },
            ),
        );
        if MemoryAnalyzer::is_folded_allocation(
            OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer),
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::current_operation_origin(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
        ) {
            let obj_addr = V::<Word64>::from_op_index(
                VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        LateEscapeAnalysisReducerValueNumberingReducer,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this, type_),
                ),
            );
            VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                Self::top::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this, type_),
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_op_index(VariableReducer::<
                        LateEscapeAnalysisReducerValueNumberingReducer,
                    >::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        Self::top::<
                            LateEscapeAnalysisReducerValueNumberingReducer,
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this, type_),
                    )),
                    ConstOrV::<Word64, usize>::from_v(size),
                )
                .base,
            );
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::store_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                top_address.base,
                VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        LateEscapeAnalysisReducerValueNumberingReducer,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this, type_),
                ),
                MemoryRepresentation::uint_ptr(),
                0,
            );
            return AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::bitcast_word_ptr_to_heap_object::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(obj_addr), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::int_ptr_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), HEAP_OBJECT_TAG as isize))));
        }
        VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            Self::top::<
                LateEscapeAnalysisReducerValueNumberingReducer,
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this, type_),
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::load_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                top_address.base,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let allocate_builtin: V<CallTarget> =
            if !(*OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer)).is_wasm {
                if matches!(type_, AllocationType::Young) {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::AllocateInYoungGeneration,
                            (*this).isolate,
                        ),
                    )
                } else {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::AllocateInOldGeneration,
                            (*this).isolate,
                        ),
                    )
                }
            } else {
                // This lowering is used by Wasm, where we compile isolate-independent
                // code. Builtin calls simply encode the target builtin ID, which will
                // be patched to the builtin's address later.
                if (*this).isolate.is_null() {
                    let builtin: Builtin = if matches!(type_, AllocationType::Young) {
                        builtin::WasmAllocateInYoungGeneration
                    } else {
                        builtin::WasmAllocateInOldGeneration
                    };
                    V::<CallTarget>::from_v::<Smi>(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::smi_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            Smi::from_enum_builtin(builtin),
                        ),
                    )
                } else if matches!(type_, AllocationType::Young) {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::WasmAllocateInYoungGeneration,
                            (*this).isolate,
                        ),
                    )
                } else {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::WasmAllocateInOldGeneration,
                            (*this).isolate,
                        ),
                    )
                }
            };
        let call_runtime = AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::new_block(Self::asm::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >(this));
        let done = AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::new_block(Self::asm::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >(this));
        let limit_address = Self::get_limit_address::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
            (),
            (),
            (),
            (),
        >(this, type_);
        // If the allocation size is not statically known or is known to be larger
        // than MAX_REGULAR_HEAP_OBJECT_SIZE, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !(*AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::matcher(
            (Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
        ))
        .match_integral_word_constant_usize(
            V::<Any>::from_v::<Word64>(size),
            WordRepresentation::word_ptr(),
            &raw mut constant_size,
            std::ptr::null_mut::<isize>(),
        ) || constant_size > MAX_REGULAR_HEAP_OBJECT_SIZE as usize
        {
            let result = VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::new_loop_invariant_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                RegisterRepresentation::tagged().base,
            );
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V::<Word64>::from_op_index(VariableReducer::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                >::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        LateEscapeAnalysisReducerValueNumberingReducer,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this, type_),
                ));
                VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), result, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::bitcast_word_ptr_to_heap_object::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(top_value), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::int_ptr_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), HEAP_OBJECT_TAG as isize)))).base);
                let new_top = AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(top_value),
                    ConstOrV::<Word64, usize>::from_v(size),
                );
                let limit = V::<Word64>::from_op_index(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::load_off_heap(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        limit_address.base,
                        MemoryRepresentation::uint_ptr(),
                    ),
                );
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_if_not(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::uint_ptr_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            ConstOrV::<Word64, usize>::from_v(new_top),
                            ConstOrV::<Word64, usize>::from_v(limit),
                        ),
                        BranchHint::True,
                    ),
                    call_runtime,
                );
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), ConditionWithHint::new(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::uint_ptr_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(size), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::int_ptr_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), MAX_REGULAR_HEAP_OBJECT_SIZE as isize))), BranchHint::True), call_runtime);
                if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
                    Self::set_last_young_allocation::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        List1GraphVisitor,
                        (),
                        (),
                        (),
                        (),
                    >(this, type_, top_value);
                }
                VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        LateEscapeAnalysisReducerValueNumberingReducer,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this, type_),
                    new_top.base,
                );
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::store_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    top_address.base,
                    new_top.base,
                    MemoryRepresentation::uint_ptr(),
                    0,
                );
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                    BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    done,
                );
            }
            if constant_size != 0
                || AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::bind(
                    Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this),
                    call_runtime,
                )
            {
                VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), result, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::call::<HeapObject>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), allocate_builtin, initializer_list::of(&[size.base]), Self::allocate_builtin_descriptor::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this), OpEffects::new().can_allocate()).base);
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                    BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    done,
                );
            }
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::bind_reachable(
                Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this),
                done,
            );
            return V::from_op_index(VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                result,
            ));
        }
        let mut c = MemoryAnalyzer::reserved_size(
            OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer),
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::current_operation_origin(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
        );
        let reservation_size: V<Word64> = if c.to_bool() {
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::uint_ptr_constant::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                *optional::<u32>::deref_mut(&raw mut c) as usize,
            )
        } else {
            size
        };
        // Check if we can do bump pointer allocation here.
        let reachable = AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_if_not_word32(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::uint_ptr_less_than(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                ConstOrV::<Word64, usize>::from_v(size),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        MAX_REGULAR_HEAP_OBJECT_SIZE as isize,
                    ),
                ),
            ),
            call_runtime,
            BranchHint::True,
        ) != GOTO_DESTINATION;
        if reachable {
            let limit = V::<Word64>::from_op_index(
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::load_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    limit_address.base,
                    MemoryRepresentation::uint_ptr(),
                ),
            );
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::branch_word32_2::<
                MemoryOptimizationReducer<
                    BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                >,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::uint_ptr_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_add(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            ConstOrV::<Word64, usize>::from_op_index(VariableReducer::<
                                LateEscapeAnalysisReducerValueNumberingReducer,
                            >::get_variable(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                                >(this)),
                                Self::top::<
                                    LateEscapeAnalysisReducerValueNumberingReducer,
                                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                                >(this, type_),
                            )),
                            ConstOrV::<Word64, usize>::from_v(reservation_size),
                        ),
                    ),
                    ConstOrV::<Word64, usize>::from_v(limit),
                ),
                done,
                call_runtime,
                BranchHint::True,
            );
        }
        // Call the runtime if bump pointer area exhausted.
        if AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::bind(
            Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this),
            call_runtime,
        ) {
            let allocated = AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::call::<HeapObject>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                allocate_builtin,
                initializer_list::of(&[reservation_size.base]),
                Self::allocate_builtin_descriptor::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this),
                OpEffects::new().can_allocate(),
            );
            VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), Self::top::<LateEscapeAnalysisReducerValueNumberingReducer, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this, type_), AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_sub(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::bitcast_heap_object_to_word_ptr::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), allocated)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::int_ptr_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), HEAP_OBJECT_TAG as isize))).base);
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                LateEscapeAnalysisReducerValueNumberingReducer,
                BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                done,
            );
        }
        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::bind_reachable(
            Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this),
            done,
        );
        // Compute the new top and write it back.
        let obj_addr = V::<Word64>::from_op_index(
            VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                Self::top::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this, type_),
            ),
        );
        if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
            Self::set_last_young_allocation::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                List1GraphVisitor,
                (),
                (),
                (),
                (),
            >(this, type_, obj_addr);
        }
        VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            Self::top::<
                LateEscapeAnalysisReducerValueNumberingReducer,
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this, type_),
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                ConstOrV::<Word64, usize>::from_op_index(VariableReducer::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                >::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        LateEscapeAnalysisReducerValueNumberingReducer,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this, type_),
                )),
                ConstOrV::<Word64, usize>::from_v(size),
            )
            .base,
        );
        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            top_address.base,
            VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                Self::top::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this, type_),
            ),
            MemoryRepresentation::uint_ptr(),
            0,
        );
        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::bitcast_word_ptr_to_heap_object::<
            MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                ConstOrV::<Word64, usize>::from_v(obj_addr),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        HEAP_OBJECT_TAG as isize,
                    ),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer(
        this: *mut Self,
        handle: V<Word32>,
        tag_range: CppHeapPointerTagRange,
    ) -> V<Word64> {
        // Decode loaded external pointer.
        let table_address: V<Word64> = if is_shared_external_pointer_type(tag_range) {
            let table_address_address = V::<Word64>::from_op_index(
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::isolate_field::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    IsolateFieldId::SharedExternalPointerTable,
                ),
            );
            V::<Word64>::from_op_index(
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::load_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    table_address_address.base,
                    MemoryRepresentation::uint_ptr(),
                ),
            )
        } else {
            V::<Word64>::from_op_index(
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::isolate_field::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    IsolateFieldId::ExternalPointerTable,
                ),
            )
        };
        let table = V::<Word64>::from_op_index(
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::load_off_heap_i32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                table_address.base,
                Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let index = AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word32_shift_right_logical::<
            MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            ConstOrV::<Word32, u32>::from_v(handle),
            ConstOrV::<Word32, u32>::new(EXTERNAL_POINTER_INDEX_SHIFT),
        );
        let pointer = V::<Word64>::from_op_index(
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::load_off_heap_optional_op_index(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                table.base,
                OptionalOpIndex::from_op_index(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::change_uint32_to_uint64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        ConstOrV::<Word32, u32>::from_v(index),
                    )
                    .base,
                ),
                0,
                MemoryRepresentation::uint64(),
            ),
        );
        // We don't expect to see empty fields here. If this is ever needed,
        // consider using an dedicated empty value entry for those tags instead
        // (i.e. an entry with the right tag and nullptr payload).
        let done = AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::new_block(Self::asm::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >(this));
        if tag_range.size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits =
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word64_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(pointer),
                    ConstOrV::<Word64, usize>::new(EXTERNAL_POINTER_TAG_MASK),
                );
            tag_bits =
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word64_shift_right_logical_2::<
                    MemoryOptimizationReducer<
                        BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(tag_bits),
                    ConstOrV::<Word32, u32>::new(EXTERNAL_POINTER_TAG_SHIFT as u32),
                );
            let tag = AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::truncate_word64_to_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                ConstOrV::<Word64, usize>::from_v(tag_bits),
            );
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_if_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word32, u32>::from_v(tag),
                    ConstOrV::<Word32, u32>::new(tag_range.first as u32),
                ),
                done,
                BranchHint::True,
            );
            // TODO(saelo): it would be nicer to abort here with
            // AbortReason::ExternalPointerTagMismatch. That might require adding a
            // builtin call here though, which is not currently available.
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::unreachable::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                >,
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)));
        } else {
            // Not currently supported. Implement once needed.
            unreachable!();
        }
        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::bind_reachable(
            Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this),
            done,
        );
        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word64_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            ConstOrV::<Word64, usize>::from_v(pointer),
            ConstOrV::<Word64, usize>::new(EXTERNAL_POINTER_PAYLOAD_MASK),
        )
    }
}

impl
    MemoryOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_store(this: *mut Self, ig_index: V<None_>, store: *const StoreOp) -> V<None_> {
        if !matches!((*store).write_barrier, WriteBarrierKind::AssertNoWriteBarrier) {
            // We cannot skip this optimization if we have to eliminate a
            // {AssertNoWriteBarrier}.
            if should_skip_optimization_step() {
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >::reduce_input_graph_store(
                    this as *mut UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                    ig_index.base,
                    store,
                ));
            }
        }
        if RawHashSetNone::count::<V<None_>, V<None_>, FlatHashSetPolicy<V<None_>>>(
            &raw const (*OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer)).skipped_write_barriers.base.base,
            &raw const ig_index,
        ) != 0
        {
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::store_optional_op_index_atomic_memory_order::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), GraphVisitorMemoryOptimizationReducer::map_to_new_graph_op_index_op_index::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), StoreOp::base(store), -1), GraphVisitorMemoryOptimizationReducer::map_to_new_graph_optional_op_index::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), StoreOp::index(store), -1), GraphVisitorMemoryOptimizationReducer::map_to_new_graph_op_index_op_index::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, (*this).skipped_write_barrier_kind, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::invalid();
        }
        // Checking if we can realx a FullWriteBarrier into a PointerWriteBarrier.
        // Note that it's important to do this here in REDUCE_INPUT_GRAPH rather
        // than in a REDUCE method, since this allows decide_object_is_smi to see
        // Allocates from the input_graph (which don't exist in the output graph
        // since the current reducer lowers them).
        if matches!((*store).write_barrier, WriteBarrierKind::FullWriteBarrier)
            && matches!(
                decide_object_is_smi(
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer::input_graph(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(
                        this
                    )),
                    V::<Object>::from_op_index(StoreOp::value(store)),
                    0
                ),
                IsSmiDecision::False
            )
        {
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::store_optional_op_index_atomic_memory_order::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), GraphVisitorMemoryOptimizationReducer::map_to_new_graph_op_index_op_index::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), StoreOp::base(store), -1), GraphVisitorMemoryOptimizationReducer::map_to_new_graph_optional_op_index::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), StoreOp::index(store), -1), GraphVisitorMemoryOptimizationReducer::map_to_new_graph_op_index_op_index::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, WriteBarrierKind::PointerWriteBarrier, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_input_graph_store(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
            ig_index.base,
            store,
        ))
    }

    #[inline]
    pub unsafe fn reduce_allocate(
        this: *mut Self,
        size: V<Word64>,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V<HeapObject> {
        if matches!(type_, AllocationType::SharedOld) {
            let allocate_builtin =
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::number_constant_f64::<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                    GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    builtin::WasmAllocateInSharedHeap as f64,
                )
                .base;
            let allocated = AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::call::<AnyOrNone>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                V::<CallTarget>::from_op_index(allocate_builtin),
                initializer_list::of(&[
                    size.base,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::smi_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        Smi::from_int(alignment as i32),
                    )
                    .base,
                ]),
                Self::allocate_wasm_shared_builtin_descriptor::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this),
                OpEffects::new().can_call_anything(),
            )
            .base;
            return V::from_op_index(allocated);
        }
        if FlagValues::SINGLE_GENERATION.to_bool() && matches!(type_, AllocationType::Young) {
            type_ = AllocationType::Old;
        }
        let top_address = V::<Word64>::from_op_index(
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::isolate_field::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                if matches!(type_, AllocationType::Young) {
                    IsolateFieldId::NewAllocationInfoTop
                } else {
                    IsolateFieldId::OldAllocationInfoTop
                },
            ),
        );
        if MemoryAnalyzer::is_folded_allocation(
            OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer),
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer::current_operation_origin(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
        ) {
            let obj_addr = V::<Word64>::from_op_index(VariableReducerMemoryOptimizationReducer::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                Self::top::<
                    MachineOptimizationReducer<
                        MemoryOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this, type_),
            ));
            VariableReducerMemoryOptimizationReducer::set_variable::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                Self::top::<
                    MachineOptimizationReducer<
                        MemoryOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this, type_),
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_op_index(VariableReducerMemoryOptimizationReducer::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        Self::top::<
                            MachineOptimizationReducer<
                                MemoryOptimizationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                        >,
                                    >,
                                >,
                            >,
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this, type_),
                    )),
                    ConstOrV::<Word64, usize>::from_v(size),
                )
                .base,
            );
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::store_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                top_address.base,
                VariableReducerMemoryOptimizationReducer::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        MachineOptimizationReducer<
                            MemoryOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this, type_),
                ),
                MemoryRepresentation::uint_ptr(),
                0,
            );
            return AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::bitcast_word_ptr_to_heap_object::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(obj_addr), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::int_ptr_constant_2(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), HEAP_OBJECT_TAG as isize))));
        }
        VariableReducerMemoryOptimizationReducer::set_variable::<
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            Self::top::<
                MachineOptimizationReducer<
                    MemoryOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                    >,
                >,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this, type_),
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::load_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                top_address.base,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let allocate_builtin: V<CallTarget> =
            if !(*OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer)).is_wasm {
                if matches!(type_, AllocationType::Young) {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::AllocateInYoungGeneration,
                            (*this).isolate,
                        ),
                    )
                } else {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::AllocateInOldGeneration,
                            (*this).isolate,
                        ),
                    )
                }
            } else {
                // This lowering is used by Wasm, where we compile isolate-independent
                // code. Builtin calls simply encode the target builtin ID, which will
                // be patched to the builtin's address later.
                if (*this).isolate.is_null() {
                    let builtin: Builtin = if matches!(type_, AllocationType::Young) {
                        builtin::WasmAllocateInYoungGeneration
                    } else {
                        builtin::WasmAllocateInOldGeneration
                    };
                    V::<CallTarget>::from_v::<Smi>(
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::smi_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            >(this)),
                            Smi::from_enum_builtin(builtin),
                        ),
                    )
                } else if matches!(type_, AllocationType::Young) {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::WasmAllocateInYoungGeneration,
                            (*this).isolate,
                        ),
                    )
                } else {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::WasmAllocateInOldGeneration,
                            (*this).isolate,
                        ),
                    )
                }
            };
        let call_runtime = AssemblerMachineOptimizationReducerMemoryOptimizationReducer::new_block(Self::asm::<
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >(this));
        let done = AssemblerMachineOptimizationReducerMemoryOptimizationReducer::new_block(Self::asm::<
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >(this));
        let limit_address = Self::get_limit_address::<
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            List1,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >(this, type_);
        // If the allocation size is not statically known or is known to be larger
        // than MAX_REGULAR_HEAP_OBJECT_SIZE, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !(*AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::matcher(
            (Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
        ))
        .match_integral_word_constant_usize(
            V::<Any>::from_v::<Word64>(size),
            WordRepresentation::word_ptr(),
            &raw mut constant_size,
            std::ptr::null_mut::<isize>(),
        ) || constant_size > MAX_REGULAR_HEAP_OBJECT_SIZE as usize
        {
            let result = VariableReducerMemoryOptimizationReducer::new_loop_invariant_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                RegisterRepresentation::tagged().base,
            );
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V::<Word64>::from_op_index(VariableReducerMemoryOptimizationReducer::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        MachineOptimizationReducer<
                            MemoryOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this, type_),
                ));
                VariableReducerMemoryOptimizationReducer::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), result, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::bitcast_word_ptr_to_heap_object::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(top_value), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::int_ptr_constant_2(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), HEAP_OBJECT_TAG as isize)))).base);
                let new_top = AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(top_value),
                    ConstOrV::<Word64, usize>::from_v(size),
                );
                let limit = V::<Word64>::from_op_index(
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::load_off_heap(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        limit_address.base,
                        MemoryRepresentation::uint_ptr(),
                    ),
                );
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto_if_not(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::uint_ptr_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            >(this)),
                            ConstOrV::<Word64, usize>::from_v(new_top),
                            ConstOrV::<Word64, usize>::from_v(limit),
                        ),
                        BranchHint::True,
                    ),
                    call_runtime,
                );
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::uint_ptr_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(size), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::int_ptr_constant_2(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), MAX_REGULAR_HEAP_OBJECT_SIZE as isize))), BranchHint::True), call_runtime);
                if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
                    Self::set_last_young_allocation::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        List1,
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this, type_, top_value);
                }
                VariableReducerMemoryOptimizationReducer::set_variable::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        MachineOptimizationReducer<
                            MemoryOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this, type_),
                    new_top.base,
                );
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::store_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    top_address.base,
                    new_top.base,
                    MemoryRepresentation::uint_ptr(),
                    0,
                );
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto::<
                    MachineOptimizationReducer<
                        MemoryOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    done,
                );
            }
            if constant_size != 0
                || AssemblerMachineOptimizationReducerMemoryOptimizationReducer::bind(
                    Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
                    call_runtime,
                )
            {
                VariableReducerMemoryOptimizationReducer::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), result, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::call::<HeapObject>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), allocate_builtin, initializer_list::of(&[size.base]), Self::allocate_builtin_descriptor::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this), OpEffects::new().can_allocate()).base);
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto::<
                    MachineOptimizationReducer<
                        MemoryOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    done,
                );
            }
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer::bind_reachable(
                Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
                done,
            );
            return V::from_op_index(VariableReducerMemoryOptimizationReducer::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                result,
            ));
        }
        let mut c = MemoryAnalyzer::reserved_size(
            OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer),
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer::current_operation_origin(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
        );
        let reservation_size: V<Word64> = if c.to_bool() {
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::uint_ptr_constant::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                *optional::<u32>::deref_mut(&raw mut c) as usize,
            )
        } else {
            size
        };
        // Check if we can do bump pointer allocation here.
        let reachable = AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto_if_not_word32(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::uint_ptr_less_than(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                ConstOrV::<Word64, usize>::from_v(size),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::int_ptr_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        MAX_REGULAR_HEAP_OBJECT_SIZE as isize,
                    ),
                ),
            ),
            call_runtime,
            BranchHint::True,
        ) != GOTO_DESTINATION;
        if reachable {
            let limit = V::<Word64>::from_op_index(
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::load_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    limit_address.base,
                    MemoryRepresentation::uint_ptr(),
                ),
            );
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::branch_word32_2::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::uint_ptr_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_op_index(VariableReducerMemoryOptimizationReducer::get_variable(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), Self::top::<MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this, type_))), ConstOrV::<Word64, usize>::from_v(reservation_size))), ConstOrV::<Word64, usize>::from_v(limit)), done, call_runtime, BranchHint::True);
        }
        // Call the runtime if bump pointer area exhausted.
        if AssemblerMachineOptimizationReducerMemoryOptimizationReducer::bind(
            Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
            call_runtime,
        ) {
            let allocated = AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::call::<HeapObject>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                allocate_builtin,
                initializer_list::of(&[reservation_size.base]),
                Self::allocate_builtin_descriptor::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
                OpEffects::new().can_allocate(),
            );
            VariableReducerMemoryOptimizationReducer::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), Self::top::<MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this, type_), AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_sub(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::bitcast_heap_object_to_word_ptr::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), allocated)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::int_ptr_constant_2(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), HEAP_OBJECT_TAG as isize))).base);
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto::<
                MachineOptimizationReducer<
                    MemoryOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                    >,
                >,
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                done,
            );
        }
        AssemblerMachineOptimizationReducerMemoryOptimizationReducer::bind_reachable(
            Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
            done,
        );
        // Compute the new top and write it back.
        let obj_addr = V::<Word64>::from_op_index(VariableReducerMemoryOptimizationReducer::get_variable(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            Self::top::<
                MachineOptimizationReducer<
                    MemoryOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                    >,
                >,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this, type_),
        ));
        if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
            Self::set_last_young_allocation::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                List1,
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this, type_, obj_addr);
        }
        VariableReducerMemoryOptimizationReducer::set_variable::<
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            Self::top::<
                MachineOptimizationReducer<
                    MemoryOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                    >,
                >,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this, type_),
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                ConstOrV::<Word64, usize>::from_op_index(VariableReducerMemoryOptimizationReducer::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        MachineOptimizationReducer<
                            MemoryOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this, type_),
                )),
                ConstOrV::<Word64, usize>::from_v(size),
            )
            .base,
        );
        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            top_address.base,
            VariableReducerMemoryOptimizationReducer::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                Self::top::<
                    MachineOptimizationReducer<
                        MemoryOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this, type_),
            ),
            MemoryRepresentation::uint_ptr(),
            0,
        );
        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::bitcast_word_ptr_to_heap_object::<
            MemoryOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
            >,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                ConstOrV::<Word64, usize>::from_v(obj_addr),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::int_ptr_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        HEAP_OBJECT_TAG as isize,
                    ),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer(
        this: *mut Self,
        handle: V<Word32>,
        tag_range: CppHeapPointerTagRange,
    ) -> V<Word64> {
        // Decode loaded external pointer.
        let table_address: V<Word64> = if is_shared_external_pointer_type(tag_range) {
            let table_address_address = V::<Word64>::from_op_index(
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::isolate_field::<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                    GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    IsolateFieldId::SharedExternalPointerTable,
                ),
            );
            V::<Word64>::from_op_index(
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::load_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    table_address_address.base,
                    MemoryRepresentation::uint_ptr(),
                ),
            )
        } else {
            V::<Word64>::from_op_index(
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::isolate_field::<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                    GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    IsolateFieldId::ExternalPointerTable,
                ),
            )
        };
        let table = V::<Word64>::from_op_index(
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::load_off_heap_i32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                table_address.base,
                Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let index = AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word32_shift_right_logical::<
            MemoryOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            ConstOrV::<Word32, u32>::from_v(handle),
            ConstOrV::<Word32, u32>::new(EXTERNAL_POINTER_INDEX_SHIFT),
        );
        let pointer = V::<Word64>::from_op_index(
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::load_off_heap_optional_op_index(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                table.base,
                OptionalOpIndex::from_op_index(
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::change_uint32_to_uint64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        ConstOrV::<Word32, u32>::from_v(index),
                    )
                    .base,
                ),
                0,
                MemoryRepresentation::uint64(),
            ),
        );
        // We don't expect to see empty fields here. If this is ever needed,
        // consider using an dedicated empty value entry for those tags instead
        // (i.e. an entry with the right tag and nullptr payload).
        let done = AssemblerMachineOptimizationReducerMemoryOptimizationReducer::new_block(Self::asm::<
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >(this));
        if tag_range.size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits =
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word64_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(pointer),
                    ConstOrV::<Word64, usize>::new(EXTERNAL_POINTER_TAG_MASK),
                );
            tag_bits =
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word64_shift_right_logical_2::<
                    MemoryOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(tag_bits),
                    ConstOrV::<Word32, u32>::new(EXTERNAL_POINTER_TAG_SHIFT as u32),
                );
            let tag =
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::truncate_word64_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(tag_bits),
                );
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto_if_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word32, u32>::from_v(tag),
                    ConstOrV::<Word32, u32>::new(tag_range.first as u32),
                ),
                done,
                BranchHint::True,
            );
            // TODO(saelo): it would be nicer to abort here with
            // AbortReason::ExternalPointerTagMismatch. That might require adding a
            // builtin call here though, which is not currently available.
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::unreachable::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)));
        } else {
            // Not currently supported. Implement once needed.
            unreachable!();
        }
        AssemblerMachineOptimizationReducerMemoryOptimizationReducer::bind_reachable(
            Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
            done,
        );
        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word64_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            ConstOrV::<Word64, usize>::from_v(pointer),
            ConstOrV::<Word64, usize>::new(EXTERNAL_POINTER_PAYLOAD_MASK),
        )
    }
}

impl
    MemoryOptimizationReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_store(this: *mut Self, ig_index: V<None_>, store: *const StoreOp) -> V<None_> {
        if !matches!((*store).write_barrier, WriteBarrierKind::AssertNoWriteBarrier) {
            // We cannot skip this optimization if we have to eliminate a
            // {AssertNoWriteBarrier}.
            if should_skip_optimization_step() {
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                >::reduce_input_graph_store(
                    this as *mut UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                    >,
                    ig_index.base,
                    store,
                ));
            }
        }
        if RawHashSetNone::count::<V<None_>, V<None_>, FlatHashSetPolicy<V<None_>>>(
            &raw const (*OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer)).skipped_write_barriers.base.base,
            &raw const ig_index,
        ) != 0
        {
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::store_optional_op_index_atomic_memory_order::<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                AssemblerIfElseCascadeToSwitchReducer,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_op_index_op_index::<
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    StoreOp::base(store),
                    -1,
                ),
                GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_optional_op_index::<
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    StoreOp::index(store),
                    -1,
                ),
                GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_op_index_op_index::<
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    StoreOp::value(store),
                    -1,
                ),
                (*store).kind,
                (*store).stored_rep,
                (*this).skipped_write_barrier_kind,
                StoreOp::memory_order(store),
                (*store).offset,
                (*store).element_size_log2,
                (*store).maybe_initializing_or_transitioning,
                StoreOp::trusted_pointer_tag(store),
            );
            return V::invalid();
        }
        // Checking if we can realx a FullWriteBarrier into a PointerWriteBarrier.
        // Note that it's important to do this here in REDUCE_INPUT_GRAPH rather
        // than in a REDUCE method, since this allows decide_object_is_smi to see
        // Allocates from the input_graph (which don't exist in the output graph
        // since the current reducer lowers them).
        if matches!((*store).write_barrier, WriteBarrierKind::FullWriteBarrier)
            && matches!(
                decide_object_is_smi(
                    AssemblerIfElseCascadeToSwitchReducer::input_graph(Self::asm::<
                        AssemblerIfElseCascadeToSwitchReducer,
                    >(this)),
                    V::<Object>::from_op_index(StoreOp::value(store)),
                    0
                ),
                IsSmiDecision::False
            )
        {
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::store_optional_op_index_atomic_memory_order::<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                AssemblerIfElseCascadeToSwitchReducer,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_op_index_op_index::<
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    StoreOp::base(store),
                    -1,
                ),
                GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_optional_op_index::<
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    StoreOp::index(store),
                    -1,
                ),
                GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_op_index_op_index::<
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    StoreOp::value(store),
                    -1,
                ),
                (*store).kind,
                (*store).stored_rep,
                WriteBarrierKind::PointerWriteBarrier,
                StoreOp::memory_order(store),
                (*store).offset,
                (*store).element_size_log2,
                (*store).maybe_initializing_or_transitioning,
                StoreOp::trusted_pointer_tag(store),
            );
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_input_graph_store(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, ig_index.base, store))
    }

    #[inline]
    pub unsafe fn reduce_allocate(
        this: *mut Self,
        size: V<Word64>,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V<HeapObject> {
        if matches!(type_, AllocationType::SharedOld) {
            let allocate_builtin = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::number_constant_f64::<
                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                AssemblerIfElseCascadeToSwitchReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                builtin::WasmAllocateInSharedHeap as f64,
            )
            .base;
            let allocated = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::call::<AnyOrNone>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                V::<CallTarget>::from_op_index(allocate_builtin),
                initializer_list::of(&[
                    size.base,
                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer::smi_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        Smi::from_int(alignment as i32),
                    )
                    .base,
                ]),
                Self::allocate_wasm_shared_builtin_descriptor::<AssemblerIfElseCascadeToSwitchReducer>(this),
                OpEffects::new().can_call_anything(),
            )
            .base;
            return V::from_op_index(allocated);
        }
        if FlagValues::SINGLE_GENERATION.to_bool() && matches!(type_, AllocationType::Young) {
            type_ = AllocationType::Old;
        }
        let top_address = V::<Word64>::from_op_index(
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::isolate_field::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                if matches!(type_, AllocationType::Young) {
                    IsolateFieldId::NewAllocationInfoTop
                } else {
                    IsolateFieldId::OldAllocationInfoTop
                },
            ),
        );
        if MemoryAnalyzer::is_folded_allocation(
            OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer),
            AssemblerIfElseCascadeToSwitchReducer::current_operation_origin(Self::asm::<
                AssemblerIfElseCascadeToSwitchReducer,
            >(this)),
        ) {
            let obj_addr = V::<Word64>::from_op_index(VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
            ));
            VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConstOrV::<Word64, usize>::from_op_index(
                        VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(
                                this, type_,
                            ),
                        ),
                    ),
                    ConstOrV::<Word64, usize>::from_v(size),
                )
                .base,
            );
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::store_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                top_address.base,
                VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
                ),
                MemoryRepresentation::uint_ptr(),
                0,
            );
            return AssemblerOpInterfaceIfElseCascadeToSwitchReducer::bitcast_word_ptr_to_heap_object::<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConstOrV::<Word64, usize>::from_v(obj_addr),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::int_ptr_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            HEAP_OBJECT_TAG as isize,
                        ),
                    ),
                ),
            );
        }
        VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::load_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                top_address.base,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let allocate_builtin: V<CallTarget> =
            if !(*OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer)).is_wasm {
                if matches!(type_, AllocationType::Young) {
                    V::<CallTarget>::from_v::<Code>(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::builtin_code(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        builtin::AllocateInYoungGeneration,
                        (*this).isolate,
                    ))
                } else {
                    V::<CallTarget>::from_v::<Code>(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::builtin_code(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        builtin::AllocateInOldGeneration,
                        (*this).isolate,
                    ))
                }
            } else {
                // This lowering is used by Wasm, where we compile isolate-independent
                // code. Builtin calls simply encode the target builtin ID, which will
                // be patched to the builtin's address later.
                if (*this).isolate.is_null() {
                    let builtin: Builtin = if matches!(type_, AllocationType::Young) {
                        builtin::WasmAllocateInYoungGeneration
                    } else {
                        builtin::WasmAllocateInOldGeneration
                    };
                    V::<CallTarget>::from_v::<Smi>(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::smi_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        Smi::from_enum_builtin(builtin),
                    ))
                } else if matches!(type_, AllocationType::Young) {
                    V::<CallTarget>::from_v::<Code>(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::builtin_code(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        builtin::WasmAllocateInYoungGeneration,
                        (*this).isolate,
                    ))
                } else {
                    V::<CallTarget>::from_v::<Code>(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::builtin_code(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        builtin::WasmAllocateInOldGeneration,
                        (*this).isolate,
                    ))
                }
            };
        let call_runtime =
            AssemblerIfElseCascadeToSwitchReducer::new_block(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this));
        let done =
            AssemblerIfElseCascadeToSwitchReducer::new_block(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this));
        let limit_address =
            Self::get_limit_address::<AssemblerIfElseCascadeToSwitchReducer, List1_2, (), (), (), ()>(this, type_);
        // If the allocation size is not statically known or is known to be larger
        // than MAX_REGULAR_HEAP_OBJECT_SIZE, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !(*AssemblerOpInterfaceIfElseCascadeToSwitchReducer::matcher(
            (Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this) as *const u8).add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceIfElseCascadeToSwitchReducer,
        ))
        .match_integral_word_constant_usize(
            V::<Any>::from_v::<Word64>(size),
            WordRepresentation::word_ptr(),
            &raw mut constant_size,
            std::ptr::null_mut::<isize>(),
        ) || constant_size > MAX_REGULAR_HEAP_OBJECT_SIZE as usize
        {
            let result = VariableReducer::<IfElseCascadeToSwitchReducer>::new_loop_invariant_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                RegisterRepresentation::tagged().base,
            );
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value =
                    V::<Word64>::from_op_index(VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
                    ));
                VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    result,
                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer::bitcast_word_ptr_to_heap_object::<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                        GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_add(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            ConstOrV::<Word64, usize>::from_v(top_value),
                            ConstOrV::<Word64, usize>::from_v(
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::int_ptr_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerIfElseCascadeToSwitchReducer,
                                    >(this)),
                                    HEAP_OBJECT_TAG as isize,
                                ),
                            ),
                        ),
                    )
                    .base,
                );
                let new_top = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConstOrV::<Word64, usize>::from_v(top_value),
                    ConstOrV::<Word64, usize>::from_v(size),
                );
                let limit =
                    V::<Word64>::from_op_index(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::load_off_heap(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        limit_address.base,
                        MemoryRepresentation::uint_ptr(),
                    ));
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto_if_not(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::uint_ptr_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            ConstOrV::<Word64, usize>::from_v(new_top),
                            ConstOrV::<Word64, usize>::from_v(limit),
                        ),
                        BranchHint::True,
                    ),
                    call_runtime,
                );
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto_if_not(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::uint_ptr_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            ConstOrV::<Word64, usize>::from_v(size),
                            ConstOrV::<Word64, usize>::from_v(
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::int_ptr_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerIfElseCascadeToSwitchReducer,
                                    >(this)),
                                    MAX_REGULAR_HEAP_OBJECT_SIZE as isize,
                                ),
                            ),
                        ),
                        BranchHint::True,
                    ),
                    call_runtime,
                );
                if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
                    Self::set_last_young_allocation::<AssemblerIfElseCascadeToSwitchReducer, List1_2, (), (), (), ()>(
                        this, type_, top_value,
                    );
                }
                VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
                    new_top.base,
                );
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::store_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    top_address.base,
                    new_top.base,
                    MemoryRepresentation::uint_ptr(),
                    0,
                );
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto::<
                    IfElseCascadeToSwitchReducer,
                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                    GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    done,
                );
            }
            if constant_size != 0
                || AssemblerIfElseCascadeToSwitchReducer::bind(
                    Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
                    call_runtime,
                )
            {
                VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    result,
                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer::call::<HeapObject>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        allocate_builtin,
                        initializer_list::of(&[size.base]),
                        Self::allocate_builtin_descriptor::<AssemblerIfElseCascadeToSwitchReducer>(this),
                        OpEffects::new().can_allocate(),
                    )
                    .base,
                );
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto::<
                    IfElseCascadeToSwitchReducer,
                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                    GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    done,
                );
            }
            AssemblerIfElseCascadeToSwitchReducer::bind_reachable(
                Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
                done,
            );
            return V::from_op_index(VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                result,
            ));
        }
        let mut c = MemoryAnalyzer::reserved_size(
            OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer),
            AssemblerIfElseCascadeToSwitchReducer::current_operation_origin(Self::asm::<
                AssemblerIfElseCascadeToSwitchReducer,
            >(this)),
        );
        let reservation_size: V<Word64> = if c.to_bool() {
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::uint_ptr_constant::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                *optional::<u32>::deref_mut(&raw mut c) as usize,
            )
        } else {
            size
        };
        // Check if we can do bump pointer allocation here.
        let reachable = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto_if_not_word32(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::uint_ptr_less_than(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                ConstOrV::<Word64, usize>::from_v(size),
                ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::int_ptr_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    MAX_REGULAR_HEAP_OBJECT_SIZE as isize,
                )),
            ),
            call_runtime,
            BranchHint::True,
        ) != GOTO_DESTINATION;
        if reachable {
            let limit = V::<Word64>::from_op_index(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::load_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                limit_address.base,
                MemoryRepresentation::uint_ptr(),
            ));
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::branch_word32_2::<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::uint_ptr_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        ConstOrV::<Word64, usize>::from_op_index(
                            VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
                                ),
                                Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(
                                    this, type_,
                                ),
                            ),
                        ),
                        ConstOrV::<Word64, usize>::from_v(reservation_size),
                    )),
                    ConstOrV::<Word64, usize>::from_v(limit),
                ),
                done,
                call_runtime,
                BranchHint::True,
            );
        }
        // Call the runtime if bump pointer area exhausted.
        if AssemblerIfElseCascadeToSwitchReducer::bind(
            Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
            call_runtime,
        ) {
            let allocated = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::call::<HeapObject>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                allocate_builtin,
                initializer_list::of(&[reservation_size.base]),
                Self::allocate_builtin_descriptor::<AssemblerIfElseCascadeToSwitchReducer>(this),
                OpEffects::new().can_allocate(),
            );
            VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_sub(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::bitcast_heap_object_to_word_ptr::<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                            >,
                            GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            allocated,
                        ),
                    ),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::int_ptr_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            HEAP_OBJECT_TAG as isize,
                        ),
                    ),
                )
                .base,
            );
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto::<
                IfElseCascadeToSwitchReducer,
                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                AssemblerIfElseCascadeToSwitchReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)), done
            );
        }
        AssemblerIfElseCascadeToSwitchReducer::bind_reachable(
            Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
            done,
        );
        // Compute the new top and write it back.
        let obj_addr = V::<Word64>::from_op_index(VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
        ));
        if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
            Self::set_last_young_allocation::<AssemblerIfElseCascadeToSwitchReducer, List1_2, (), (), (), ()>(
                this, type_, obj_addr,
            );
        }
        VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                ConstOrV::<Word64, usize>::from_op_index(
                    VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
                    ),
                ),
                ConstOrV::<Word64, usize>::from_v(size),
            )
            .base,
        );
        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            top_address.base,
            VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
            ),
            MemoryRepresentation::uint_ptr(),
            0,
        );
        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::bitcast_word_ptr_to_heap_object::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
            GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                ConstOrV::<Word64, usize>::from_v(obj_addr),
                ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::int_ptr_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    HEAP_OBJECT_TAG as isize,
                )),
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer(
        this: *mut Self,
        handle: V<Word32>,
        tag_range: CppHeapPointerTagRange,
    ) -> V<Word64> {
        // Decode loaded external pointer.
        let table_address: V<Word64> = if is_shared_external_pointer_type(tag_range) {
            let table_address_address =
                V::<Word64>::from_op_index(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::isolate_field::<
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    IsolateFieldId::SharedExternalPointerTable,
                ));
            V::<Word64>::from_op_index(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::load_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                table_address_address.base,
                MemoryRepresentation::uint_ptr(),
            ))
        } else {
            V::<Word64>::from_op_index(
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::isolate_field::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    IsolateFieldId::ExternalPointerTable,
                ),
            )
        };
        let table = V::<Word64>::from_op_index(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::load_off_heap_i32(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            table_address.base,
            Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
            MemoryRepresentation::uint_ptr(),
        ));
        let index = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word32_shift_right_logical::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
            ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
            AssemblerIfElseCascadeToSwitchReducer,
            GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>,
            GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            ConstOrV::<Word32, u32>::from_v(handle),
            ConstOrV::<Word32, u32>::new(EXTERNAL_POINTER_INDEX_SHIFT),
        );
        let pointer = V::<Word64>::from_op_index(
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::load_off_heap_optional_op_index(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                table.base,
                OptionalOpIndex::from_op_index(
                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer::change_uint32_to_uint64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        ConstOrV::<Word32, u32>::from_v(index),
                    )
                    .base,
                ),
                0,
                MemoryRepresentation::uint64(),
            ),
        );
        // We don't expect to see empty fields here. If this is ever needed,
        // consider using an dedicated empty value entry for those tags instead
        // (i.e. an entry with the right tag and nullptr payload).
        let done =
            AssemblerIfElseCascadeToSwitchReducer::new_block(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this));
        if tag_range.size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word64_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                ConstOrV::<Word64, usize>::from_v(pointer),
                ConstOrV::<Word64, usize>::new(EXTERNAL_POINTER_TAG_MASK),
            );
            tag_bits = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word64_shift_right_logical_2::<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                ConstOrV::<Word64, usize>::from_v(tag_bits),
                ConstOrV::<Word32, u32>::new(EXTERNAL_POINTER_TAG_SHIFT as u32),
            );
            let tag = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::truncate_word64_to_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                ConstOrV::<Word64, usize>::from_v(tag_bits),
            );
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto_if_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConstOrV::<Word32, u32>::from_v(tag),
                    ConstOrV::<Word32, u32>::new(tag_range.first as u32),
                ),
                done,
                BranchHint::True,
            );
            // TODO(saelo): it would be nicer to abort here with
            // AbortReason::ExternalPointerTagMismatch. That might require adding a
            // builtin call here though, which is not currently available.
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::unreachable::<
                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                AssemblerIfElseCascadeToSwitchReducer,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                this,
            )));
        } else {
            // Not currently supported. Implement once needed.
            unreachable!();
        }
        AssemblerIfElseCascadeToSwitchReducer::bind_reachable(
            Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
            done,
        );
        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word64_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            ConstOrV::<Word64, usize>::from_v(pointer),
            ConstOrV::<Word64, usize>::new(EXTERNAL_POINTER_PAYLOAD_MASK),
        )
    }
}

rt::forward!(MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>> as ReduceMajorGcForCompilerTesting<V<None_>, (), (), (), (), (), (), (), (), ()>: reduce_major_gc_for_compiler_testing(this: *mut Self) -> V<None_> = MemoryOptimizationReducer::<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::reduce_major_gc_for_compiler_testing);

rt::forward!(MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>> as ReduceMajorGcForCompilerTesting<V<None_>, (), (), (), (), (), (), (), (), ()>: reduce_major_gc_for_compiler_testing(this: *mut Self) -> V<None_> = MemoryOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>::reduce_major_gc_for_compiler_testing);

rt::forward!(MemoryOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>> as ReduceMajorGcForCompilerTesting<V<None_>, (), (), (), (), (), (), (), (), ()>: reduce_major_gc_for_compiler_testing(this: *mut Self) -> V<None_> = MemoryOptimizationReducer::<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>>::reduce_major_gc_for_compiler_testing);
