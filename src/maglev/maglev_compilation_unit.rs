// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-compilation-unit.cc, src/maglev/maglev-compilation-unit.h

use crate::instance_types;
use crate::lib::__optional::nullopt_t::{nullopt, nullopt_t};
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_pair_ContextRef_usize};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_make_pair_T_T_525_9be21, pair};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::ScopeType;
use crate::src::compiler::heap_refs::{
    BytecodeArrayRef, ContextRef, FeedbackCellRef, FeedbackVectorRef, HeapObjectRef, JSFunctionRef, MapRef, ObjectRef,
    OptionalRef, OptionalRef_ArrowOperatorHelper, ScopeInfoRef, SharedFunctionInfoRef,
};
use crate::src::compiler::js_heap_broker::{
    JSHeapBroker, MakeRefAssumeMemoryFence_JSFunction, MakeRef_BytecodeArray, MakeRef_FeedbackCell,
    MakeRef_FeedbackCell_Tagged_FeedbackCell, MakeRef_SharedFunctionInfo,
};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_ir::{CreateClosure, FastCreateClosure, HeapConstant, Node, NodeBase, ValueNode};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::Zone;

impl MaglevCompilationUnit {
    pub unsafe fn ctor(this: *mut Self, info: *mut MaglevCompilationInfo, function: DirectHandle<JSFunction>) {
        Self::maglev_ctor_MaglevCompilationInfo_ptr_MaglevCompilationUnit_6f148(
            this,
            info,
            std::ptr::null::<Self>(),
            MakeRef_SharedFunctionInfo(
                MaglevCompilationInfo::broker(info),
                JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_084a3::<SharedFunctionInfo>(
                    MaglevCompilationInfo::broker(info),
                    JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                ),
            ),
            MakeRef_FeedbackCell(
                MaglevCompilationInfo::broker(info),
                JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_084a3::<FeedbackCell>(
                    MaglevCompilationInfo::broker(info),
                    JSFunction::raw_feedback_cell(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                ),
            ),
            std::ptr::null_mut::<ValueNode>(),
            std::ptr::null_mut::<ValueNode>(),
            OptionalRef::<BytecodeArrayRef>::new_nullopt_t(nullopt),
        );
    }

    pub unsafe fn ctor_Handle_SharedFunctionInfo(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        function: DirectHandle<JSFunction>,
        shared_function_info: Handle<SharedFunctionInfo>,
        bytecode: Handle<BytecodeArray>,
    ) {
        Self::maglev_ctor_MaglevCompilationInfo_ptr_MaglevCompilationUnit_6f148(
            this,
            info,
            std::ptr::null::<Self>(),
            MakeRef_SharedFunctionInfo(MaglevCompilationInfo::broker(info), shared_function_info),
            MakeRef_FeedbackCell_Tagged_FeedbackCell(
                MaglevCompilationInfo::broker(info),
                JSFunction::raw_feedback_cell(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            ),
            std::ptr::null_mut::<ValueNode>(),
            std::ptr::null_mut::<ValueNode>(),
            OptionalRef::<BytecodeArrayRef>::new_BytecodeArrayRef(MakeRef_BytecodeArray(
                MaglevCompilationInfo::broker(info),
                bytecode,
            )),
        );
    }

    pub unsafe fn maglev_ctor_MaglevCompilationInfo_ptr_MaglevCompilationUnit_6f148(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        caller: *const Self,
        shared_function_info: SharedFunctionInfoRef,
        feedback_cell: FeedbackCellRef,
        context: *mut ValueNode,
        function: *mut ValueNode,
        bytecode: OptionalRef<BytecodeArrayRef>,
    ) {
        (*this).info_ = info;
        (*this).caller_ = caller;
        (*this).shared_function_info_ =
            OptionalRef::<SharedFunctionInfoRef>::new_SharedFunctionInfoRef(shared_function_info);
        (*this).bytecode_ = OptionalRef::<BytecodeArrayRef>::new_BytecodeArrayRef(if bytecode.has_value() {
            bytecode.compiler_value_const_fe64a()
        } else {
            SharedFunctionInfoRef::GetBytecodeArray(&raw const shared_function_info, Self::broker(this))
        });
        (*this).feedback_cell_ = OptionalRef::<FeedbackCellRef>::new_FeedbackCellRef(feedback_cell);
        (*this).specialization_context_ = OptionalRef::<ContextRef>::new();
        (*this).incoming_context_scope_info_ = ContextScopeInfo::new();
        (*this).register_count_ =
            BytecodeArrayRef::register_count(OptionalRef_ArrowOperatorHelper::<BytecodeArrayRef>::op_arrow(
                &mut (*this).bytecode_.compiler_op_arrow_const_2886b(),
            ));
        (*this).parameter_count_ =
            BytecodeArrayRef::parameter_count(OptionalRef_ArrowOperatorHelper::<BytecodeArrayRef>::op_arrow(
                &mut (*this).bytecode_.compiler_op_arrow_const_2886b(),
            ));
        (*this).max_arguments_ =
            BytecodeArrayRef::max_arguments(OptionalRef_ArrowOperatorHelper::<BytecodeArrayRef>::op_arrow(
                &mut (*this).bytecode_.compiler_op_arrow_const_2886b(),
            ));
        (*this).inlining_depth_ = if caller.is_null() { 0 } else { (*caller).inlining_depth_.wrapping_add(1) };
        // Check that the parameter count in the bytecode and in the shared function
        // info are consistent.
        if !caller.is_null() {
            Self::InitializeSpecializationContextForInlined(this, context, function);
        }
    }
}

pub unsafe fn GetIncomingContextScopeInfo(
    broker: *mut JSHeapBroker,
    shared_function_info: SharedFunctionInfoRef,
) -> pair<ScopeInfoRef, bool> {
    let mut scope_info = SharedFunctionInfoRef::scope_info(&raw const shared_function_info, broker);
    if ScopeInfoRef::HasOuterScopeInfo(&raw const scope_info) {
        scope_info = ScopeInfoRef::OuterScopeInfo(&raw const scope_info, broker);
        rt::check!(ScopeInfoRef::HasContext(&raw const scope_info), V8_Fatal, c"scope_info.HasContext()");
        return pair::<ScopeInfoRef, bool>::__Cr_new_T_T_155_a811d(scope_info, true);
    }
    let a_2 = SharedFunctionInfoRef::is_toplevel(&raw const shared_function_info)
        && ScopeInfoRef::HasContext(&raw const scope_info);
    pair::<ScopeInfoRef, bool>::__Cr_new_T_T_155_a811d(scope_info, a_2)
}

pub unsafe fn FindModuleOrScriptContext(
    broker: *mut JSHeapBroker,
    mut current: ContextRef,
) -> optional_pair_ContextRef_usize {
    let mut dist: usize = 0;
    loop {
        let instance_type = MapRef::instance_type(&HeapObjectRef::map(&raw const current.base, broker));
        if instance_type == instance_types::NATIVE_CONTEXT_TYPE {
            return optional_pair_ContextRef_usize::__Cr_new_nullopt_t_5c5bd(nullopt);
        }
        if instance_type == instance_types::MODULE_CONTEXT_TYPE || instance_type == instance_types::SCRIPT_CONTEXT_TYPE
        {
            return optional_pair_ContextRef_usize::__Cr_new_T_389_979e9(__Cr_make_pair_T_T_525_9be21::<
                ContextRef,
                usize,
            >(current, dist));
        }
        let mut step: usize = 1;
        current = ContextRef::previous(&raw const current, broker, &raw mut step);
        if step != 0 {
            return optional_pair_ContextRef_usize::__Cr_new_nullopt_t_5c5bd(nullopt);
        }
        dist = dist.wrapping_add(1);
    }
}

impl MaglevCompilationUnit {
    pub unsafe fn InitializeSpecializationContextFromKnownContext(
        this: *mut Self,
        current: ContextRef,
        scope_info: ScopeInfoRef,
        has_incoming_context_scope: bool,
        specialize_to_function_context: bool,
    ) {
        let mut distance = __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        if has_incoming_context_scope {
            if specialize_to_function_context {
                if MapRef::instance_type(&HeapObjectRef::map(&raw const current.base, Self::broker(this)))
                    != instance_types::NATIVE_CONTEXT_TYPE
                {
                    (*this).specialization_context_ = OptionalRef::<ContextRef>::new_ContextRef(current);
                    __Cr_optional_15d95::<usize>::__Cr_op_assign_i32_0_i32_ref_444_4389a(&raw mut distance, 0);
                }
            } else if (*v8_flags.p()).always_specialize_for_script_context.to_bool() {
                let mut found = FindModuleOrScriptContext(Self::broker(this), current);
                if optional_pair_ContextRef_usize::__Cr_to_bool_const_f2ef7(&raw const found) {
                    (*this).specialization_context_ = OptionalRef::<ContextRef>::new_ContextRef(
                        (*optional_pair_ContextRef_usize::__Cr_op_arrow_27cff(&raw mut found)).first,
                    );
                    distance = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(
                        (*optional_pair_ContextRef_usize::__Cr_op_arrow_27cff(&raw mut found)).second,
                    );
                }
            }
        }
        (*this).incoming_context_scope_info_ = ContextScopeInfo::new_OptionalScopeInfoRef(
            OptionalRef::<ScopeInfoRef>::new_ScopeInfoRef(scope_info),
            distance,
        );
    }

    pub unsafe fn InitializeSpecializationContextForTopLevel(this: *mut Self) {
        let mut parts = GetIncomingContextScopeInfo(
            Self::broker(this),
            (*this).shared_function_info_.compiler_op_deref_const_3823a(),
        );
        let scope_info = __Cr_get_T_610_8d36b::<ScopeInfoRef, bool>(&raw mut parts);
        let has_incoming_context_scope = __Cr_get_T_610_04e97::<ScopeInfoRef, bool>(&raw mut parts);
        if (*v8_flags.p()).always_specialize_for_script_context.to_bool() {
            let func_ref = MakeRefAssumeMemoryFence_JSFunction(
                Self::broker(this),
                JSHeapBroker::CanonicalPersistentHandle_325::<JSFunction>(
                    Self::broker(this),
                    MaglevCompilationInfo::toplevel_function((*this).info_),
                ),
            );
            Self::InitializeSpecializationContextFromKnownContext(
                this,
                JSFunctionRef::context(&raw const func_ref, Self::broker(this)),
                *scope_info,
                *has_incoming_context_scope,
                MaglevCompilationInfo::specialize_to_function_context((*this).info_),
            );
        } else {
            (*this).incoming_context_scope_info_ = ContextScopeInfo::new_OptionalScopeInfoRef(
                OptionalRef::<ScopeInfoRef>::new_ScopeInfoRef(*scope_info),
                __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt),
            );
        }
    }

    pub unsafe fn InitializeSpecializationContextForInlined(
        this: *mut Self,
        context: *mut ValueNode,
        function: *mut ValueNode,
    ) {
        let mut parts = GetIncomingContextScopeInfo(
            Self::broker(this),
            (*this).shared_function_info_.compiler_op_deref_const_3823a(),
        );
        let scope_info = __Cr_get_T_610_8d36b::<ScopeInfoRef, bool>(&raw mut parts);
        let has_incoming_context_scope = __Cr_get_T_610_04e97::<ScopeInfoRef, bool>(&raw mut parts);
        if !(*v8_flags.p()).always_specialize_for_script_context.to_bool() || !*has_incoming_context_scope {
            (*this).incoming_context_scope_info_ = ContextScopeInfo::new_OptionalScopeInfoRef(
                OptionalRef::<ScopeInfoRef>::new_ScopeInfoRef(*scope_info),
                __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt),
            );
            return;
        }
        // Case 1: Inlined unit with a known constant context (e.g. a known constant
        // JSFunctionRef, which could even be from another script).
        let constant_context =
            NodeBase::TryCast::<HeapConstant, { NodeBase::opcode_of_HeapConstant }>(&raw mut (*context).base.base);
        if !constant_context.is_null() {
            Self::InitializeSpecializationContextFromKnownContext(
                this,
                ObjectRef::AsContext(&HeapConstant::ref_(constant_context).base),
                *scope_info,
                *has_incoming_context_scope,
                (*v8_flags.p()).maglev_function_context_specialization.to_bool(),
            );
            return;
        }
        // Case 2: Closure created by us (`FastCreateClosure` / `CreateClosure`)
        // inherits the specialization context and current scope info from its
        // creation site. Note that `caller_` is the compilation unit where the
        // closure is called, which may differ from the compilation unit where the
        // closure was created (e.g. when a factory function is inlined into `caller_`
        // and returns a fresh closure allocated in a new FunctionContext with the
        // same ScopeInfo as `caller_->specialization_context()`).
        let fast_closure = NodeBase::TryCast::<FastCreateClosure, { NodeBase::opcode_of_FastCreateClosure }>(
            &raw mut (*function).base.base,
        );
        if !fast_closure.is_null() {
            (*this).specialization_context_ = FastCreateClosure::specialization_context(fast_closure);
            (*this).incoming_context_scope_info_ = FastCreateClosure::context_scope_info(fast_closure);
            return;
        }
        let slow_closure =
            NodeBase::TryCast::<CreateClosure, { NodeBase::opcode_of_CreateClosure }>(&raw mut (*function).base.base);
        if !slow_closure.is_null() {
            (*this).specialization_context_ = CreateClosure::specialization_context(slow_closure);
            (*this).incoming_context_scope_info_ = CreateClosure::context_scope_info(slow_closure);
            return;
        }
        // Case 3: Dynamic closure via `FeedbackCell` cannot specialize to a
        // `FunctionContext`, so walk `caller_->specialization_context()` outward to
        // find an enclosing `SCRIPT_CONTEXT_TYPE` or `MODULE_CONTEXT_TYPE`.
        let mut distance = __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        if Self::specialization_context((*this).caller_).has_value() {
            let mut found = FindModuleOrScriptContext(
                Self::broker(this),
                Self::specialization_context((*this).caller_).compiler_op_deref_const_9e57e(),
            );
            if optional_pair_ContextRef_usize::__Cr_to_bool_const_f2ef7(&raw const found) {
                let outer_scope = ContextRef::scope_info(
                    &raw const (*optional_pair_ContextRef_usize::__Cr_op_arrow_27cff(&raw mut found)).first,
                    Self::broker(this),
                );
                let mut curr = *scope_info;
                let mut dist: usize = 0;
                loop {
                    if ObjectRef::equals(&raw const curr.base.base, outer_scope.base.base) {
                        (*this).specialization_context_ = OptionalRef::<ContextRef>::new_ContextRef(
                            (*optional_pair_ContextRef_usize::__Cr_op_arrow_27cff(&raw mut found)).first,
                        );
                        distance = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(dist);
                        break;
                    }
                    if !ScopeInfoRef::HasOuterScopeInfo(&raw const curr) {
                        break;
                    }
                    curr = ScopeInfoRef::OuterScopeInfo(&raw const curr, Self::broker(this));
                    dist = dist.wrapping_add(1);
                }
            }
        }
        (*this).incoming_context_scope_info_ = ContextScopeInfo::new_OptionalScopeInfoRef(
            OptionalRef::<ScopeInfoRef>::new_ScopeInfoRef(*scope_info),
            distance,
        );
    }

    pub unsafe fn maglev_ctor_MaglevCompilationInfo_ptr_MaglevCompilationUnit_660b7(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        caller: *const Self,
        register_count: i32,
        parameter_count: u16,
        max_arguments: u16,
    ) {
        (*this).info_ = info;
        (*this).caller_ = caller;
        (*this).shared_function_info_ = OptionalRef::<SharedFunctionInfoRef>::new();
        (*this).bytecode_ = OptionalRef::<BytecodeArrayRef>::new();
        (*this).feedback_cell_ = OptionalRef::<FeedbackCellRef>::new();
        (*this).specialization_context_ = OptionalRef::<ContextRef>::new();
        (*this).incoming_context_scope_info_ = ContextScopeInfo::new();
        (*this).register_count_ = register_count;
        (*this).parameter_count_ = parameter_count;
        (*this).max_arguments_ = max_arguments;
        (*this).inlining_depth_ = if caller.is_null() { 0 } else { (*caller).inlining_depth_.wrapping_add(1) };
    }

    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { MaglevCompilationInfo::broker((*this).info_) }

    pub unsafe fn zone(this: *const Self) -> *mut Zone { MaglevCompilationInfo::zone((*this).info_) }

    pub unsafe fn has_graph_labeller(this: *const Self) -> bool {
        MaglevCompilationInfo::has_graph_labeller((*this).info_)
    }

    pub unsafe fn graph_labeller(this: *const Self) -> *mut MaglevGraphLabeller {
        MaglevCompilationInfo::graph_labeller((*this).info_)
    }

    pub unsafe fn is_tracing_enabled(this: *const Self) -> bool {
        MaglevCompilationInfo::is_tracing_enabled((*this).info_)
    }

    pub unsafe fn RegisterNodeInGraphLabeller(this: *mut Self, node: *const Node) {
        if Self::has_graph_labeller(this) {
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), node as *const NodeBase);
        }
    }

    pub unsafe fn GetTopLevelCompilationUnit(this: *const Self) -> *const Self {
        let mut unit = this;
        while Self::is_inline(unit) {
            unit = Self::caller(unit);
        }
        unit
    }

    pub unsafe fn is_osr(this: *const Self) -> bool {
        (*this).inlining_depth_ == 0 && MaglevCompilationInfo::toplevel_is_osr((*this).info_)
    }

    pub unsafe fn osr_offset(this: *const Self) -> BytecodeOffset {
        if Self::is_osr(this) {
            MaglevCompilationInfo::toplevel_osr_offset((*this).info_)
        } else {
            BytecodeOffset::None_()
        }
    }
}

/// Bundles a static ScopeInfoRef with the distance (in Context::previous() hops)
/// from this scope to MaglevCompilationUnit::specialization_context().
/// - If specialization_context_distance() has a value, walking outward that many
///   steps reaches the unit's specialization context.
/// - If specialization_context_distance() is std::nullopt (stored compactly as
///   kNoDistance to keep sizeof(ContextScopeInfo) == 16), either the unit has no
///   specialization context, or we have walked outward past the specialization
///   context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextScopeInfo {
    pub scope_info_: OptionalRef<ScopeInfoRef>,
    pub specialization_context_distance_: usize,
}

impl ContextScopeInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { scope_info_: OptionalRef::<ScopeInfoRef>::new(), specialization_context_distance_: Self::kNoDistance }
    }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self {
        Self { scope_info_: OptionalRef::<ScopeInfoRef>::new(), specialization_context_distance_: Self::kNoDistance }
    }

    #[inline]
    pub unsafe fn new_OptionalScopeInfoRef(
        scope_info: OptionalRef<ScopeInfoRef>,
        specialization_context_distance: __Cr_optional_15d95<usize>,
    ) -> Self {
        Self {
            scope_info_: scope_info,
            specialization_context_distance_: if scope_info.has_value() {
                __Cr_optional_15d95::<usize>::value_or_usize_ref(
                    &raw const specialization_context_distance,
                    ContextScopeInfo_kNoDistance_.p(),
                )
            } else {
                Self::kNoDistance
            },
        }
    }

    #[inline]
    pub unsafe fn has_value(self) -> bool { self.scope_info_.has_value() }

    #[inline]
    pub unsafe fn value(self) -> ScopeInfoRef { self.scope_info_.compiler_value_const_3367b() }

    #[inline]
    pub unsafe fn to_ScopeInfoRef(self) -> ScopeInfoRef { self.value() }

    #[inline]
    pub unsafe fn HasOuterScopeInfo(self) -> bool {
        ScopeInfoRef::HasOuterScopeInfo(OptionalRef_ArrowOperatorHelper::<ScopeInfoRef>::op_arrow(
            &mut self.scope_info_.compiler_op_arrow_const_89e75(),
        ))
    }

    #[inline]
    pub unsafe fn HasContextExtensionSlot(self) -> bool {
        ScopeInfoRef::HasContextExtensionSlot(OptionalRef_ArrowOperatorHelper::<ScopeInfoRef>::op_arrow(
            &mut self.scope_info_.compiler_op_arrow_const_89e75(),
        ))
    }

    #[inline]
    pub unsafe fn scope_type(self) -> ScopeType {
        ScopeInfoRef::scope_type(OptionalRef_ArrowOperatorHelper::<ScopeInfoRef>::op_arrow(
            &mut self.scope_info_.compiler_op_arrow_const_89e75(),
        ))
    }

    #[inline]
    pub unsafe fn specialization_context_distance(this: *const Self) -> __Cr_optional_15d95<usize> {
        if !(*this).has_value() || (*this).specialization_context_distance_ == Self::kNoDistance {
            return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        }
        __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd((*this).specialization_context_distance_)
    }

    #[inline]
    pub unsafe fn Push(self, inner_scope: ScopeInfoRef) -> Self {
        let mut inner_dist = __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        if self.specialization_context_distance_ != Self::kNoDistance {
            inner_dist = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(
                self.specialization_context_distance_.wrapping_add(1),
            );
        }
        Self::new_OptionalScopeInfoRef(OptionalRef::<ScopeInfoRef>::new_ScopeInfoRef(inner_scope), inner_dist)
    }

    #[inline]
    pub unsafe fn OuterScopeInfo(self, broker: *mut JSHeapBroker) -> Self {
        let mut outer_dist = __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        if self.specialization_context_distance_ != Self::kNoDistance {
            outer_dist = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(
                self.specialization_context_distance_.wrapping_sub(1),
            );
        }
        Self::new_OptionalScopeInfoRef(
            OptionalRef::<ScopeInfoRef>::new_ScopeInfoRef(ScopeInfoRef::OuterScopeInfo(
                OptionalRef_ArrowOperatorHelper::<ScopeInfoRef>::op_arrow(
                    &mut self.scope_info_.compiler_op_arrow_const_89e75(),
                ),
                broker,
            )),
            outer_dist,
        )
    }

    pub const kNoDistance: usize = usize::MAX;
}

pub static ContextScopeInfo_kNoDistance_: rt::Const<usize> = rt::Const::new(ContextScopeInfo::kNoDistance);

/// Per-unit data, i.e. once per top-level function and once per inlined
/// function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCompilationUnit {
    pub info_: *mut MaglevCompilationInfo,
    pub caller_: *const MaglevCompilationUnit,
    pub shared_function_info_: OptionalRef<SharedFunctionInfoRef>,
    pub bytecode_: OptionalRef<BytecodeArrayRef>,
    pub feedback_cell_: OptionalRef<FeedbackCellRef>,
    pub specialization_context_: OptionalRef<ContextRef>,
    pub incoming_context_scope_info_: ContextScopeInfo,
    pub register_count_: i32,
    pub parameter_count_: u16,
    pub max_arguments_: u16,
    pub inlining_depth_: i32,
}

impl MaglevCompilationUnit {
    #[inline]
    pub unsafe fn New(zone: *mut Zone, info: *mut MaglevCompilationInfo, function: Handle<JSFunction>) -> *mut Self {
        Zone::New_MaglevCompilationUnit(zone, info, DirectHandle::<JSFunction>::internal_new_T_674_f08ef(function))
    }

    #[inline]
    pub unsafe fn New_DirectHandle_JSFunction(
        zone: *mut Zone,
        info: *mut MaglevCompilationInfo,
        function: DirectHandle<JSFunction>,
        shared_function_info: Handle<SharedFunctionInfo>,
        bytecode: Handle<BytecodeArray>,
    ) -> *mut Self {
        Zone::New_MaglevCompilationUnit_Handle_SharedFunctionInfo(zone, info, function, shared_function_info, bytecode)
    }

    #[inline]
    pub unsafe fn NewInner(
        zone: *mut Zone,
        caller: *const Self,
        shared_function_info: SharedFunctionInfoRef,
        feedback_cell: FeedbackCellRef,
        context: *mut ValueNode,
        function: *mut ValueNode,
    ) -> *mut Self {
        Zone::internal_New_MaglevCompilationUnit_MaglevCompilationInfo_ptr_MaglevCompilationUnit_93860(
            zone,
            Self::info(caller),
            caller,
            shared_function_info,
            feedback_cell,
            context,
            function,
            OptionalRef::<BytecodeArrayRef>::new_nullopt_t(nullopt),
        )
    }

    #[inline]
    pub unsafe fn NewDummy(
        zone: *mut Zone,
        caller: *const Self,
        register_count: i32,
        parameter_count: u16,
        max_arguments: u16,
    ) -> *mut Self {
        Zone::internal_New_MaglevCompilationUnit_MaglevCompilationInfo_ptr_MaglevCompilationUnit_d1008(
            zone,
            Self::info(caller),
            caller,
            register_count,
            parameter_count,
            max_arguments,
        )
    }

    #[inline]
    pub unsafe fn info(this: *const Self) -> *mut MaglevCompilationInfo { (*this).info_ }

    #[inline]
    pub unsafe fn caller(this: *const Self) -> *const Self { (*this).caller_ }

    #[inline]
    pub unsafe fn register_count(this: *const Self) -> i32 { (*this).register_count_ }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 { (*this).parameter_count_ }

    #[inline]
    pub unsafe fn max_arguments(this: *const Self) -> u16 { (*this).max_arguments_ }

    #[inline]
    pub unsafe fn inlining_depth(this: *const Self) -> i32 { (*this).inlining_depth_ }

    #[inline]
    pub unsafe fn is_inline(this: *const Self) -> bool { (*this).inlining_depth_ != 0 }

    #[inline]
    pub unsafe fn shared_function_info(this: *const Self) -> SharedFunctionInfoRef {
        (*this).shared_function_info_.compiler_value_const_23901()
    }

    #[inline]
    pub unsafe fn is_dummy(this: *const Self) -> bool { !(*this).bytecode_.has_value() }

    #[inline]
    pub unsafe fn bytecode(this: *const Self) -> BytecodeArrayRef { (*this).bytecode_.compiler_value_const_fe64a() }

    #[inline]
    pub unsafe fn feedback_cell(this: *const Self) -> FeedbackCellRef {
        (*this).feedback_cell_.compiler_value_const_fb2b3()
    }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> FeedbackVectorRef {
        FeedbackCellRef::feedback_vector(&Self::feedback_cell(this), Self::broker(this)).compiler_value_const_6f6c0()
    }

    #[inline]
    pub unsafe fn specialization_context(this: *const Self) -> OptionalRef<ContextRef> {
        (*this).specialization_context_
    }

    #[inline]
    pub unsafe fn incoming_context_scope_info(this: *const Self) -> ContextScopeInfo {
        (*this).incoming_context_scope_info_
    }
}
