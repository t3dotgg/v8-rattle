// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline-compiler.cc, src/baseline/baseline-compiler.h
// What libv8.so has in another form than src/baseline/baseline_compiler.rs, or alone.

use super::*;

impl BaselineCompiler {
    /// Emits an inlined Smi compare for |Operation|, followed by a slow-path
    /// call to |kSmiBuiltin|. Returns false without emitting anything when
    /// inlining is disabled or when the compile-time embedded feedback hint is not
    /// exactly SignedSmall.
    pub unsafe fn try_emit_inline_smi_compare_2<
        const OPERATION: u8,
        const SMI_BUILTIN: i32,
        const GENERIC_BUILTIN: i32,
    >(
        this: *mut Self,
        feedback_type: CompareOperationFeedbackType,
        feedback_index_offset: i32,
    ) -> bool
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>: ConstructAvailableCollationsClosure<
            TryEmitInlineSmiCompareClosure_2<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>,
        >,
    {
        if !V8_FLAGS.sparkplug_inline_smi.to_value() {
            return false;
        }
        if !matches!(feedback_type, CompareOperationFeedbackType::SignedSmall) {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::get_compare_branch_candidate(this);
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let mut lhs = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::move_(&raw mut (*this).basm, lhs, Self::register_operand(this, 0));
        // Equal Smis have identical tagged values, so check lhs first and let a
        // tagged-equal hit return true without checking rhs. Only the not-equal
        // edge needs to verify rhs before returning false.
        BaselineAssembler::jump_if_not_smi(&raw mut (*this).basm, lhs, &raw mut slow, LabelDistance::Near);
        let jump_if_true = TryEmitInlineSmiCompareClosure_2::<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN> {
            this_: this,
            lhs: &raw mut lhs,
            slow: &raw mut slow,
        };
        if candidate.to_bool() {
            TryEmitInlineSmiCompareClosure_2::call(&raw const jump_if_true, &raw mut if_true, LabelDistance::Near);
            BaselineAssembler::load_root(
                &raw mut (*this).basm,
                INTERPRETER_ACCUMULATOR_REGISTER,
                RootIndex::FalseValue,
            );
            BaselineAssembler::jump(
                &raw mut (*this).basm,
                Self::ensure_label(
                    this,
                    (*optional::arrow_mut_2(&raw mut candidate)).false_offset,
                    StrongAlias::new(false),
                ),
                LabelDistance::Far,
            );
            BaselineAssembler::bind(&raw mut (*this).basm, &raw mut if_true);
            BaselineAssembler::load_root(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
            BaselineAssembler::jump(
                &raw mut (*this).basm,
                Self::ensure_label(
                    this,
                    (*optional::arrow_mut_2(&raw mut candidate)).true_offset,
                    StrongAlias::new(false),
                ),
                LabelDistance::Far,
            );
        } else {
            {
                rt::temp!(t, function_5<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>);
                function_5::<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>::construct::<
                    TryEmitInlineSmiCompareClosure_2<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>,
                >(t.p(), jump_if_true);
                Self::select_boolean_constant(this, INTERPRETER_ACCUMULATOR_REGISTER, t.live());
            }
            BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Far);
        }
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut slow);
        if (*this).allow_sparkplug_plus {
            Self::call_builtin::<
                SMI_BUILTIN,
                _,
                _,
                _,
                CompareWithEmbeddedFeedbackOffsetDescriptor,
                { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        } else {
            Self::call_builtin::<
                GENERIC_BUILTIN,
                _,
                _,
                _,
                CompareWithEmbeddedFeedbackOffsetDescriptor,
                { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
        true
    }

    pub unsafe fn try_emit_inline_smi_compare<const OPERATION: u8, const SMI_BUILTIN: i32, const GENERIC_BUILTIN: i32>(
        this: *mut Self,
        feedback_type: CompareOperationFeedbackType,
        feedback_index_offset: i32,
    ) -> bool
    where
        TryEmitInlineSmiCompareClosure<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>: Call<*mut Label, LabelDistance>,
        __policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>: ConstructAvailableCollationsClosure<
            TryEmitInlineSmiCompareClosure<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>,
        >,
    {
        if !V8_FLAGS.sparkplug_inline_smi.to_value() {
            return false;
        }
        if !matches!(feedback_type, CompareOperationFeedbackType::SignedSmall) {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::get_compare_branch_candidate(this);
        rt::object!(scratch_scope = ScratchRegisterScope::construct(&raw mut (*this).basm));
        let mut lhs = ScratchRegisterScope::acquire_scratch(scratch_scope);
        BaselineAssembler::move_(&raw mut (*this).basm, lhs, Self::register_operand(this, 0));
        BaselineAssembler::jump_if_not_both_smi(
            &raw mut (*this).basm,
            lhs,
            INTERPRETER_ACCUMULATOR_REGISTER,
            &raw mut slow,
            LabelDistance::Near,
        );
        let jump_if_true = TryEmitInlineSmiCompareClosure::<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN> {
            this_: this,
            lhs: &raw mut lhs,
        };
        if candidate.to_bool() {
            <TryEmitInlineSmiCompareClosure<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN> as Call<
                *mut Label,
                LabelDistance,
            >>::call(&raw const jump_if_true, &raw mut if_true, LabelDistance::Near);
            BaselineAssembler::load_root(
                &raw mut (*this).basm,
                INTERPRETER_ACCUMULATOR_REGISTER,
                RootIndex::FalseValue,
            );
            BaselineAssembler::jump(
                &raw mut (*this).basm,
                Self::ensure_label(
                    this,
                    (*optional::arrow_mut_2(&raw mut candidate)).false_offset,
                    StrongAlias::new(false),
                ),
                LabelDistance::Far,
            );
            BaselineAssembler::bind(&raw mut (*this).basm, &raw mut if_true);
            BaselineAssembler::load_root(&raw mut (*this).basm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::TrueValue);
            BaselineAssembler::jump(
                &raw mut (*this).basm,
                Self::ensure_label(
                    this,
                    (*optional::arrow_mut_2(&raw mut candidate)).true_offset,
                    StrongAlias::new(false),
                ),
                LabelDistance::Far,
            );
        } else {
            {
                rt::temp!(t, function_5<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>);
                function_5::<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>::construct::<
                    TryEmitInlineSmiCompareClosure<OPERATION, SMI_BUILTIN, GENERIC_BUILTIN>,
                >(t.p(), jump_if_true);
                Self::select_boolean_constant(this, INTERPRETER_ACCUMULATOR_REGISTER, t.live());
            }
            BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Far);
        }
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut slow);
        if (*this).allow_sparkplug_plus {
            Self::call_builtin::<
                SMI_BUILTIN,
                _,
                _,
                _,
                CompareWithEmbeddedFeedbackOffsetDescriptor,
                { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        } else {
            Self::call_builtin::<
                GENERIC_BUILTIN,
                _,
                _,
                _,
                CompareWithEmbeddedFeedbackOffsetDescriptor,
                { CompareWithEmbeddedFeedbackOffsetDescriptor::NO_CONTEXT },
            >(
                this, Self::register_operand(this, 0), INTERPRETER_ACCUMULATOR_REGISTER, feedback_index_offset
            );
        }
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
        true
    }

    /// Select the root boolean constant based on the jump in the given
    /// `jump_func` -- the function should jump to the given label if we want to
    /// select "true", otherwise it should fall through.
    pub unsafe fn select_boolean_constant(
        this: *mut Self,
        output: register_x64::Register,
        jump_func: *mut function_5<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>,
    ) {
        let mut done = Label::new();
        let mut set_true = Label::new();
        function_5::<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>::call_label(
            jump_func,
            &raw mut set_true,
            LabelDistance::Near,
        );
        BaselineAssembler::load_root(&raw mut (*this).basm, output, RootIndex::FalseValue);
        BaselineAssembler::jump(&raw mut (*this).basm, &raw mut done, LabelDistance::Near);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut set_true);
        BaselineAssembler::load_root(&raw mut (*this).basm, output, RootIndex::TrueValue);
        BaselineAssembler::bind(&raw mut (*this).basm, &raw mut done);
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_to_boolean_logical_not(this: *mut Self) {
        {
            rt::temp!(t, function_5<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>);
            function_5::<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>::construct(
                t.p(),
                VisitToBooleanLogicalNotClosure { this_: this },
            );
            Self::select_boolean_constant(this, INTERPRETER_ACCUMULATOR_REGISTER, t.live());
        }
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_logical_not(this: *mut Self) {
        {
            rt::temp!(t, function_5<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>);
            function_5::<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>::construct(
                t.p(),
                VisitLogicalNotClosure { this_: this },
            );
            Self::select_boolean_constant(this, INTERPRETER_ACCUMULATOR_REGISTER, t.live());
        }
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_test_reference_equal(this: *mut Self) {
        {
            rt::temp!(t, function_5<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>);
            function_5::<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>::construct(
                t.p(),
                VisitTestReferenceEqualClosure { this_: this },
            );
            Self::select_boolean_constant(this, INTERPRETER_ACCUMULATOR_REGISTER, t.live());
        }
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_test_null(this: *mut Self) {
        {
            rt::temp!(t, function_5<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>);
            function_5::<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>::construct(
                t.p(),
                VisitTestNullClosure { this_: this },
            );
            Self::select_boolean_constant(this, INTERPRETER_ACCUMULATOR_REGISTER, t.live());
        }
    }
}

impl BaselineCompiler {
    pub unsafe fn visit_test_undefined(this: *mut Self) {
        {
            rt::temp!(t, function_5<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>);
            function_5::<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>>::construct(
                t.p(),
                VisitTestUndefinedClosure { this_: this },
            );
            Self::select_boolean_constant(this, INTERPRETER_ACCUMULATOR_REGISTER, t.live());
        }
    }
}
