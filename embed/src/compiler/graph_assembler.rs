// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-assembler.cc, src/compiler/graph-assembler.h
// What libv8.so has in another form than src/compiler/graph_assembler.rs, or alone.

use super::*;
use crate::lib::optional::OptionalFnFunction_18;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssembler {
    pub vptr: *const rt::Table,
    pub temp_zone: *mut Zone,
    pub mcgraph: *mut MachineGraph,
    pub default_branch_semantics: BranchSemantics,
    pub effect: *mut Node,
    pub control: *mut Node,
    /// {node_changed_callback} should be called when a node outside the
    /// subgraph created by the graph assembler changes.
    pub node_changed_callback: OptionalFnFunction_18,
    /// Inline reducers enable reductions to be performed to nodes as they are
    /// added to the graph with the graph assembler.
    pub inline_reducers: ZoneVector<*mut Reducer>,
    pub inline_reductions_blocked: bool,
    /// Track loop information in order to properly mark loop exits with
    /// {loop_exit,loop_exit_effect,loop_exit_value} nodes. The outermost level has
    /// a nesting level of 0. See also GraphAssembler::LoopScope.
    pub loop_nesting_level: i32,
    pub loop_headers: ZoneVector<*mut *mut Node>,
    /// Feature configuration. As more features are added, this should be turned
    /// into a bitfield.
    pub mark_loop_exits: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfBuilder1<T, Cond> {
    pub gasm: *mut JSGraphAssembler,
    pub cond: TNode<Cond>,
    pub negate_cond: bool,
    pub hint: BranchHint,
    pub then_body: function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>>,
    pub else_body: function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>>,
    pub _of: PhantomData<(T, Cond)>,
}

impl<T: Copy, Cond: Copy> IfBuilder1<T, Cond> {
    #[inline]
    pub unsafe fn new(gasm: *mut JSGraphAssembler, cond: TNode<Cond>, negate_cond: bool) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: New_3,
    {
        Self {
            gasm,
            cond,
            negate_cond,
            hint: BranchHint::None,
            then_body: function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>>::new(),
            else_body: function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>>::new(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn then(
        this: *mut Self,
        body: *const function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>>,
    ) -> *mut Self
    where
        function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: NewCopy_2,
    {
        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>>::assign(
            &raw mut (*this).then_body,
            body,
        );
        this
    }

    #[inline]
    pub unsafe fn else_(
        this: *mut Self,
        body: *const function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>>,
    ) -> *mut Self
    where
        function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: NewCopy_2,
    {
        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>>::assign(
            &raw mut (*this).else_body,
            body,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: Destroy_2,
    {
        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>>::destroy(
            &raw mut (*this).else_body,
        );
        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>>::destroy(
            &raw mut (*this).then_body,
        );
    }
}

impl<T: Copy> IfBuilder1<T, Word32T> {
    #[inline]
    pub unsafe fn value<const N: u8>(this: *mut Self) -> TNode<T> {
        if (*this).negate_cond {
            swap(&raw mut (*this).then_body, &raw mut (*this).else_body);
        }
        rt::local!(if_true, GraphAssemblerLabel0);
        if matches!((*this).hint, BranchHint::False) {
            GraphAssembler::make_deferred_label(if_true, (*this).gasm as *mut GraphAssembler);
        } else {
            GraphAssembler::make_label(if_true, (*this).gasm as *mut GraphAssembler);
        }
        rt::local!(if_false, GraphAssemblerLabel0);
        if matches!((*this).hint, BranchHint::True) {
            GraphAssembler::make_deferred_label(if_false, (*this).gasm as *mut GraphAssembler);
        } else {
            GraphAssembler::make_label(if_false, (*this).gasm as *mut GraphAssembler);
        }
        let mut merge = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_with_rep(
            &raw mut merge,
            (*this).gasm as *mut GraphAssembler,
            MachineRepresentation::from_raw(N),
        );
        GraphAssembler::machine_branch(
            (*this).gasm as *mut GraphAssembler,
            (*this).cond,
            if_true,
            if_false,
            (*this).hint,
        );
        GraphAssembler::bind((*this).gasm as *mut GraphAssembler, if_true);
        let then_result = function_2::call::<TNode<T>>(&raw const (*this).then_body);
        if GraphAssembler::has_active_block((*this).gasm as *const GraphAssembler) {
            GraphAssembler::goto((*this).gasm as *mut GraphAssembler, &raw mut merge, then_result);
        }
        GraphAssembler::bind((*this).gasm as *mut GraphAssembler, if_false);
        let else_result = function_2::call::<TNode<T>>(&raw const (*this).else_body);
        if GraphAssembler::has_active_block((*this).gasm as *const GraphAssembler) {
            GraphAssembler::goto((*this).gasm as *mut GraphAssembler, &raw mut merge, else_result);
        }
        GraphAssembler::bind((*this).gasm as *mut GraphAssembler, &raw mut merge);
        GraphAssemblerLabel::phi_at_as(&raw mut merge, 0)
    }
}

impl<T: Copy> IfBuilder1<T, Boolean> {
    #[inline]
    pub unsafe fn value<const N: u8>(this: *mut Self) -> TNode<T> {
        if (*this).negate_cond {
            swap(&raw mut (*this).then_body, &raw mut (*this).else_body);
        }
        rt::local!(if_true, GraphAssemblerLabel0);
        if matches!((*this).hint, BranchHint::False) {
            GraphAssembler::make_deferred_label(if_true, (*this).gasm as *mut GraphAssembler);
        } else {
            GraphAssembler::make_label(if_true, (*this).gasm as *mut GraphAssembler);
        }
        rt::local!(if_false, GraphAssemblerLabel0);
        if matches!((*this).hint, BranchHint::True) {
            GraphAssembler::make_deferred_label(if_false, (*this).gasm as *mut GraphAssembler);
        } else {
            GraphAssembler::make_label(if_false, (*this).gasm as *mut GraphAssembler);
        }
        let mut merge = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_with_rep(
            &raw mut merge,
            (*this).gasm as *mut GraphAssembler,
            MachineRepresentation::from_raw(N),
        );
        if !matches!((*this).hint, BranchHint::None) {
            GraphAssembler::branch_with_hint_node(
                (*this).gasm as *mut GraphAssembler,
                (*this).cond.to_node_ptr(),
                if_true,
                if_false,
                (*this).hint,
            );
        } else {
            GraphAssembler::branch((*this).gasm as *mut GraphAssembler, (*this).cond.to_node_ptr(), if_true, if_false);
        }
        GraphAssembler::bind((*this).gasm as *mut GraphAssembler, if_true);
        let then_result = function_2::call::<TNode<T>>(&raw const (*this).then_body);
        if GraphAssembler::has_active_block((*this).gasm as *const GraphAssembler) {
            GraphAssembler::goto((*this).gasm as *mut GraphAssembler, &raw mut merge, then_result);
        }
        GraphAssembler::bind((*this).gasm as *mut GraphAssembler, if_false);
        let else_result = function_2::call::<TNode<T>>(&raw const (*this).else_body);
        if GraphAssembler::has_active_block((*this).gasm as *const GraphAssembler) {
            GraphAssembler::goto((*this).gasm as *mut GraphAssembler, &raw mut merge, else_result);
        }
        GraphAssembler::bind((*this).gasm as *mut GraphAssembler, &raw mut merge);
        GraphAssemblerLabel::phi_at_as(&raw mut merge, 0)
    }
}

impl JSGraphAssembler {
    /// Constructs a JSGraphAssembler. If {schedule} is not null, the graph
    /// assembler will maintain the schedule as it updates blocks.
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        jsgraph: *mut JSGraph,
        zone: *mut Zone,
        branch_semantics: BranchSemantics,
        node_changed_callback: *mut OptionalFnFunction_18,
        mark_loop_exits: bool,
    ) {
        {
            rt::temp!(t, OptionalFnFunction_18);
            OptionalFnFunction_18::construct_copy_optional(t.p(), node_changed_callback);
            GraphAssembler::construct(
                this as *mut GraphAssembler,
                jsgraph as *mut MachineGraph,
                zone,
                branch_semantics,
                t.live(),
                mark_loop_exits,
            );
        }
        (*this).base.vptr = rt::table!(JS_GRAPH_ASSEMBLER_VTABLE);
        (*this).broker = broker;
        (*this).jsgraph = jsgraph;
        (*this).to_number_operator = <SetOncePointer<Operator>>::new();
        CatchScope::outermost(&raw mut (*this).outermost_catch_scope, zone);
        (*this).catch_scope = &raw mut (*this).outermost_catch_scope;
        CatchScope::set_gasm(&raw mut (*this).outermost_catch_scope, this);
    }

    /// TODO(jgruber): Currently, it's the responsibility of the developer to note
    /// which operations may throw and appropriately wrap these in a call to
    /// may_throw (see e.g. js_call3 and CallRuntime2). A more methodical approach
    /// would be good.
    #[inline]
    pub unsafe fn may_throw(
        this: *mut Self,
        body: *const function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>,
    ) -> TNode<Object> {
        let result = function_2::call::<TNode<Object>>(body);
        if CatchScope::has_handler(Self::catch_scope(this)) {
            // The if_exception node is later merged into the outer graph.
            // Note: AddNode is intentionally not called since effect and control
            // should not be updated.
            let if_exception = TFGraph::new_node_control_effect(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::if_exception(GraphAssembler::common(this as *const GraphAssembler)),
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            );
            CatchScope::register_if_exception_node(Self::catch_scope(this), if_exception);
            // Control resumes here.
            GraphAssembler::add_node(
                this as *mut GraphAssembler,
                TFGraph::new_node_operator_control(
                    GraphAssembler::graph(this as *const GraphAssembler),
                    CommonOperatorBuilder::if_success(GraphAssembler::common(this as *const GraphAssembler)),
                    GraphAssembler::control(this as *const GraphAssembler),
                ),
            );
        }
        result
    }
}

impl GraphAssembler {
    /// Constructs a GraphAssembler. If {schedule} is not null, the graph assembler
    /// will maintain the schedule as it updates blocks.
    pub unsafe fn construct(
        this: *mut Self,
        mcgraph: *mut MachineGraph,
        zone: *mut Zone,
        default_branch_semantics: BranchSemantics,
        node_changed_callback: *mut OptionalFnFunction_18,
        mark_loop_exits: bool,
    ) {
        (*this).vptr = rt::table!(GRAPH_ASSEMBLER_VTABLE);
        (*this).temp_zone = zone;
        (*this).mcgraph = mcgraph;
        (*this).default_branch_semantics = default_branch_semantics;
        (*this).effect = ptr::null_mut();
        (*this).control = ptr::null_mut();
        OptionalFnFunction_18::construct_copy_optional(&raw mut (*this).node_changed_callback, node_changed_callback);
        (*this).inline_reducers = ZoneVector::new(zone);
        (*this).inline_reductions_blocked = false;
        (*this).loop_nesting_level = 0;
        (*this).loop_headers = ZoneVector::new(zone);
        (*this).mark_loop_exits = mark_loop_exits;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(GRAPH_ASSEMBLER_VTABLE);
        OptionalFnFunction_18::destroy(&raw mut (*this).node_changed_callback);
    }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn build_length(
        this: *mut Self,
        mut view: TNode<JSArrayBufferView>,
        mut context: TNode<Context>,
    ) -> TNode<UintPtrT> {
        let a = (*this).assembler;
        // Case 1: Normal (backed by AB/SAB) or non-length tracking backed by GSAB
        // (can't go oob once constructed)
        let mut gsab_fixed_or_normal =
            ArrayBufferViewAccessBuilderBuildLengthClosure { this_: this, view: &raw mut view, a };
        // If we statically know we cannot have rab/gsab backed, we can simply
        // load from the view.
        if !Self::maybe_rab_gsab(this) {
            return ArrayBufferViewAccessBuilderBuildLengthClosure::call(&raw const gsab_fixed_or_normal);
        }
        // Otherwise, we need to generate the checks for the view's bitfield.
        let bitfield = JSGraphAssembler::enter_machine_graph::<Word32T, _>(
            a,
            JSGraphAssembler::load_field::<Word32T>(
                a,
                &AccessBuilder::for_js_array_buffer_view_bit_field(),
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
            ),
            UseInfo::truncating_word32(),
        );
        let length_tracking_bit = GraphAssembler::word32_and(
            a as *mut GraphAssembler,
            SloppyTNode::from_t_node(bitfield),
            SloppyTNode::from_t_node_2(GraphAssembler::uint32_constant(
                a as *mut GraphAssembler,
                JSArrayBufferViewFlag::IsLengthTracking as u32,
            )),
        );
        let mut backed_by_rab_bit = GraphAssembler::word32_and(
            a as *mut GraphAssembler,
            SloppyTNode::from_t_node(bitfield),
            SloppyTNode::from_t_node_2(GraphAssembler::uint32_constant(
                a as *mut GraphAssembler,
                JSArrayBufferViewFlag::IsBackedByRab as u32,
            )),
        );
        // Load the underlying buffer.
        let mut buffer = JSGraphAssembler::load_field::<HeapObject>(
            a,
            &AccessBuilder::for_js_array_buffer_view_buffer(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
        );
        // Compute the element size.
        let mut size_opt = Self::try_compute_static_element_size(this);
        let mut element_size: TNode<Uint32T> = if size_opt.to_bool() {
            GraphAssembler::uint32_constant(a as *mut GraphAssembler, *optional::deref_mut(&raw mut size_opt) as u32)
        } else {
            let typed_array_map = JSGraphAssembler::load_field::<Map>(
                a,
                &AccessBuilder::for_map(WriteBarrierKind::NoWriteBarrier, SharedFlag::new(false)),
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
            );
            let elements_kind = JSGraphAssembler::load_elements_kind(a, typed_array_map);
            JSGraphAssembler::lookup_byte_size_for_elements_kind(a, elements_kind)
        };
        // 2) Fixed length backed by RAB (can go oob once constructed)
        let mut rab_fixed = ArrayBufferViewAccessBuilderBuildLengthClosure_2 {
            this_: this,
            view: &raw mut view,
            buffer: &raw mut buffer,
            a,
            element_size: &raw mut element_size,
        };
        // 3) Length-tracking backed by RAB (JSArrayBuffer stores the length)
        let mut rab_tracking = ArrayBufferViewAccessBuilderBuildLengthClosure_3 {
            this_: this,
            buffer: &raw mut buffer,
            view: &raw mut view,
            a,
            element_size: &raw mut element_size,
        };
        // 4) Length-tracking backed by GSAB (BackingStore stores the length)
        let mut gsab_tracking = ArrayBufferViewAccessBuilderBuildLengthClosure_4 {
            a,
            buffer: &raw mut buffer,
            context: &raw mut context,
            this_: this,
            view: &raw mut view,
            element_size: &raw mut element_size,
        };
        {
            rt::temp!(t, IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(t.p(), a, length_tracking_bit);
            IfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                IfBuilder1::else_(
                    IfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_7 {
                                a,
                                backed_by_rab_bit: &raw mut backed_by_rab_bit,
                                rab_tracking: &raw mut rab_tracking,
                                gsab_tracking: &raw mut gsab_tracking,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_8 {
                                a,
                                backed_by_rab_bit: &raw mut backed_by_rab_bit,
                                rab_fixed: &raw mut rab_fixed,
                                gsab_fixed_or_normal: &raw mut gsab_fixed_or_normal,
                            },
                        );
                        t_3.live()
                    },
                ),
            )
        }
    }
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let mut unchecked_byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_length(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        let underlying_byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_byte_length(),
            *(*this).buffer,
            &UseInfo::word(),
        );
        let byte_offset = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_offset(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        let byte_length: TNode<UintPtrT> = {
            rt::temp!(t, IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(
                t.p(),
                (*this).a,
                TNode::from_t_node(GraphAssembler::uint_ptr_less_than_or_equal(
                    (*this).a as *mut GraphAssembler,
                    GraphAssembler::uint_ptr_add((*this).a as *mut GraphAssembler, byte_offset, unchecked_byte_length),
                    underlying_byte_length,
                )),
            );
            IfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                IfBuilder1::else_(
                    IfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_9 {
                                unchecked_byte_length: &raw mut unchecked_byte_length,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_10 { a: (*this).a },
                        );
                        t_3.live()
                    },
                ),
            )
        };
        GraphAssembler::uint_ptr_div(
            (*this).a as *mut GraphAssembler,
            byte_length,
            GraphAssembler::change_uint32_to_uint_ptr(
                (*this).a as *mut GraphAssembler,
                SloppyTNode::from_t_node(*(*this).element_size),
            ),
        )
    }
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let mut byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_byte_length(),
            *(*this).buffer,
            &UseInfo::word(),
        );
        let mut byte_offset = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_offset(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        {
            rt::temp!(t, IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(
                t.p(),
                (*this).a,
                GraphAssembler::word32_and(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode::from_t_node_2(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::uint_ptr_constant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::MAX_BYTE_LENGTH,
                        ),
                    )),
                    SloppyTNode::from_t_node_2(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            IfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                IfBuilder1::expect_true(IfBuilder1::else_(
                    IfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_5 {
                                a: (*this).a,
                                byte_length: &raw mut byte_length,
                                byte_offset: &raw mut byte_offset,
                                element_size: (*this).element_size,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_11 { a: (*this).a },
                        );
                        t_3.live()
                    },
                )),
            )
        }
    }
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let temp = TNode::<Number>::unchecked_cast(
            GraphAssembler::type_guard(
                (*this).a as *mut GraphAssembler,
                (*TypeCache::get()).js_array_buffer_view_byte_length_type,
                JSGraphAssembler::js_call_runtime1(
                    (*this).a,
                    FunctionId::GrowableSharedArrayBufferByteLength,
                    TNode::from_t_node_heap_object(*(*this).buffer),
                    *(*this).context,
                    optional::from_nullopt_t(NULLOPT),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
                ),
            )
            .to_node_ptr(),
        );
        let mut byte_length = JSGraphAssembler::enter_machine_graph::<UintPtrT, _>((*this).a, temp, UseInfo::word());
        let mut byte_offset = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_offset(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        {
            rt::temp!(t, IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(
                t.p(),
                (*this).a,
                GraphAssembler::word32_and(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode::from_t_node_2(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::uint_ptr_constant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::MAX_BYTE_LENGTH,
                        ),
                    )),
                    SloppyTNode::from_t_node_2(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            IfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                IfBuilder1::expect_true(IfBuilder1::else_(
                    IfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_6 {
                                a: (*this).a,
                                byte_length: &raw mut byte_length,
                                byte_offset: &raw mut byte_offset,
                                element_size: (*this).element_size,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_12 { a: (*this).a },
                        );
                        t_3.live()
                    },
                )),
            )
        }
    }
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        rt::temp!(t, IfBuilder1<UintPtrT, Word32T>);
        rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
        rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
        JSGraphAssembler::machine_select_if::<UintPtrT>(t.p(), (*this).a, *(*this).backed_by_rab_bit);
        IfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(IfBuilder1::else_(
            IfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                    t_2.p(),
                    *(*this).rab_tracking,
                );
                t_2.live()
            }),
            {
                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                    t_3.p(),
                    *(*this).gsab_tracking,
                );
                t_3.live()
            },
        ))
    }
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_8 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        rt::temp!(t, IfBuilder1<UintPtrT, Word32T>);
        rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
        rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
        JSGraphAssembler::machine_select_if::<UintPtrT>(t.p(), (*this).a, *(*this).backed_by_rab_bit);
        IfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(IfBuilder1::else_(
            IfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                    t_2.p(),
                    *(*this).rab_fixed,
                );
                t_2.live()
            }),
            {
                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                    t_3.p(),
                    *(*this).gsab_fixed_or_normal,
                );
                t_3.live()
            },
        ))
    }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn build_byte_length(
        this: *mut Self,
        mut view: TNode<JSArrayBufferView>,
        mut context: TNode<Context>,
    ) -> TNode<UintPtrT> {
        let a = (*this).assembler;
        // Case 1: Normal (backed by AB/SAB) or non-length tracking backed by GSAB
        // (can't go oob once constructed)
        let mut gsab_fixed_or_normal =
            ArrayBufferViewAccessBuilderBuildByteLengthClosure_8 { this_: this, view: &raw mut view };
        // If we statically know we cannot have rab/gsab backed, we can simply
        // use load from the view.
        if !Self::maybe_rab_gsab(this) {
            return ArrayBufferViewAccessBuilderBuildByteLengthClosure_8::call(&raw const gsab_fixed_or_normal);
        }
        // Otherwise, we need to generate the checks for the view's bitfield.
        let bitfield = JSGraphAssembler::enter_machine_graph::<Word32T, _>(
            a,
            JSGraphAssembler::load_field::<Word32T>(
                a,
                &AccessBuilder::for_js_array_buffer_view_bit_field(),
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
            ),
            UseInfo::truncating_word32(),
        );
        let length_tracking_bit = GraphAssembler::word32_and(
            a as *mut GraphAssembler,
            SloppyTNode::from_t_node(bitfield),
            SloppyTNode::from_t_node_2(GraphAssembler::uint32_constant(
                a as *mut GraphAssembler,
                JSArrayBufferViewFlag::IsLengthTracking as u32,
            )),
        );
        let mut backed_by_rab_bit = GraphAssembler::word32_and(
            a as *mut GraphAssembler,
            SloppyTNode::from_t_node(bitfield),
            SloppyTNode::from_t_node_2(GraphAssembler::uint32_constant(
                a as *mut GraphAssembler,
                JSArrayBufferViewFlag::IsBackedByRab as u32,
            )),
        );
        // Load the underlying buffer.
        let mut buffer = JSGraphAssembler::load_field::<HeapObject>(
            a,
            &AccessBuilder::for_js_array_buffer_view_buffer(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
        );
        // Case 2: Fixed length backed by RAB (can go oob once constructed)
        let mut rab_fixed = ArrayBufferViewAccessBuilderBuildByteLengthClosure {
            this_: this,
            view: &raw mut view,
            buffer: &raw mut buffer,
            a,
        };
        let mut round_down_to_element_size =
            ArrayBufferViewAccessBuilderBuildByteLengthClosure_13 { this_: this, a, view: &raw mut view };
        // Case 3: Length-tracking backed by RAB (JSArrayBuffer stores the length)
        let mut rab_tracking = ArrayBufferViewAccessBuilderBuildByteLengthClosure_2 {
            this_: this,
            buffer: &raw mut buffer,
            view: &raw mut view,
            a,
            round_down_to_element_size: &raw mut round_down_to_element_size,
        };
        // Case 4: Length-tracking backed by GSAB (BackingStore stores the length)
        let mut gsab_tracking = ArrayBufferViewAccessBuilderBuildByteLengthClosure_3 {
            a,
            buffer: &raw mut buffer,
            context: &raw mut context,
            this_: this,
            view: &raw mut view,
            round_down_to_element_size: &raw mut round_down_to_element_size,
        };
        {
            rt::temp!(t, IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(t.p(), a, length_tracking_bit);
            IfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                IfBuilder1::else_(
                    IfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_6 {
                                a,
                                backed_by_rab_bit: &raw mut backed_by_rab_bit,
                                rab_tracking: &raw mut rab_tracking,
                                gsab_tracking: &raw mut gsab_tracking,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_7 {
                                a,
                                backed_by_rab_bit: &raw mut backed_by_rab_bit,
                                rab_fixed: &raw mut rab_fixed,
                                gsab_fixed_or_normal: &raw mut gsab_fixed_or_normal,
                            },
                        );
                        t_3.live()
                    },
                ),
            )
        }
    }
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let mut unchecked_byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_length(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        let underlying_byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_byte_length(),
            *(*this).buffer,
            &UseInfo::word(),
        );
        let byte_offset = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_offset(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        {
            rt::temp!(t, IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(
                t.p(),
                (*this).a,
                TNode::from_t_node(GraphAssembler::uint_ptr_less_than_or_equal(
                    (*this).a as *mut GraphAssembler,
                    GraphAssembler::uint_ptr_add((*this).a as *mut GraphAssembler, byte_offset, unchecked_byte_length),
                    underlying_byte_length,
                )),
            );
            IfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                IfBuilder1::else_(
                    IfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_9 {
                                unchecked_byte_length: &raw mut unchecked_byte_length,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_10 { a: (*this).a },
                        );
                        t_3.live()
                    },
                ),
            )
        }
    }
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let mut byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_byte_length(),
            *(*this).buffer,
            &UseInfo::word(),
        );
        let mut byte_offset = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_offset(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        {
            rt::temp!(t, IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(
                t.p(),
                (*this).a,
                GraphAssembler::word32_and(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode::from_t_node_2(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::uint_ptr_constant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::MAX_BYTE_LENGTH,
                        ),
                    )),
                    SloppyTNode::from_t_node_2(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            IfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                IfBuilder1::expect_true(IfBuilder1::else_(
                    IfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_4 {
                                round_down_to_element_size: (*this).round_down_to_element_size,
                                a: (*this).a,
                                byte_length: &raw mut byte_length,
                                byte_offset: &raw mut byte_offset,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_11 { a: (*this).a },
                        );
                        t_3.live()
                    },
                )),
            )
        }
    }
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let temp = TNode::<Number>::unchecked_cast(
            GraphAssembler::type_guard(
                (*this).a as *mut GraphAssembler,
                (*TypeCache::get()).js_array_buffer_view_byte_length_type,
                JSGraphAssembler::js_call_runtime1(
                    (*this).a,
                    FunctionId::GrowableSharedArrayBufferByteLength,
                    TNode::from_t_node_heap_object(*(*this).buffer),
                    *(*this).context,
                    optional::from_nullopt_t(NULLOPT),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
                ),
            )
            .to_node_ptr(),
        );
        let mut byte_length = JSGraphAssembler::enter_machine_graph::<UintPtrT, _>((*this).a, temp, UseInfo::word());
        let mut byte_offset = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_offset(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        {
            rt::temp!(t, IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(
                t.p(),
                (*this).a,
                GraphAssembler::word32_and(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode::from_t_node_2(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::uint_ptr_constant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::MAX_BYTE_LENGTH,
                        ),
                    )),
                    SloppyTNode::from_t_node_2(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            IfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                IfBuilder1::expect_true(IfBuilder1::else_(
                    IfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_5 {
                                round_down_to_element_size: (*this).round_down_to_element_size,
                                a: (*this).a,
                                byte_length: &raw mut byte_length,
                                byte_offset: &raw mut byte_offset,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_12 { a: (*this).a },
                        );
                        t_3.live()
                    },
                )),
            )
        }
    }
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        rt::temp!(t, IfBuilder1<UintPtrT, Word32T>);
        rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
        rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
        JSGraphAssembler::machine_select_if::<UintPtrT>(t.p(), (*this).a, *(*this).backed_by_rab_bit);
        IfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(IfBuilder1::else_(
            IfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                    t_2.p(),
                    *(*this).rab_tracking,
                );
                t_2.live()
            }),
            {
                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                    t_3.p(),
                    *(*this).gsab_tracking,
                );
                t_3.live()
            },
        ))
    }
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        rt::temp!(t, IfBuilder1<UintPtrT, Word32T>);
        rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
        rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>);
        JSGraphAssembler::machine_select_if::<UintPtrT>(t.p(), (*this).a, *(*this).backed_by_rab_bit);
        IfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(IfBuilder1::else_(
            IfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                    t_2.p(),
                    *(*this).rab_fixed,
                );
                t_2.live()
            }),
            {
                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>::construct(
                    t_3.p(),
                    *(*this).gsab_fixed_or_normal,
                );
                t_3.live()
            },
        ))
    }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn build_detached_or_out_of_bounds_check(
        this: *mut Self,
        mut view: TNode<JSArrayBufferView>,
    ) -> TNode<Word32T> {
        let a = (*this).assembler;
        // Load the underlying buffer and its bitfield.
        let mut buffer = JSGraphAssembler::load_field::<HeapObject>(
            a,
            &AccessBuilder::for_js_array_buffer_view_buffer(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
        );
        // Mask the detached bit.
        let mut detached_bit = JSGraphAssembler::array_buffer_detached_bit(a, buffer);
        // If we statically know we cannot have rab/gsab backed, we are done here.
        if !Self::maybe_rab_gsab(this) {
            return detached_bit;
        }
        // Otherwise, we need to generate the checks for the view's bitfield.
        let bitfield = JSGraphAssembler::enter_machine_graph::<Word32T, _>(
            a,
            JSGraphAssembler::load_field::<Word32T>(
                a,
                &AccessBuilder::for_js_array_buffer_view_bit_field(),
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
            ),
            UseInfo::truncating_word32(),
        );
        let mut length_tracking_bit = GraphAssembler::word32_and(
            a as *mut GraphAssembler,
            SloppyTNode::from_t_node(bitfield),
            SloppyTNode::from_t_node_2(GraphAssembler::uint32_constant(
                a as *mut GraphAssembler,
                JSArrayBufferViewFlag::IsLengthTracking as u32,
            )),
        );
        let backed_by_rab_bit = GraphAssembler::word32_and(
            a as *mut GraphAssembler,
            SloppyTNode::from_t_node(bitfield),
            SloppyTNode::from_t_node_2(GraphAssembler::uint32_constant(
                a as *mut GraphAssembler,
                JSArrayBufferViewFlag::IsBackedByRab as u32,
            )),
        );
        let mut rab_length_tracking = ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure {
            this_: this,
            view: &raw mut view,
            buffer: &raw mut buffer,
            a,
            detached_bit: &raw mut detached_bit,
        };
        let mut rab_fixed = ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2 {
            this_: this,
            view: &raw mut view,
            buffer: &raw mut buffer,
            a,
            detached_bit: &raw mut detached_bit,
        };
        // Dispatch depending on rab/gsab and length tracking.
        {
            rt::temp!(t, IfBuilder1<Word32T, Word32T>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>>>);
            JSGraphAssembler::machine_select_if::<Word32T>(t.p(), a, backed_by_rab_bit);
            IfBuilder1::<Word32T, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(IfBuilder1::else_(
                IfBuilder1::<Word32T, Word32T>::then(t.live(), {
                    function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>>>::construct(
                        t_2.p(),
                        ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3 {
                            a,
                            length_tracking_bit: &raw mut length_tracking_bit,
                            rab_length_tracking: &raw mut rab_length_tracking,
                            rab_fixed: &raw mut rab_fixed,
                        },
                    );
                    t_2.live()
                }),
                {
                    function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>>>::construct(
                        t_3.p(),
                        ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4 {
                            detached_bit: &raw mut detached_bit,
                        },
                    );
                    t_3.live()
                },
            ))
        }
    }
}

impl ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Word32T> {
        rt::temp!(t, IfBuilder1<Word32T, Word32T>);
        rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>>>);
        rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>>>);
        JSGraphAssembler::machine_select_if::<Word32T>(t.p(), (*this).a, *(*this).length_tracking_bit);
        IfBuilder1::<Word32T, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(IfBuilder1::else_(
            IfBuilder1::<Word32T, Word32T>::then(t.live(), {
                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>>>::construct(
                    t_2.p(),
                    *(*this).rab_length_tracking,
                );
                t_2.live()
            }),
            {
                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>>>::construct(
                    t_3.p(),
                    *(*this).rab_fixed,
                );
                t_3.live()
            },
        ))
    }
}

impl JSGraphAssembler {
    pub unsafe fn js_call_runtime1(
        this: *mut Self,
        mut function_id: FunctionId,
        mut arg0: TNode<Object>,
        mut context: TNode<Context>,
        mut frame_state: optional<FrameState>,
        mut properties: Flags<OperatorProperty, u8>,
    ) -> TNode<Object> {
        rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
            t.p(),
            JSCallRuntime1Closure {
                frame_state: &raw mut frame_state,
                this_: this,
                function_id: &raw mut function_id,
                properties: &raw mut properties,
                arg0: &raw mut arg0,
                context: &raw mut context,
            },
        );
        Self::may_throw(this, t.live())
    }
}

impl JSGraphAssembler {
    pub unsafe fn js_call_runtime2(
        this: *mut Self,
        mut function_id: FunctionId,
        mut arg0: TNode<Object>,
        mut arg1: TNode<Object>,
        mut context: TNode<Context>,
        mut frame_state: FrameState,
    ) -> TNode<Object> {
        rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
            t.p(),
            JSCallRuntime2Closure {
                this_: this,
                function_id: &raw mut function_id,
                arg0: &raw mut arg0,
                arg1: &raw mut arg1,
                context: &raw mut context,
                frame_state: &raw mut frame_state,
            },
        );
        Self::may_throw(this, t.live())
    }
}

impl GraphAssembler {
    pub unsafe fn connect_unreachable_to_end(this: *mut Self) {
        let throw_node = TFGraph::new_node_control_effect(
            Self::graph(this),
            CommonOperatorBuilder::throw(Self::common(this)),
            Self::effect(this),
            Self::control(this),
        );
        NodeProperties::merge_control_to_end(Self::graph(this), Self::common(this), throw_node);
        if OptionalStorageBaseFnFunction_21::has_value(
            &raw const (*this).node_changed_callback.base.base.base.base.base,
        ) {
            function::call_2(
                OptionalFnFunction_18::deref_mut(&raw mut (*this).node_changed_callback),
                TFGraph::end(Self::graph(this)),
            );
        }
        (*this).control = MachineGraph::dead(Self::mcgraph(this));
        (*this).effect = (*this).control;
    }
}
