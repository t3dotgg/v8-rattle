// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/js-generic-lowering-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/js_generic_lowering_reducer.rs, or alone.

use super::*;

impl JSGenericLoweringReducer {
    #[inline]
    pub unsafe fn reduce_to_number_or_numeric(
        this: *mut Self,
        input: V<Object>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        kind: ObjectConversion,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> OpIndex {
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct::<
                Self,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Avoid builtin call for Smis and HeapNumbers.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::Number,
                    ObjectIsOpInputAssumptions::None,
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Object>>::from_u(input),
        );
        match kind {
            ObjectConversion::ToNumber => {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Object>>::from_u_2::<V<Number>, Number>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context_to_number(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::<LazyFrameState>::from_v(frame_state), context, &ToNumberArguments { input }, lazy_deopt_on_throw)));
            }
            ObjectConversion::ToNumeric => {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Object>>::from_u_2::<V<Numeric>, Numeric>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context_to_numeric(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::<LazyFrameState>::from_v(frame_state), context, &ToNumericArguments { input }, lazy_deopt_on_throw)));
            }
        }
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, Object>,
            TupleBoolV<V<Object>>,
            List1MachineLoweringReducer,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result.base
    }
}
