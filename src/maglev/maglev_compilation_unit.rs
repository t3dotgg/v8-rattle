// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-compilation-unit.cc, src/maglev/maglev-compilation-unit.h

use crate::lib::__optional::nullopt_t::{nullopt, nullopt_t};
use crate::lib::__optional::optional::optional_usize;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::ScopeType;
use crate::src::compiler::heap_refs::{
    BytecodeArrayRef, ContextRef, FeedbackCellRef, FeedbackVectorRef, HeapObjectRef, JSFunctionRef, MapRef, ObjectRef,
    OptionalBytecodeArrayRef, OptionalBytecodeArrayRef_ArrowOperatorHelper, OptionalContextRef,
    OptionalFeedbackCellRef, OptionalScopeInfoRef, OptionalScopeInfoRef_ArrowOperatorHelper,
    OptionalSharedFunctionInfoRef, ScopeInfoRef, SharedFunctionInfoRef,
};
use crate::src::compiler::js_heap_broker::{
    JSHeapBroker, MakeRefAssumeMemoryFence_JSFunction, MakeRef_BytecodeArray, MakeRef_FeedbackCell,
    MakeRef_FeedbackCell_Tagged_FeedbackCell, MakeRef_SharedFunctionInfo,
};
use crate::src::copies::lib::__optional::optional::optional_pair_ContextRef_usize;
use crate::src::copies::lib::__utility::pair::{
    get_0_ScopeInfoRef_bool, get_1_ScopeInfoRef_bool, make_pair_ContextRef_ref_usize_ref, pair_ScopeInfoRef_bool,
};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_JSFunction, Handle_BytecodeArray, Handle_JSFunction, Handle_SharedFunctionInfo,
};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_ir::{CreateClosure, FastCreateClosure, HeapConstant, Node, NodeBase, ValueNode};
use crate::src::objects::instance_type::{MODULE_CONTEXT_TYPE, NATIVE_CONTEXT_TYPE, SCRIPT_CONTEXT_TYPE};
use crate::src::objects::js_function::JSFunction;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::Zone;

impl MaglevCompilationUnit {
    pub unsafe fn ctor(this: *mut Self, info: *mut MaglevCompilationInfo, function: DirectHandle_JSFunction) {
        Self::maglev_ctor_MaglevCompilationInfo_ptr_MaglevCompilationUnit_6f148(
            this,
            info,
            std::ptr::null::<Self>(),
            MakeRef_SharedFunctionInfo(
                MaglevCompilationInfo::broker(info),
                JSHeapBroker::CanonicalPersistentHandle_SharedFunctionInfo_Tagged_SharedFunctionInfo(
                    MaglevCompilationInfo::broker(info),
                    JSFunction::shared(function.op_arrow().op_arrow().op_arrow()),
                ),
            ),
            MakeRef_FeedbackCell(
                MaglevCompilationInfo::broker(info),
                JSHeapBroker::CanonicalPersistentHandle_FeedbackCell(
                    MaglevCompilationInfo::broker(info),
                    JSFunction::raw_feedback_cell(function.op_arrow().op_arrow().op_arrow()),
                ),
            ),
            std::ptr::null_mut::<ValueNode>(),
            std::ptr::null_mut::<ValueNode>(),
            OptionalBytecodeArrayRef::new_nullopt_t(nullopt),
        );
    }

    pub unsafe fn ctor_Handle_SharedFunctionInfo(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        function: DirectHandle_JSFunction,
        shared_function_info: Handle_SharedFunctionInfo,
        bytecode: Handle_BytecodeArray,
    ) {
        Self::maglev_ctor_MaglevCompilationInfo_ptr_MaglevCompilationUnit_6f148(
            this,
            info,
            std::ptr::null::<Self>(),
            MakeRef_SharedFunctionInfo(MaglevCompilationInfo::broker(info), shared_function_info),
            MakeRef_FeedbackCell_Tagged_FeedbackCell(
                MaglevCompilationInfo::broker(info),
                JSFunction::raw_feedback_cell(function.op_arrow().op_arrow().op_arrow()),
            ),
            std::ptr::null_mut::<ValueNode>(),
            std::ptr::null_mut::<ValueNode>(),
            OptionalBytecodeArrayRef::new_BytecodeArrayRef(MakeRef_BytecodeArray(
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
        bytecode: OptionalBytecodeArrayRef,
    ) {
        (*this).info_ = info;
        (*this).caller_ = caller;
        (*this).shared_function_info_ = OptionalSharedFunctionInfoRef::new_SharedFunctionInfoRef(shared_function_info);
        (*this).bytecode_ = OptionalBytecodeArrayRef::new_BytecodeArrayRef(if bytecode.has_value() {
            bytecode.value()
        } else {
            SharedFunctionInfoRef::GetBytecodeArray(&raw const shared_function_info, Self::broker(this))
        });
        (*this).feedback_cell_ = OptionalFeedbackCellRef::new_FeedbackCellRef(feedback_cell);
        (*this).specialization_context_ = OptionalContextRef::new();
        (*this).incoming_context_scope_info_ = ContextScopeInfo::new();
        (*this).register_count_ = BytecodeArrayRef::register_count(
            OptionalBytecodeArrayRef_ArrowOperatorHelper::op_arrow(&mut (*this).bytecode_.op_arrow()),
        );
        (*this).parameter_count_ = BytecodeArrayRef::parameter_count(
            OptionalBytecodeArrayRef_ArrowOperatorHelper::op_arrow(&mut (*this).bytecode_.op_arrow()),
        );
        (*this).max_arguments_ = BytecodeArrayRef::max_arguments(
            OptionalBytecodeArrayRef_ArrowOperatorHelper::op_arrow(&mut (*this).bytecode_.op_arrow()),
        );
        (*this).inlining_depth_ = if caller.is_null() { 0 } else { (*caller).inlining_depth_.wrapping_add(1) };
        if !caller.is_null() {
            Self::InitializeSpecializationContextForInlined(this, context, function);
        }
    }
}

pub unsafe fn GetIncomingContextScopeInfo(
    broker: *mut JSHeapBroker,
    shared_function_info: SharedFunctionInfoRef,
) -> pair_ScopeInfoRef_bool {
    let mut scope_info = SharedFunctionInfoRef::scope_info(&raw const shared_function_info, broker);
    if ScopeInfoRef::HasOuterScopeInfo(&raw const scope_info) {
        scope_info = ScopeInfoRef::OuterScopeInfo(&raw const scope_info, broker);
        rt::check!(ScopeInfoRef::HasContext(&raw const scope_info), V8_Fatal, c"scope_info.HasContext()");
        return pair_ScopeInfoRef_bool::new_ScopeInfoRef_ref_bool_0(scope_info, true);
    }
    let a_2 = SharedFunctionInfoRef::is_toplevel(&raw const shared_function_info)
        && ScopeInfoRef::HasContext(&raw const scope_info);
    pair_ScopeInfoRef_bool::new_ScopeInfoRef_ref_bool_0(scope_info, a_2)
}

pub unsafe fn FindModuleOrScriptContext(
    broker: *mut JSHeapBroker,
    mut current: ContextRef,
) -> optional_pair_ContextRef_usize {
    let mut dist: usize = 0;
    loop {
        let instance_type = MapRef::instance_type(&HeapObjectRef::map(&raw const current.base, broker));
        if instance_type == NATIVE_CONTEXT_TYPE {
            return optional_pair_ContextRef_usize::new(nullopt);
        }
        if instance_type == MODULE_CONTEXT_TYPE || instance_type == SCRIPT_CONTEXT_TYPE {
            return optional_pair_ContextRef_usize::new_pair_ContextRef_usize_0(make_pair_ContextRef_ref_usize_ref(
                current, dist,
            ));
        }
        let mut step: usize = 1;
        current = ContextRef::previous(&raw const current, broker, &raw mut step);
        if step != 0 {
            return optional_pair_ContextRef_usize::new(nullopt);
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
        let mut distance = optional_usize::new();
        if has_incoming_context_scope {
            if specialize_to_function_context {
                if MapRef::instance_type(&HeapObjectRef::map(&raw const current.base, Self::broker(this)))
                    != NATIVE_CONTEXT_TYPE
                {
                    (*this).specialization_context_ = OptionalContextRef::new_ContextRef(current);
                    optional_usize::op_assign_i32_0(&raw mut distance, 0);
                }
            } else if (*v8_flags.p()).always_specialize_for_script_context.to_bool() {
                let mut found = FindModuleOrScriptContext(Self::broker(this), current);
                if optional_pair_ContextRef_usize::to_bool(&raw const found) {
                    (*this).specialization_context_ = OptionalContextRef::new_ContextRef(
                        (*optional_pair_ContextRef_usize::op_arrow(&raw mut found)).first,
                    );
                    distance = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(
                        (*optional_pair_ContextRef_usize::op_arrow(&raw mut found)).second,
                    );
                }
            }
        }
        (*this).incoming_context_scope_info_ =
            ContextScopeInfo::new_OptionalScopeInfoRef(OptionalScopeInfoRef::new_ScopeInfoRef(scope_info), distance);
    }

    pub unsafe fn InitializeSpecializationContextForTopLevel(this: *mut Self) {
        let mut parts = GetIncomingContextScopeInfo(Self::broker(this), (*this).shared_function_info_.op_deref());
        let scope_info: *mut ScopeInfoRef = get_0_ScopeInfoRef_bool(&raw mut parts);
        let has_incoming_context_scope: *mut bool = get_1_ScopeInfoRef_bool(&raw mut parts);
        if (*v8_flags.p()).always_specialize_for_script_context.to_bool() {
            let func_ref = MakeRefAssumeMemoryFence_JSFunction(
                Self::broker(this),
                JSHeapBroker::CanonicalPersistentHandle_JSFunction(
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
                OptionalScopeInfoRef::new_ScopeInfoRef(*scope_info),
                optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt),
            );
        }
    }

    pub unsafe fn InitializeSpecializationContextForInlined(
        this: *mut Self,
        context: *mut ValueNode,
        function: *mut ValueNode,
    ) {
        let mut parts = GetIncomingContextScopeInfo(Self::broker(this), (*this).shared_function_info_.op_deref());
        let scope_info: *mut ScopeInfoRef = get_0_ScopeInfoRef_bool(&raw mut parts);
        let has_incoming_context_scope: *mut bool = get_1_ScopeInfoRef_bool(&raw mut parts);
        if !(*v8_flags.p()).always_specialize_for_script_context.to_bool() || !*has_incoming_context_scope {
            (*this).incoming_context_scope_info_ = ContextScopeInfo::new_OptionalScopeInfoRef(
                OptionalScopeInfoRef::new_ScopeInfoRef(*scope_info),
                optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt),
            );
            return;
        }
        // Case 1: Inlined unit with a known constant context (e.g. a known constant
        // JSFunctionRef, which could even be from another script).
        let constant_context = NodeBase::TryCast_HeapConstant(&raw mut (*context).base.base);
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
        let fast_closure = NodeBase::TryCast_FastCreateClosure(&raw mut (*function).base.base);
        if !fast_closure.is_null() {
            (*this).specialization_context_ = FastCreateClosure::specialization_context(fast_closure);
            (*this).incoming_context_scope_info_ = FastCreateClosure::context_scope_info(fast_closure);
            return;
        }
        let slow_closure = NodeBase::TryCast_CreateClosure(&raw mut (*function).base.base);
        if !slow_closure.is_null() {
            (*this).specialization_context_ = CreateClosure::specialization_context(slow_closure);
            (*this).incoming_context_scope_info_ = CreateClosure::context_scope_info(slow_closure);
            return;
        }
        // Case 3: Dynamic closure via `FeedbackCell` cannot specialize to a
        // `FunctionContext`, so walk `caller_->specialization_context()` outward to
        // find an enclosing `SCRIPT_CONTEXT_TYPE` or `MODULE_CONTEXT_TYPE`.
        let mut distance = optional_usize::new();
        if Self::specialization_context((*this).caller_).has_value() {
            let mut found =
                FindModuleOrScriptContext(Self::broker(this), Self::specialization_context((*this).caller_).op_deref());
            if optional_pair_ContextRef_usize::to_bool(&raw const found) {
                let outer_scope = ContextRef::scope_info(
                    &raw const (*optional_pair_ContextRef_usize::op_arrow(&raw mut found)).first,
                    Self::broker(this),
                );
                let mut curr = *scope_info;
                let mut dist: usize = 0;
                loop {
                    if ObjectRef::equals(&raw const curr.base.base, outer_scope.base.base) {
                        (*this).specialization_context_ = OptionalContextRef::new_ContextRef(
                            (*optional_pair_ContextRef_usize::op_arrow(&raw mut found)).first,
                        );
                        distance = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(dist);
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
        (*this).incoming_context_scope_info_ =
            ContextScopeInfo::new_OptionalScopeInfoRef(OptionalScopeInfoRef::new_ScopeInfoRef(*scope_info), distance);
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
        (*this).shared_function_info_ = OptionalSharedFunctionInfoRef::new();
        (*this).bytecode_ = OptionalBytecodeArrayRef::new();
        (*this).feedback_cell_ = OptionalFeedbackCellRef::new();
        (*this).specialization_context_ = OptionalContextRef::new();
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

// Bundles a static ScopeInfoRef with the distance (in Context::previous() hops)
// from this scope to MaglevCompilationUnit::specialization_context().
// - If specialization_context_distance() has a value, walking outward that many
//   steps reaches the unit's specialization context.
// - If specialization_context_distance() is std::nullopt (stored compactly as
//   kNoDistance to keep sizeof(ContextScopeInfo) == 16), either the unit has no
//   specialization context, or we have walked outward past the specialization
//   context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextScopeInfo {
    pub scope_info_: OptionalScopeInfoRef,
    pub specialization_context_distance_: usize,
}

impl ContextScopeInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { scope_info_: OptionalScopeInfoRef::new(), specialization_context_distance_: Self::kNoDistance }
    }

    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self {
        Self { scope_info_: OptionalScopeInfoRef::new(), specialization_context_distance_: Self::kNoDistance }
    }

    #[inline]
    pub unsafe fn new_OptionalScopeInfoRef(
        scope_info: OptionalScopeInfoRef,
        specialization_context_distance: optional_usize,
    ) -> Self {
        Self {
            scope_info_: scope_info,
            specialization_context_distance_: if scope_info.has_value() {
                optional_usize::value_or_usize_ref_const(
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
    pub unsafe fn value(self) -> ScopeInfoRef { self.scope_info_.value() }

    #[inline]
    pub unsafe fn to_ScopeInfoRef(self) -> ScopeInfoRef { self.value() }

    #[inline]
    pub unsafe fn HasOuterScopeInfo(self) -> bool {
        ScopeInfoRef::HasOuterScopeInfo(OptionalScopeInfoRef_ArrowOperatorHelper::op_arrow(
            &mut self.scope_info_.op_arrow(),
        ))
    }

    #[inline]
    pub unsafe fn HasContextExtensionSlot(self) -> bool {
        ScopeInfoRef::HasContextExtensionSlot(OptionalScopeInfoRef_ArrowOperatorHelper::op_arrow(
            &mut self.scope_info_.op_arrow(),
        ))
    }

    #[inline]
    pub unsafe fn scope_type(self) -> ScopeType {
        ScopeInfoRef::scope_type(OptionalScopeInfoRef_ArrowOperatorHelper::op_arrow(&mut self.scope_info_.op_arrow()))
    }

    #[inline]
    pub unsafe fn specialization_context_distance(this: *const Self) -> optional_usize {
        if !(*this).has_value() || (*this).specialization_context_distance_ == Self::kNoDistance {
            return optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        }
        optional_usize::__Cr_new_usize_ref_0_usize_ref_389_3b9da((*this).specialization_context_distance_)
    }

    #[inline]
    pub unsafe fn Push(self, inner_scope: ScopeInfoRef) -> Self {
        let mut inner_dist = optional_usize::new();
        if self.specialization_context_distance_ != Self::kNoDistance {
            inner_dist = optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(
                self.specialization_context_distance_.wrapping_add(1),
            );
        }
        Self::new_OptionalScopeInfoRef(OptionalScopeInfoRef::new_ScopeInfoRef(inner_scope), inner_dist)
    }

    #[inline]
    pub unsafe fn OuterScopeInfo(self, broker: *mut JSHeapBroker) -> Self {
        let mut outer_dist = optional_usize::new();
        if self.specialization_context_distance_ != Self::kNoDistance {
            outer_dist = optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(
                self.specialization_context_distance_.wrapping_sub(1),
            );
        }
        Self::new_OptionalScopeInfoRef(
            OptionalScopeInfoRef::new_ScopeInfoRef(ScopeInfoRef::OuterScopeInfo(
                OptionalScopeInfoRef_ArrowOperatorHelper::op_arrow(&mut self.scope_info_.op_arrow()),
                broker,
            )),
            outer_dist,
        )
    }

    pub const kNoDistance: usize = usize::MAX;
}

pub static ContextScopeInfo_kNoDistance_: rt::Const<usize> = rt::Const::new(ContextScopeInfo::kNoDistance);

// Per-unit data, i.e. once per top-level function and once per inlined
// function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCompilationUnit {
    pub info_: *mut MaglevCompilationInfo,
    pub caller_: *const MaglevCompilationUnit,
    pub shared_function_info_: OptionalSharedFunctionInfoRef,
    pub bytecode_: OptionalBytecodeArrayRef,
    pub feedback_cell_: OptionalFeedbackCellRef,
    pub specialization_context_: OptionalContextRef,
    pub incoming_context_scope_info_: ContextScopeInfo,
    pub register_count_: i32,
    pub parameter_count_: u16,
    pub max_arguments_: u16,
    pub inlining_depth_: i32,
}

impl MaglevCompilationUnit {
    #[inline]
    pub unsafe fn New(
        zone: *mut Zone,
        mut info: *mut MaglevCompilationInfo,
        mut function: Handle_JSFunction,
    ) -> *mut Self {
        Zone::New_be11(zone, &raw mut info, &raw mut function)
    }

    #[inline]
    pub unsafe fn New_DirectHandle_JSFunction(
        zone: *mut Zone,
        mut info: *mut MaglevCompilationInfo,
        mut function: DirectHandle_JSFunction,
        mut shared_function_info: Handle_SharedFunctionInfo,
        mut bytecode: Handle_BytecodeArray,
    ) -> *mut Self {
        Zone::New_9d6d(zone, &raw mut info, &raw mut function, &raw mut shared_function_info, &raw mut bytecode)
    }

    #[inline]
    pub unsafe fn NewInner(
        zone: *mut Zone,
        mut caller: *const Self,
        mut shared_function_info: SharedFunctionInfoRef,
        mut feedback_cell: FeedbackCellRef,
        mut context: *mut ValueNode,
        mut function: *mut ValueNode,
    ) -> *mut Self {
        Zone::New_69fc(
            zone,
            &mut Self::info(caller),
            &raw mut caller,
            &raw mut shared_function_info,
            &raw mut feedback_cell,
            &raw mut context,
            &raw mut function,
        )
    }

    #[inline]
    pub unsafe fn NewDummy(
        zone: *mut Zone,
        mut caller: *const Self,
        mut register_count: i32,
        mut parameter_count: u16,
        mut max_arguments: u16,
    ) -> *mut Self {
        Zone::New_db23(
            zone,
            &mut Self::info(caller),
            &raw mut caller,
            &raw mut register_count,
            &raw mut parameter_count,
            &raw mut max_arguments,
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
        (*this).shared_function_info_.value()
    }

    #[inline]
    pub unsafe fn is_dummy(this: *const Self) -> bool { !(*this).bytecode_.has_value() }

    #[inline]
    pub unsafe fn bytecode(this: *const Self) -> BytecodeArrayRef { (*this).bytecode_.value() }

    #[inline]
    pub unsafe fn feedback_cell(this: *const Self) -> FeedbackCellRef { (*this).feedback_cell_.value() }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> FeedbackVectorRef {
        FeedbackCellRef::feedback_vector(&Self::feedback_cell(this), Self::broker(this)).value()
    }

    #[inline]
    pub unsafe fn specialization_context(this: *const Self) -> OptionalContextRef { (*this).specialization_context_ }

    #[inline]
    pub unsafe fn incoming_context_scope_info(this: *const Self) -> ContextScopeInfo {
        (*this).incoming_context_scope_info_
    }
}
