// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/common-operator.cc

use crate::lib::ostream::basic_ostream;
use crate::src::base::flags::Flags;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{
    BeginRegionOperator, BeginRegionOperator_2, BranchOperatorVtable, BranchOperatorVtable_2, BranchParameters,
    BranchSemantics, DeoptimizeIfOperatorVtable, DeoptimizeIfOperatorVtable_2, DeoptimizeOperatorVtable,
    DeoptimizeOperatorVtable_2, DeoptimizeParameters, DeoptimizeUnlessOperator, DeoptimizeUnlessOperator_2,
    EffectPhiOperatorVtable, EffectPhiOperatorVtable_2, EndOperator, EndOperator_2, InductionVariablePhiOperator,
    InductionVariablePhiOperator_2, LoopOperatorVtable, LoopOperatorVtable_2, MergeOperator, MergeOperator_2,
    ParameterInfo, ParameterOperator, ParameterOperator_2, PhiOperator, PhiOperator_2, ProjectionOperatorVtable,
    ProjectionOperatorVtable_2, RegionObservability, ReturnOperator, ReturnOperator_2, SparseInputMask,
    StateValuesOperatorVtable, StateValuesOperatorVtable_2, TrapIfOperatorVtable, TrapIfOperatorVtable_2,
    TrapUnlessOperator, TrapUnlessOperator_2,
};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, Operator1, OperatorProperty, PrintVerbosity, bitor};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::zone::zone::ZoneObject;

impl EndOperator<1> {
    /// counts
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const END_OPERATOR_1_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EndOperator<2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            2,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const END_OPERATOR_2_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EndOperator<3> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            3,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const END_OPERATOR_3_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EndOperator<4> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            4,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const END_OPERATOR_4_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EndOperator<5> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            5,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const END_OPERATOR_5_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EndOperator<6> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            6,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const END_OPERATOR_6_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EndOperator<7> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            7,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const END_OPERATOR_7_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EndOperator<8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            8,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const END_OPERATOR_8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ReturnOperator<1> {
    /// counts
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Return as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            /* name */ c"Return".as_ptr(),
            1 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const RETURN_OPERATOR_1_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ReturnOperator<2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Return as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            /* name */ c"Return".as_ptr(),
            2 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const RETURN_OPERATOR_2_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ReturnOperator<3> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Return as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            /* name */ c"Return".as_ptr(),
            3 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const RETURN_OPERATOR_3_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ReturnOperator<4> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Return as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            /* name */ c"Return".as_ptr(),
            4 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const RETURN_OPERATOR_4_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl BranchOperatorVtable<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }> {
    /// parameter
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::JS, BranchHint::False),
        );
        (*this).base.base.vptr = &raw const BRANCH_OPERATOR_JS_FALSE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperatorVtable<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::JS, BranchHint::None),
        );
        (*this).base.base.vptr = &raw const BRANCH_OPERATOR_JS_NONE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperatorVtable<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::JS, BranchHint::True),
        );
        (*this).base.base.vptr = &raw const BRANCH_OPERATOR_JS_TRUE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperatorVtable<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Machine, BranchHint::False),
        );
        (*this).base.base.vptr = &raw const BRANCH_OPERATOR_MACHINE_FALSE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperatorVtable<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Machine, BranchHint::None),
        );
        (*this).base.base.vptr = &raw const BRANCH_OPERATOR_MACHINE_NONE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperatorVtable<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Machine, BranchHint::True),
        );
        (*this).base.base.vptr = &raw const BRANCH_OPERATOR_MACHINE_TRUE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperatorVtable<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Unspecified, BranchHint::False),
        );
        (*this).base.base.vptr = &raw const BRANCH_OPERATOR_UNSPECIFIED_FALSE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperatorVtable<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Unspecified, BranchHint::None),
        );
        (*this).base.base.vptr = &raw const BRANCH_OPERATOR_UNSPECIFIED_NONE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperatorVtable<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Unspecified, BranchHint::True),
        );
        (*this).base.base.vptr = &raw const BRANCH_OPERATOR_UNSPECIFIED_TRUE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl EffectPhiOperatorVtable<1> {
    /// counts
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            1,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr = &raw const EFFECT_PHI_OPERATOR_1_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EffectPhiOperatorVtable<2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            2,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr = &raw const EFFECT_PHI_OPERATOR_2_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EffectPhiOperatorVtable<3> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            3,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr = &raw const EFFECT_PHI_OPERATOR_3_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EffectPhiOperatorVtable<4> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            4,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr = &raw const EFFECT_PHI_OPERATOR_4_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EffectPhiOperatorVtable<5> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            5,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr = &raw const EFFECT_PHI_OPERATOR_5_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EffectPhiOperatorVtable<6> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            6,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr = &raw const EFFECT_PHI_OPERATOR_6_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl BeginRegionOperator<{ RegionObservability::NotObservable as u8 }> {
    /// parameter
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<RegionObservability>>::construct_region_observability(
            this as *mut Operator1<RegionObservability>,
            IrOpcodeValue::BeginRegion as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"BeginRegion".as_ptr(),
            0,
            1,
            0,
            0,
            1,
            /* counts */ 0,
            RegionObservability::NotObservable,
        );
        (*this).base.base.vptr = &raw const BEGIN_REGION_OPERATOR_NOT_OBSERVABLE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<RegionObservability>>::destroy_region_observability(this as *mut Operator1<RegionObservability>);
    }
}

impl BeginRegionOperator<{ RegionObservability::Observable as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<RegionObservability>>::construct_region_observability(
            this as *mut Operator1<RegionObservability>,
            IrOpcodeValue::BeginRegion as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"BeginRegion".as_ptr(),
            0,
            1,
            0,
            0,
            1,
            /* counts */ 0,
            RegionObservability::Observable,
        );
        (*this).base.base.vptr = &raw const BEGIN_REGION_OPERATOR_OBSERVABLE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<RegionObservability>>::destroy_region_observability(this as *mut Operator1<RegionObservability>);
    }
}

impl LoopOperatorVtable<1> {
    /// counts
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<FeedbackSource>>::construct_feedback_source(
            this as *mut Operator1<FeedbackSource>,
            IrOpcodeValue::Loop as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Loop".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
            FeedbackSource::new(),
        );
        (*this).base.base.vptr = &raw const LOOP_OPERATOR_1_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<FeedbackSource>>::destroy_feedback_source(this as *mut Operator1<FeedbackSource>);
    }
}

impl LoopOperatorVtable<2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<FeedbackSource>>::construct_feedback_source(
            this as *mut Operator1<FeedbackSource>,
            IrOpcodeValue::Loop as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Loop".as_ptr(),
            0,
            0,
            2,
            0,
            0,
            1,
            FeedbackSource::new(),
        );
        (*this).base.base.vptr = &raw const LOOP_OPERATOR_2_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<FeedbackSource>>::destroy_feedback_source(this as *mut Operator1<FeedbackSource>);
    }
}

impl MergeOperator<1> {
    /// counts
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const MERGE_OPERATOR_1_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl MergeOperator<2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            2,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const MERGE_OPERATOR_2_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl MergeOperator<3> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            3,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const MERGE_OPERATOR_3_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl MergeOperator<4> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            4,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const MERGE_OPERATOR_4_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl MergeOperator<5> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            5,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const MERGE_OPERATOR_5_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl MergeOperator<6> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            6,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const MERGE_OPERATOR_6_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl MergeOperator<7> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            7,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const MERGE_OPERATOR_7_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl MergeOperator<8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            8,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const MERGE_OPERATOR_8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopExitValueOperator {
    pub base: Operator1<MachineRepresentation>,
}

impl LoopExitValueOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::LoopExitValue as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
            c"LoopExitValue".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            0,
            MachineRepresentation::Tagged,
        );
        (*this).base.base.vptr = &raw const LOOP_EXIT_VALUE_OPERATOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopExitValueOperatorVtable {
    pub destroy: unsafe fn(*mut LoopExitValueOperator),
    pub delete: unsafe fn(*mut LoopExitValueOperator),
    pub equals: unsafe fn(*const LoopExitValueOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const LoopExitValueOperator) -> usize,
    pub print_to_impl: unsafe fn(*const LoopExitValueOperator, *mut basic_ostream, i32),
    pub print_parameter: unsafe fn(*const LoopExitValueOperator, *mut basic_ostream, i32),
}

impl DeoptimizeOperatorVtable<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::Deoptimize as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            /* counts */ 1,
            DeoptimizeParameters::new(
                DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess,
                FeedbackSource::new(),
            ),
        );
        (*this).base.base.vptr =
            &raw const DEOPTIMIZE_OPERATOR_INSUFFICIENT_TYPE_FEEDBACK_FOR_GENERIC_KEYED_ACCESS_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeOperatorVtable<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::Deoptimize as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            /* counts */ 1,
            DeoptimizeParameters::new(
                DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess,
                FeedbackSource::new(),
            ),
        );
        (*this).base.base.vptr =
            &raw const DEOPTIMIZE_OPERATOR_INSUFFICIENT_TYPE_FEEDBACK_FOR_GENERIC_NAMED_ACCESS_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeOperatorVtable<{ DeoptimizeReason::MinusZero as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::Deoptimize as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::MinusZero, FeedbackSource::new()),
        );
        (*this).base.base.vptr = &raw const DEOPTIMIZE_OPERATOR_MINUS_ZERO_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeOperatorVtable<{ DeoptimizeReason::WrongMap as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::Deoptimize as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::WrongMap, FeedbackSource::new()),
        );
        (*this).base.base.vptr = &raw const DEOPTIMIZE_OPERATOR_WRONG_MAP_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeIfOperatorVtable<{ DeoptimizeReason::DivisionByZero as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::DivisionByZero, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const DEOPTIMIZE_IF_OPERATOR_DIVISION_BY_ZERO_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeIfOperatorVtable<{ DeoptimizeReason::Hole as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::Hole, FeedbackSource::new()),
        );
        (*this).base.base.vptr = &raw const DEOPTIMIZE_IF_OPERATOR_HOLE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeIfOperatorVtable<{ DeoptimizeReason::MinusZero as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::MinusZero, FeedbackSource::new()),
        );
        (*this).base.base.vptr = &raw const DEOPTIMIZE_IF_OPERATOR_MINUS_ZERO_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeIfOperatorVtable<{ DeoptimizeReason::Overflow as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::Overflow, FeedbackSource::new()),
        );
        (*this).base.base.vptr = &raw const DEOPTIMIZE_IF_OPERATOR_OVERFLOW_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeIfOperatorVtable<{ DeoptimizeReason::Smi as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::Smi, FeedbackSource::new()),
        );
        (*this).base.base.vptr = &raw const DEOPTIMIZE_IF_OPERATOR_SMI_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::LostPrecision as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::LostPrecision, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const DEOPTIMIZE_UNLESS_OPERATOR_LOST_PRECISION_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::LostPrecisionOrNaN, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const DEOPTIMIZE_UNLESS_OPERATOR_LOST_PRECISION_OR_NAN_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::NotAHeapNumber as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::NotAHeapNumber, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_HEAP_NUMBER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::NotANumberOrOddball as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::NotANumberOrOddball, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_NUMBER_OR_ODDBALL_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::NotASmi as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::NotASmi, FeedbackSource::new()),
        );
        (*this).base.base.vptr = &raw const DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_SMI_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::OutOfBounds as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::OutOfBounds, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const DEOPTIMIZE_UNLESS_OPERATOR_OUT_OF_BOUNDS_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::WrongInstanceType as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::WrongInstanceType, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const DEOPTIMIZE_UNLESS_OPERATOR_WRONG_INSTANCE_TYPE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::WrongMap as u8 }> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::WrongMap, FeedbackSource::new()),
        );
        (*this).base.base.vptr = &raw const DEOPTIMIZE_UNLESS_OPERATOR_WRONG_MAP_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl TrapIfOperatorVtable<1525, false> {
    /// parameter
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapIf".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1525,
        );
        (*this).base.base.vptr =
            &raw const TRAP_IF_OPERATOR_TRAP_DIV_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapIfOperatorVtable<1525, true> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapIf".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1525,
        );
        (*this).base.base.vptr =
            &raw const TRAP_IF_OPERATOR_TRAP_DIV_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapIfOperatorVtable<1527, false> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapIf".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1527,
        );
        (*this).base.base.vptr =
            &raw const TRAP_IF_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapIfOperatorVtable<1527, true> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapIf".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1527,
        );
        (*this).base.base.vptr =
            &raw const TRAP_IF_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1524, false> {
    /// parameter
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1524,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_DIV_BY_ZERO_NO_HAS_FRAME_STATE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1524, true> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1524,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_DIV_BY_ZERO_HAS_FRAME_STATE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1525, false> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1525,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_DIV_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1525, true> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1525,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_DIV_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1527, false> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1527,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1527, true> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1527,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1528, false> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1528,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_FUNC_SIG_MISMATCH_NO_HAS_FRAME_STATE_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1528, true> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1528,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_FUNC_SIG_MISMATCH_HAS_FRAME_STATE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1522, false> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1522,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_MEM_OUT_OF_BOUNDS_NO_HAS_FRAME_STATE_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1522, true> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1522,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_MEM_OUT_OF_BOUNDS_HAS_FRAME_STATE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1529, false> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1529,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_NULL_FUNC_NO_HAS_FRAME_STATE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1529, true> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1529,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_NULL_FUNC_HAS_FRAME_STATE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1526, false> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1526,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_REM_BY_ZERO_NO_HAS_FRAME_STATE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1526, true> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1526,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_REM_BY_ZERO_HAS_FRAME_STATE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1532, false> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1532,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_TABLE_OUT_OF_BOUNDS_NO_HAS_FRAME_STATE_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1532, true> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1532,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_TABLE_OUT_OF_BOUNDS_HAS_FRAME_STATE_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1520, false> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1520,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_UNREACHABLE_NO_HAS_FRAME_STATE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl TrapUnlessOperator<1520, true> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1520,
        );
        (*this).base.base.vptr =
            &raw const TRAP_UNLESS_OPERATOR_TRAP_UNREACHABLE_HAS_FRAME_STATE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>); }
}

impl PhiOperator<{ MachineRepresentation::Bit as u8 }, 2> {
    /// parameter
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Bit,
        );
        (*this).base.base.vptr = &raw const PHI_OPERATOR_2_BIT_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Float64 as u8 }, 2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Float64,
        );
        (*this).base.base.vptr = &raw const PHI_OPERATOR_2_FLOAT64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 1> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        (*this).base.base.vptr = &raw const PHI_OPERATOR_1_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        (*this).base.base.vptr = &raw const PHI_OPERATOR_2_TAGGED_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 3> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            3,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        (*this).base.base.vptr = &raw const PHI_OPERATOR_3_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 4> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            4,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        (*this).base.base.vptr = &raw const PHI_OPERATOR_4_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 5> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            5,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        (*this).base.base.vptr = &raw const PHI_OPERATOR_5_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 6> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            6,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        (*this).base.base.vptr = &raw const PHI_OPERATOR_6_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Word32 as u8 }, 2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Word32,
        );
        (*this).base.base.vptr = &raw const PHI_OPERATOR_2_WORD32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl InductionVariablePhiOperator<4> {
    /// counts
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::InductionVariablePhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"InductionVariablePhi".as_ptr(),
            4,
            0,
            1,
            1,
            0,
            0,
        );
        (*this).base.vptr = &raw const INDUCTION_VARIABLE_PHI_OPERATOR_4_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl InductionVariablePhiOperator<5> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::InductionVariablePhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"InductionVariablePhi".as_ptr(),
            5,
            0,
            1,
            1,
            0,
            0,
        );
        (*this).base.vptr = &raw const INDUCTION_VARIABLE_PHI_OPERATOR_5_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl InductionVariablePhiOperator<6> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::InductionVariablePhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"InductionVariablePhi".as_ptr(),
            6,
            0,
            1,
            1,
            0,
            0,
        );
        (*this).base.vptr = &raw const INDUCTION_VARIABLE_PHI_OPERATOR_6_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl InductionVariablePhiOperator<7> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::InductionVariablePhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"InductionVariablePhi".as_ptr(),
            7,
            0,
            1,
            1,
            0,
            0,
        );
        (*this).base.vptr = &raw const INDUCTION_VARIABLE_PHI_OPERATOR_7_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ParameterOperator<0> {
    /// parameter and name
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            this as *mut Operator1<ParameterInfo>,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(0, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr = &raw const PARAMETER_OPERATOR_0_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<ParameterInfo>>::destroy_parameter_info(this as *mut Operator1<ParameterInfo>);
    }
}

impl ParameterOperator<1> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            this as *mut Operator1<ParameterInfo>,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(1, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr = &raw const PARAMETER_OPERATOR_1_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<ParameterInfo>>::destroy_parameter_info(this as *mut Operator1<ParameterInfo>);
    }
}

impl ParameterOperator<2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            this as *mut Operator1<ParameterInfo>,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(2, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr = &raw const PARAMETER_OPERATOR_2_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<ParameterInfo>>::destroy_parameter_info(this as *mut Operator1<ParameterInfo>);
    }
}

impl ParameterOperator<3> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            this as *mut Operator1<ParameterInfo>,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(3, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr = &raw const PARAMETER_OPERATOR_3_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<ParameterInfo>>::destroy_parameter_info(this as *mut Operator1<ParameterInfo>);
    }
}

impl ParameterOperator<4> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            this as *mut Operator1<ParameterInfo>,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(4, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr = &raw const PARAMETER_OPERATOR_4_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<ParameterInfo>>::destroy_parameter_info(this as *mut Operator1<ParameterInfo>);
    }
}

impl ParameterOperator<5> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            this as *mut Operator1<ParameterInfo>,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(5, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr = &raw const PARAMETER_OPERATOR_5_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<ParameterInfo>>::destroy_parameter_info(this as *mut Operator1<ParameterInfo>);
    }
}

impl ParameterOperator<6> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            this as *mut Operator1<ParameterInfo>,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(6, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr = &raw const PARAMETER_OPERATOR_6_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<ParameterInfo>>::destroy_parameter_info(this as *mut Operator1<ParameterInfo>);
    }
}

impl ProjectionOperatorVtable<0> {
    /// parameter
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<usize>>::construct_usize(
            this as *mut Operator1<usize>,
            /* opcode */ IrOpcodeValue::Projection as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"Projection".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            /* counts, */ 0,
            0,
        );
        (*this).base.base.vptr = &raw const PROJECTION_OPERATOR_0_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<usize>>::destroy_usize(this as *mut Operator1<usize>); }
}

impl ProjectionOperatorVtable<1> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<usize>>::construct_usize(
            this as *mut Operator1<usize>,
            /* opcode */ IrOpcodeValue::Projection as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"Projection".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            /* counts, */ 0,
            1,
        );
        (*this).base.base.vptr = &raw const PROJECTION_OPERATOR_1_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<usize>>::destroy_usize(this as *mut Operator1<usize>); }
}

impl StateValuesOperatorVtable<0> {
    /// parameter
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = &raw const STATE_VALUES_OPERATOR_0_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperatorVtable<10> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            10,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = &raw const STATE_VALUES_OPERATOR_10_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperatorVtable<11> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            11,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = &raw const STATE_VALUES_OPERATOR_11_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperatorVtable<12> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            12,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = &raw const STATE_VALUES_OPERATOR_12_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperatorVtable<13> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            13,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = &raw const STATE_VALUES_OPERATOR_13_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperatorVtable<14> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            14,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = &raw const STATE_VALUES_OPERATOR_14_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperatorVtable<1> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = &raw const STATE_VALUES_OPERATOR_1_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperatorVtable<2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            2,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = &raw const STATE_VALUES_OPERATOR_2_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperatorVtable<3> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            3,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = &raw const STATE_VALUES_OPERATOR_3_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperatorVtable<4> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            4,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = &raw const STATE_VALUES_OPERATOR_4_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperatorVtable<5> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            5,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = &raw const STATE_VALUES_OPERATOR_5_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperatorVtable<6> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            6,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = &raw const STATE_VALUES_OPERATOR_6_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperatorVtable<7> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            7,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = &raw const STATE_VALUES_OPERATOR_7_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperatorVtable<8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            8,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = &raw const STATE_VALUES_OPERATOR_8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

pub static END_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<EndOperator_2<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperator_2::<1> {
        destroy: EndOperator::<1>::destroy,
        delete: |p0| unsafe {
            EndOperator::<1>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<1>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static END_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<EndOperator_2<2>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperator_2::<2> {
        destroy: EndOperator::<2>::destroy,
        delete: |p0| unsafe {
            EndOperator::<2>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<2>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static END_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<EndOperator_2<3>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperator_2::<3> {
        destroy: EndOperator::<3>::destroy,
        delete: |p0| unsafe {
            EndOperator::<3>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<3>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static END_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<EndOperator_2<4>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperator_2::<4> {
        destroy: EndOperator::<4>::destroy,
        delete: |p0| unsafe {
            EndOperator::<4>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<4>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static END_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<EndOperator_2<5>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperator_2::<5> {
        destroy: EndOperator::<5>::destroy,
        delete: |p0| unsafe {
            EndOperator::<5>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<5>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static END_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<EndOperator_2<6>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperator_2::<6> {
        destroy: EndOperator::<6>::destroy,
        delete: |p0| unsafe {
            EndOperator::<6>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<6>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static END_OPERATOR_7_VTABLE: rt::Const<(rt::VTable<EndOperator_2<7>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperator_2::<7> {
        destroy: EndOperator::<7>::destroy,
        delete: |p0| unsafe {
            EndOperator::<7>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<7>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static END_OPERATOR_8_VTABLE: rt::Const<(rt::VTable<EndOperator_2<8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperator_2::<8> {
        destroy: EndOperator::<8>::destroy,
        delete: |p0| unsafe {
            EndOperator::<8>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<8>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static RETURN_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<ReturnOperator_2<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReturnOperator_2::<1> {
        destroy: ReturnOperator::<1>::destroy,
        delete: |p0| unsafe {
            ReturnOperator::<1>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ReturnOperator<1>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static RETURN_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<ReturnOperator_2<2>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReturnOperator_2::<2> {
        destroy: ReturnOperator::<2>::destroy,
        delete: |p0| unsafe {
            ReturnOperator::<2>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ReturnOperator<2>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static RETURN_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<ReturnOperator_2<3>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReturnOperator_2::<3> {
        destroy: ReturnOperator::<3>::destroy,
        delete: |p0| unsafe {
            ReturnOperator::<3>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ReturnOperator<3>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static RETURN_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<ReturnOperator_2<4>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReturnOperator_2::<4> {
        destroy: ReturnOperator::<4>::destroy,
        delete: |p0| unsafe {
            ReturnOperator::<4>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ReturnOperator<4>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static BRANCH_OPERATOR_JS_FALSE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable_2<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchOperatorVtable_2::<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }> {
        destroy: BranchOperatorVtable::<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }>::destroy,
        delete: |p0| unsafe {
            BranchOperatorVtable::<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BranchOperatorVtable<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_to_impl_ostream_3(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_parameter_ostream_4(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static BRANCH_OPERATOR_JS_NONE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable_2<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchOperatorVtable_2::<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }> {
        destroy: BranchOperatorVtable::<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }>::destroy,
        delete: |p0| unsafe {
            BranchOperatorVtable::<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BranchOperatorVtable<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_to_impl_ostream_3(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_parameter_ostream_4(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static BRANCH_OPERATOR_JS_TRUE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable_2<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchOperatorVtable_2::<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }> {
        destroy: BranchOperatorVtable::<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }>::destroy,
        delete: |p0| unsafe {
            BranchOperatorVtable::<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BranchOperatorVtable<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_to_impl_ostream_3(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_parameter_ostream_4(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static BRANCH_OPERATOR_MACHINE_FALSE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable_2<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchOperatorVtable_2::<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }> {
        destroy: BranchOperatorVtable::<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }>::destroy,
        delete: |p0| unsafe {
            BranchOperatorVtable::<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BranchOperatorVtable<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_to_impl_ostream_3(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_parameter_ostream_4(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static BRANCH_OPERATOR_MACHINE_NONE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable_2<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchOperatorVtable_2::<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }> {
        destroy: BranchOperatorVtable::<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }>::destroy,
        delete: |p0| unsafe {
            BranchOperatorVtable::<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BranchOperatorVtable<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_to_impl_ostream_3(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_parameter_ostream_4(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static BRANCH_OPERATOR_MACHINE_TRUE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable_2<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchOperatorVtable_2::<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }> {
        destroy: BranchOperatorVtable::<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }>::destroy,
        delete: |p0| unsafe {
            BranchOperatorVtable::<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BranchOperatorVtable<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_to_impl_ostream_3(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_parameter_ostream_4(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static BRANCH_OPERATOR_UNSPECIFIED_FALSE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable_2<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchOperatorVtable_2::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }> {
        destroy: BranchOperatorVtable::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }>::destroy,
        delete: |p0| unsafe {
            BranchOperatorVtable::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BranchOperatorVtable<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_to_impl_ostream_3(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_parameter_ostream_4(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static BRANCH_OPERATOR_UNSPECIFIED_NONE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable_2<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchOperatorVtable_2::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }> {
        destroy: BranchOperatorVtable::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }>::destroy,
        delete: |p0| unsafe {
            BranchOperatorVtable::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BranchOperatorVtable<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_to_impl_ostream_3(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_parameter_ostream_4(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static BRANCH_OPERATOR_UNSPECIFIED_TRUE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable_2<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchOperatorVtable_2::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }> {
        destroy: BranchOperatorVtable::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }>::destroy,
        delete: |p0| unsafe {
            BranchOperatorVtable::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BranchOperatorVtable<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_to_impl_ostream_3(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_parameter_ostream_4(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static EFFECT_PHI_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable_2<1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EffectPhiOperatorVtable_2::<1> {
            destroy: EffectPhiOperatorVtable::<1>::destroy,
            delete: |p0| unsafe {
                EffectPhiOperatorVtable::<1>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EffectPhiOperatorVtable<1>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
            },
        },
    },));

pub static EFFECT_PHI_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable_2<2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EffectPhiOperatorVtable_2::<2> {
            destroy: EffectPhiOperatorVtable::<2>::destroy,
            delete: |p0| unsafe {
                EffectPhiOperatorVtable::<2>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EffectPhiOperatorVtable<2>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
            },
        },
    },));

pub static EFFECT_PHI_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable_2<3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EffectPhiOperatorVtable_2::<3> {
            destroy: EffectPhiOperatorVtable::<3>::destroy,
            delete: |p0| unsafe {
                EffectPhiOperatorVtable::<3>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EffectPhiOperatorVtable<3>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
            },
        },
    },));

pub static EFFECT_PHI_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable_2<4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EffectPhiOperatorVtable_2::<4> {
            destroy: EffectPhiOperatorVtable::<4>::destroy,
            delete: |p0| unsafe {
                EffectPhiOperatorVtable::<4>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EffectPhiOperatorVtable<4>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
            },
        },
    },));

pub static EFFECT_PHI_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable_2<5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EffectPhiOperatorVtable_2::<5> {
            destroy: EffectPhiOperatorVtable::<5>::destroy,
            delete: |p0| unsafe {
                EffectPhiOperatorVtable::<5>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EffectPhiOperatorVtable<5>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
            },
        },
    },));

pub static EFFECT_PHI_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable_2<6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EffectPhiOperatorVtable_2::<6> {
            destroy: EffectPhiOperatorVtable::<6>::destroy,
            delete: |p0| unsafe {
                EffectPhiOperatorVtable::<6>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EffectPhiOperatorVtable<6>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
            },
        },
    },));

pub static BEGIN_REGION_OPERATOR_NOT_OBSERVABLE_VTABLE: rt::Const<(
    rt::VTable<BeginRegionOperator_2<{ RegionObservability::NotObservable as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BeginRegionOperator_2::<{ RegionObservability::NotObservable as u8 }> {
        destroy: BeginRegionOperator::<{ RegionObservability::NotObservable as u8 }>::destroy,
        delete: |p0| unsafe {
            BeginRegionOperator::<{ RegionObservability::NotObservable as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BeginRegionOperator<{ RegionObservability::NotObservable as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<RegionObservability>>::equals_region_observability(
                p0 as *const Operator1<RegionObservability>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<RegionObservability>>::hash_code_region_observability(
                p0 as *const Operator1<RegionObservability>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<RegionObservability>>::print_to_impl(
                p0 as *const Operator1<RegionObservability>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<RegionObservability>>::print_parameter(
                p0 as *const Operator1<RegionObservability>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static BEGIN_REGION_OPERATOR_OBSERVABLE_VTABLE: rt::Const<(
    rt::VTable<BeginRegionOperator_2<{ RegionObservability::Observable as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BeginRegionOperator_2::<{ RegionObservability::Observable as u8 }> {
        destroy: BeginRegionOperator::<{ RegionObservability::Observable as u8 }>::destroy,
        delete: |p0| unsafe {
            BeginRegionOperator::<{ RegionObservability::Observable as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BeginRegionOperator<{ RegionObservability::Observable as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<RegionObservability>>::equals_region_observability(
                p0 as *const Operator1<RegionObservability>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<RegionObservability>>::hash_code_region_observability(
                p0 as *const Operator1<RegionObservability>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<RegionObservability>>::print_to_impl(
                p0 as *const Operator1<RegionObservability>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<RegionObservability>>::print_parameter(
                p0 as *const Operator1<RegionObservability>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static LOOP_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<LoopOperatorVtable_2<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopOperatorVtable_2::<1> {
        destroy: LoopOperatorVtable::<1>::destroy,
        delete: |p0| unsafe {
            LoopOperatorVtable::<1>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<LoopOperatorVtable<1>>());
        },
        equals: |p0, p1| unsafe {
            <Operator1<FeedbackSource>>::equals_feedback_source(p0 as *const Operator1<FeedbackSource>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<FeedbackSource>>::hash_code_feedback_source(p0 as *const Operator1<FeedbackSource>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<FeedbackSource>>::print_to_impl_ostream_3(
                p0 as *const Operator1<FeedbackSource>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<FeedbackSource>>::print_parameter_ostream_4(
                p0 as *const Operator1<FeedbackSource>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static LOOP_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<LoopOperatorVtable_2<2>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopOperatorVtable_2::<2> {
        destroy: LoopOperatorVtable::<2>::destroy,
        delete: |p0| unsafe {
            LoopOperatorVtable::<2>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<LoopOperatorVtable<2>>());
        },
        equals: |p0, p1| unsafe {
            <Operator1<FeedbackSource>>::equals_feedback_source(p0 as *const Operator1<FeedbackSource>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<FeedbackSource>>::hash_code_feedback_source(p0 as *const Operator1<FeedbackSource>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<FeedbackSource>>::print_to_impl_ostream_3(
                p0 as *const Operator1<FeedbackSource>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<FeedbackSource>>::print_parameter_ostream_4(
                p0 as *const Operator1<FeedbackSource>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static MERGE_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<MergeOperator_2<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperator_2::<1> {
        destroy: MergeOperator::<1>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<1>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<1>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static MERGE_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<MergeOperator_2<2>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperator_2::<2> {
        destroy: MergeOperator::<2>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<2>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<2>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static MERGE_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<MergeOperator_2<3>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperator_2::<3> {
        destroy: MergeOperator::<3>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<3>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<3>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static MERGE_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<MergeOperator_2<4>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperator_2::<4> {
        destroy: MergeOperator::<4>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<4>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<4>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static MERGE_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<MergeOperator_2<5>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperator_2::<5> {
        destroy: MergeOperator::<5>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<5>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<5>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static MERGE_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<MergeOperator_2<6>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperator_2::<6> {
        destroy: MergeOperator::<6>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<6>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<6>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static MERGE_OPERATOR_7_VTABLE: rt::Const<(rt::VTable<MergeOperator_2<7>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperator_2::<7> {
        destroy: MergeOperator::<7>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<7>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<7>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static MERGE_OPERATOR_8_VTABLE: rt::Const<(rt::VTable<MergeOperator_2<8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperator_2::<8> {
        destroy: MergeOperator::<8>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<8>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<8>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static LOOP_EXIT_VALUE_OPERATOR_VTABLE: rt::Const<(rt::VTable<LoopExitValueOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopExitValueOperatorVtable {
            destroy: LoopExitValueOperator::destroy,
            delete: |p0| unsafe {
                LoopExitValueOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<LoopExitValueOperator>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<MachineRepresentation>>::equals_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                )
            },
            hash_code: |p0| unsafe {
                <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                )
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_to_impl(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_parameter(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static DEOPTIMIZE_OPERATOR_INSUFFICIENT_TYPE_FEEDBACK_FOR_GENERIC_KEYED_ACCESS_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeOperatorVtable_2<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        DeoptimizeOperatorVtable_2::<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 }> {
            destroy: DeoptimizeOperatorVtable::<
                { DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 },
            >::destroy,
            delete: |p0| unsafe {
                DeoptimizeOperatorVtable::<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 }>::destroy(p0);
                ZoneObject::operator_delete(
                    p0 as *mut rt::c_void,
                    size_of::<
                        DeoptimizeOperatorVtable<
                            { DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 },
                        >,
                    >(),
                );
            },
            equals: |p0, p1| unsafe {
                <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                    p0 as *const Operator1<DeoptimizeParameters>,
                    p1,
                )
            },
            hash_code: |p0| unsafe {
                <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                    p0 as *const Operator1<DeoptimizeParameters>,
                )
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<DeoptimizeParameters>>::print_to_impl(
                    p0 as *const Operator1<DeoptimizeParameters>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<DeoptimizeParameters>>::print_parameter(
                    p0 as *const Operator1<DeoptimizeParameters>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
},));

pub static DEOPTIMIZE_OPERATOR_INSUFFICIENT_TYPE_FEEDBACK_FOR_GENERIC_NAMED_ACCESS_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeOperatorVtable_2<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        DeoptimizeOperatorVtable_2::<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 }> {
            destroy: DeoptimizeOperatorVtable::<
                { DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 },
            >::destroy,
            delete: |p0| unsafe {
                DeoptimizeOperatorVtable::<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 }>::destroy(p0);
                ZoneObject::operator_delete(
                    p0 as *mut rt::c_void,
                    size_of::<
                        DeoptimizeOperatorVtable<
                            { DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 },
                        >,
                    >(),
                );
            },
            equals: |p0, p1| unsafe {
                <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                    p0 as *const Operator1<DeoptimizeParameters>,
                    p1,
                )
            },
            hash_code: |p0| unsafe {
                <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                    p0 as *const Operator1<DeoptimizeParameters>,
                )
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<DeoptimizeParameters>>::print_to_impl(
                    p0 as *const Operator1<DeoptimizeParameters>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<DeoptimizeParameters>>::print_parameter(
                    p0 as *const Operator1<DeoptimizeParameters>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
},));

pub static DEOPTIMIZE_OPERATOR_MINUS_ZERO_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeOperatorVtable_2<{ DeoptimizeReason::MinusZero as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeOperatorVtable_2::<{ DeoptimizeReason::MinusZero as u8 }> {
        destroy: DeoptimizeOperatorVtable::<{ DeoptimizeReason::MinusZero as u8 }>::destroy,
        delete: |p0| unsafe {
            DeoptimizeOperatorVtable::<{ DeoptimizeReason::MinusZero as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeOperatorVtable<{ DeoptimizeReason::MinusZero as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_OPERATOR_WRONG_MAP_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeOperatorVtable_2<{ DeoptimizeReason::WrongMap as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeOperatorVtable_2::<{ DeoptimizeReason::WrongMap as u8 }> {
        destroy: DeoptimizeOperatorVtable::<{ DeoptimizeReason::WrongMap as u8 }>::destroy,
        delete: |p0| unsafe {
            DeoptimizeOperatorVtable::<{ DeoptimizeReason::WrongMap as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeOperatorVtable<{ DeoptimizeReason::WrongMap as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_IF_OPERATOR_DIVISION_BY_ZERO_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeIfOperatorVtable_2<{ DeoptimizeReason::DivisionByZero as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeIfOperatorVtable_2::<{ DeoptimizeReason::DivisionByZero as u8 }> {
        destroy: DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::DivisionByZero as u8 }>::destroy,
        delete: |p0| unsafe {
            DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::DivisionByZero as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeIfOperatorVtable<{ DeoptimizeReason::DivisionByZero as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_IF_OPERATOR_HOLE_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeIfOperatorVtable_2<{ DeoptimizeReason::Hole as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeIfOperatorVtable_2::<{ DeoptimizeReason::Hole as u8 }> {
        destroy: DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::Hole as u8 }>::destroy,
        delete: |p0| unsafe {
            DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::Hole as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeIfOperatorVtable<{ DeoptimizeReason::Hole as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_IF_OPERATOR_MINUS_ZERO_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeIfOperatorVtable_2<{ DeoptimizeReason::MinusZero as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeIfOperatorVtable_2::<{ DeoptimizeReason::MinusZero as u8 }> {
        destroy: DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::MinusZero as u8 }>::destroy,
        delete: |p0| unsafe {
            DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::MinusZero as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeIfOperatorVtable<{ DeoptimizeReason::MinusZero as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_IF_OPERATOR_OVERFLOW_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeIfOperatorVtable_2<{ DeoptimizeReason::Overflow as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeIfOperatorVtable_2::<{ DeoptimizeReason::Overflow as u8 }> {
        destroy: DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::Overflow as u8 }>::destroy,
        delete: |p0| unsafe {
            DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::Overflow as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeIfOperatorVtable<{ DeoptimizeReason::Overflow as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_IF_OPERATOR_SMI_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeIfOperatorVtable_2<{ DeoptimizeReason::Smi as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeIfOperatorVtable_2::<{ DeoptimizeReason::Smi as u8 }> {
        destroy: DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::Smi as u8 }>::destroy,
        delete: |p0| unsafe {
            DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::Smi as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeIfOperatorVtable<{ DeoptimizeReason::Smi as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_LOST_PRECISION_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperator_2<{ DeoptimizeReason::LostPrecision as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperator_2::<{ DeoptimizeReason::LostPrecision as u8 }> {
        destroy: DeoptimizeUnlessOperator::<{ DeoptimizeReason::LostPrecision as u8 }>::destroy,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::LostPrecision as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::LostPrecision as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_LOST_PRECISION_OR_NAN_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperator_2<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperator_2::<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }> {
        destroy: DeoptimizeUnlessOperator::<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }>::destroy,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_HEAP_NUMBER_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperator_2<{ DeoptimizeReason::NotAHeapNumber as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperator_2::<{ DeoptimizeReason::NotAHeapNumber as u8 }> {
        destroy: DeoptimizeUnlessOperator::<{ DeoptimizeReason::NotAHeapNumber as u8 }>::destroy,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::NotAHeapNumber as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::NotAHeapNumber as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_NUMBER_OR_ODDBALL_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperator_2<{ DeoptimizeReason::NotANumberOrOddball as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperator_2::<{ DeoptimizeReason::NotANumberOrOddball as u8 }> {
        destroy: DeoptimizeUnlessOperator::<{ DeoptimizeReason::NotANumberOrOddball as u8 }>::destroy,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::NotANumberOrOddball as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::NotANumberOrOddball as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_SMI_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperator_2<{ DeoptimizeReason::NotASmi as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperator_2::<{ DeoptimizeReason::NotASmi as u8 }> {
        destroy: DeoptimizeUnlessOperator::<{ DeoptimizeReason::NotASmi as u8 }>::destroy,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::NotASmi as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::NotASmi as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_OUT_OF_BOUNDS_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperator_2<{ DeoptimizeReason::OutOfBounds as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperator_2::<{ DeoptimizeReason::OutOfBounds as u8 }> {
        destroy: DeoptimizeUnlessOperator::<{ DeoptimizeReason::OutOfBounds as u8 }>::destroy,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::OutOfBounds as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::OutOfBounds as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_WRONG_INSTANCE_TYPE_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperator_2<{ DeoptimizeReason::WrongInstanceType as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperator_2::<{ DeoptimizeReason::WrongInstanceType as u8 }> {
        destroy: DeoptimizeUnlessOperator::<{ DeoptimizeReason::WrongInstanceType as u8 }>::destroy,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::WrongInstanceType as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::WrongInstanceType as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_WRONG_MAP_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperator_2<{ DeoptimizeReason::WrongMap as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperator_2::<{ DeoptimizeReason::WrongMap as u8 }> {
        destroy: DeoptimizeUnlessOperator::<{ DeoptimizeReason::WrongMap as u8 }>::destroy,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::WrongMap as u8 }>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::WrongMap as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static TRAP_IF_OPERATOR_TRAP_DIV_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapIfOperatorVtable_2<1525, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapIfOperatorVtable_2::<1525, false> {
        destroy: TrapIfOperatorVtable::<1525, false>::destroy,
        delete: |p0| unsafe {
            TrapIfOperatorVtable::<1525, false>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapIfOperatorVtable<1525, false>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_IF_OPERATOR_TRAP_DIV_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapIfOperatorVtable_2<1525, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapIfOperatorVtable_2::<1525, true> {
        destroy: TrapIfOperatorVtable::<1525, true>::destroy,
        delete: |p0| unsafe {
            TrapIfOperatorVtable::<1525, true>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapIfOperatorVtable<1525, true>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_IF_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapIfOperatorVtable_2<1527, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapIfOperatorVtable_2::<1527, false> {
        destroy: TrapIfOperatorVtable::<1527, false>::destroy,
        delete: |p0| unsafe {
            TrapIfOperatorVtable::<1527, false>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapIfOperatorVtable<1527, false>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_IF_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapIfOperatorVtable_2<1527, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapIfOperatorVtable_2::<1527, true> {
        destroy: TrapIfOperatorVtable::<1527, true>::destroy,
        delete: |p0| unsafe {
            TrapIfOperatorVtable::<1527, true>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapIfOperatorVtable<1527, true>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_DIV_BY_ZERO_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1524, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1524, false> {
        destroy: TrapUnlessOperator::<1524, false>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1524, false>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1524, false>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_DIV_BY_ZERO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1524, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1524, true> {
        destroy: TrapUnlessOperator::<1524, true>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1524, true>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1524, true>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_DIV_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1525, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1525, false> {
        destroy: TrapUnlessOperator::<1525, false>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1525, false>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1525, false>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_DIV_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1525, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1525, true> {
        destroy: TrapUnlessOperator::<1525, true>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1525, true>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1525, true>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1527, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1527, false> {
        destroy: TrapUnlessOperator::<1527, false>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1527, false>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1527, false>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1527, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1527, true> {
        destroy: TrapUnlessOperator::<1527, true>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1527, true>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1527, true>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_FUNC_SIG_MISMATCH_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1528, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1528, false> {
        destroy: TrapUnlessOperator::<1528, false>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1528, false>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1528, false>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_FUNC_SIG_MISMATCH_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1528, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1528, true> {
        destroy: TrapUnlessOperator::<1528, true>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1528, true>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1528, true>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_MEM_OUT_OF_BOUNDS_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1522, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1522, false> {
        destroy: TrapUnlessOperator::<1522, false>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1522, false>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1522, false>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_MEM_OUT_OF_BOUNDS_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1522, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1522, true> {
        destroy: TrapUnlessOperator::<1522, true>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1522, true>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1522, true>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_NULL_FUNC_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1529, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1529, false> {
        destroy: TrapUnlessOperator::<1529, false>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1529, false>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1529, false>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_NULL_FUNC_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1529, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1529, true> {
        destroy: TrapUnlessOperator::<1529, true>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1529, true>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1529, true>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_REM_BY_ZERO_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1526, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1526, false> {
        destroy: TrapUnlessOperator::<1526, false>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1526, false>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1526, false>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_REM_BY_ZERO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1526, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1526, true> {
        destroy: TrapUnlessOperator::<1526, true>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1526, true>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1526, true>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_TABLE_OUT_OF_BOUNDS_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1532, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1532, false> {
        destroy: TrapUnlessOperator::<1532, false>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1532, false>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1532, false>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_TABLE_OUT_OF_BOUNDS_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1532, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1532, true> {
        destroy: TrapUnlessOperator::<1532, true>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1532, true>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1532, true>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_UNREACHABLE_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1520, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1520, false> {
        destroy: TrapUnlessOperator::<1520, false>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1520, false>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1520, false>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_UNREACHABLE_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperator_2<1520, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperator_2::<1520, true> {
        destroy: TrapUnlessOperator::<1520, true>::destroy,
        delete: |p0| unsafe {
            TrapUnlessOperator::<1520, true>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TrapUnlessOperator<1520, true>>());
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static PHI_OPERATOR_2_BIT_VTABLE: rt::Const<(rt::VTable<PhiOperator_2<{ MachineRepresentation::Bit as u8 }, 2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PhiOperator_2::<{ MachineRepresentation::Bit as u8 }, 2> {
            destroy: PhiOperator::<{ MachineRepresentation::Bit as u8 }, 2>::destroy,
            delete: |p0| unsafe {
                PhiOperator::<{ MachineRepresentation::Bit as u8 }, 2>::destroy(p0);
                ZoneObject::operator_delete(
                    p0 as *mut rt::c_void,
                    size_of::<PhiOperator<{ MachineRepresentation::Bit as u8 }, 2>>(),
                );
            },
            equals: |p0, p1| unsafe {
                <Operator1<MachineRepresentation>>::equals_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                )
            },
            hash_code: |p0| unsafe {
                <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                )
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_to_impl(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_parameter(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static PHI_OPERATOR_2_FLOAT64_VTABLE: rt::Const<(
    rt::VTable<PhiOperator_2<{ MachineRepresentation::Float64 as u8 }, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PhiOperator_2::<{ MachineRepresentation::Float64 as u8 }, 2> {
        destroy: PhiOperator::<{ MachineRepresentation::Float64 as u8 }, 2>::destroy,
        delete: |p0| unsafe {
            PhiOperator::<{ MachineRepresentation::Float64 as u8 }, 2>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<PhiOperator<{ MachineRepresentation::Float64 as u8 }, 2>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<MachineRepresentation>>::equals_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_to_impl(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_parameter(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static PHI_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<PhiOperator_2<{ MachineRepresentation::Tagged as u8 }, 1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PhiOperator_2::<{ MachineRepresentation::Tagged as u8 }, 1> {
            destroy: PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 1>::destroy,
            delete: |p0| unsafe {
                PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 1>::destroy(p0);
                ZoneObject::operator_delete(
                    p0 as *mut rt::c_void,
                    size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 1>>(),
                );
            },
            equals: |p0, p1| unsafe {
                <Operator1<MachineRepresentation>>::equals_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                )
            },
            hash_code: |p0| unsafe {
                <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                )
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_to_impl(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_parameter(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static PHI_OPERATOR_2_TAGGED_VTABLE: rt::Const<(
    rt::VTable<PhiOperator_2<{ MachineRepresentation::Tagged as u8 }, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PhiOperator_2::<{ MachineRepresentation::Tagged as u8 }, 2> {
        destroy: PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 2>::destroy,
        delete: |p0| unsafe {
            PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 2>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 2>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<MachineRepresentation>>::equals_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_to_impl(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_parameter(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static PHI_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<PhiOperator_2<{ MachineRepresentation::Tagged as u8 }, 3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PhiOperator_2::<{ MachineRepresentation::Tagged as u8 }, 3> {
            destroy: PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 3>::destroy,
            delete: |p0| unsafe {
                PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 3>::destroy(p0);
                ZoneObject::operator_delete(
                    p0 as *mut rt::c_void,
                    size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 3>>(),
                );
            },
            equals: |p0, p1| unsafe {
                <Operator1<MachineRepresentation>>::equals_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                )
            },
            hash_code: |p0| unsafe {
                <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                )
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_to_impl(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_parameter(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static PHI_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<PhiOperator_2<{ MachineRepresentation::Tagged as u8 }, 4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PhiOperator_2::<{ MachineRepresentation::Tagged as u8 }, 4> {
            destroy: PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 4>::destroy,
            delete: |p0| unsafe {
                PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 4>::destroy(p0);
                ZoneObject::operator_delete(
                    p0 as *mut rt::c_void,
                    size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 4>>(),
                );
            },
            equals: |p0, p1| unsafe {
                <Operator1<MachineRepresentation>>::equals_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                )
            },
            hash_code: |p0| unsafe {
                <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                )
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_to_impl(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_parameter(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static PHI_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<PhiOperator_2<{ MachineRepresentation::Tagged as u8 }, 5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PhiOperator_2::<{ MachineRepresentation::Tagged as u8 }, 5> {
            destroy: PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 5>::destroy,
            delete: |p0| unsafe {
                PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 5>::destroy(p0);
                ZoneObject::operator_delete(
                    p0 as *mut rt::c_void,
                    size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 5>>(),
                );
            },
            equals: |p0, p1| unsafe {
                <Operator1<MachineRepresentation>>::equals_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                )
            },
            hash_code: |p0| unsafe {
                <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                )
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_to_impl(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_parameter(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static PHI_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<PhiOperator_2<{ MachineRepresentation::Tagged as u8 }, 6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PhiOperator_2::<{ MachineRepresentation::Tagged as u8 }, 6> {
            destroy: PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 6>::destroy,
            delete: |p0| unsafe {
                PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 6>::destroy(p0);
                ZoneObject::operator_delete(
                    p0 as *mut rt::c_void,
                    size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 6>>(),
                );
            },
            equals: |p0, p1| unsafe {
                <Operator1<MachineRepresentation>>::equals_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                )
            },
            hash_code: |p0| unsafe {
                <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                )
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_to_impl(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_parameter(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static PHI_OPERATOR_2_WORD32_VTABLE: rt::Const<(
    rt::VTable<PhiOperator_2<{ MachineRepresentation::Word32 as u8 }, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PhiOperator_2::<{ MachineRepresentation::Word32 as u8 }, 2> {
        destroy: PhiOperator::<{ MachineRepresentation::Word32 as u8 }, 2>::destroy,
        delete: |p0| unsafe {
            PhiOperator::<{ MachineRepresentation::Word32 as u8 }, 2>::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<PhiOperator<{ MachineRepresentation::Word32 as u8 }, 2>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<MachineRepresentation>>::equals_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_to_impl(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_parameter(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::print_verbosity(p2),
            )
        },
    },
},));

pub static INDUCTION_VARIABLE_PHI_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<InductionVariablePhiOperator_2<4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InductionVariablePhiOperator_2::<4> {
            destroy: InductionVariablePhiOperator::<4>::destroy,
            delete: |p0| unsafe {
                InductionVariablePhiOperator::<4>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<InductionVariablePhiOperator<4>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
            },
        },
    },));

pub static INDUCTION_VARIABLE_PHI_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<InductionVariablePhiOperator_2<5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InductionVariablePhiOperator_2::<5> {
            destroy: InductionVariablePhiOperator::<5>::destroy,
            delete: |p0| unsafe {
                InductionVariablePhiOperator::<5>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<InductionVariablePhiOperator<5>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
            },
        },
    },));

pub static INDUCTION_VARIABLE_PHI_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<InductionVariablePhiOperator_2<6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InductionVariablePhiOperator_2::<6> {
            destroy: InductionVariablePhiOperator::<6>::destroy,
            delete: |p0| unsafe {
                InductionVariablePhiOperator::<6>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<InductionVariablePhiOperator<6>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
            },
        },
    },));

pub static INDUCTION_VARIABLE_PHI_OPERATOR_7_VTABLE: rt::Const<(rt::VTable<InductionVariablePhiOperator_2<7>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InductionVariablePhiOperator_2::<7> {
            destroy: InductionVariablePhiOperator::<7>::destroy,
            delete: |p0| unsafe {
                InductionVariablePhiOperator::<7>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<InductionVariablePhiOperator<7>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
            },
        },
    },));

pub static PARAMETER_OPERATOR_0_VTABLE: rt::Const<(rt::VTable<ParameterOperator_2<0>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterOperator_2::<0> {
            destroy: ParameterOperator::<0>::destroy,
            delete: |p0| unsafe {
                ParameterOperator::<0>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ParameterOperator<0>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<ParameterInfo>>::equals_parameter_info(p0 as *const Operator1<ParameterInfo>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<ParameterInfo>>::hash_code_parameter_info(p0 as *const Operator1<ParameterInfo>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_parameter_ostream_4(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static PARAMETER_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<ParameterOperator_2<1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterOperator_2::<1> {
            destroy: ParameterOperator::<1>::destroy,
            delete: |p0| unsafe {
                ParameterOperator::<1>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ParameterOperator<1>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<ParameterInfo>>::equals_parameter_info(p0 as *const Operator1<ParameterInfo>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<ParameterInfo>>::hash_code_parameter_info(p0 as *const Operator1<ParameterInfo>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_parameter_ostream_4(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static PARAMETER_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<ParameterOperator_2<2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterOperator_2::<2> {
            destroy: ParameterOperator::<2>::destroy,
            delete: |p0| unsafe {
                ParameterOperator::<2>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ParameterOperator<2>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<ParameterInfo>>::equals_parameter_info(p0 as *const Operator1<ParameterInfo>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<ParameterInfo>>::hash_code_parameter_info(p0 as *const Operator1<ParameterInfo>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_parameter_ostream_4(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static PARAMETER_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<ParameterOperator_2<3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterOperator_2::<3> {
            destroy: ParameterOperator::<3>::destroy,
            delete: |p0| unsafe {
                ParameterOperator::<3>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ParameterOperator<3>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<ParameterInfo>>::equals_parameter_info(p0 as *const Operator1<ParameterInfo>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<ParameterInfo>>::hash_code_parameter_info(p0 as *const Operator1<ParameterInfo>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_parameter_ostream_4(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static PARAMETER_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<ParameterOperator_2<4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterOperator_2::<4> {
            destroy: ParameterOperator::<4>::destroy,
            delete: |p0| unsafe {
                ParameterOperator::<4>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ParameterOperator<4>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<ParameterInfo>>::equals_parameter_info(p0 as *const Operator1<ParameterInfo>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<ParameterInfo>>::hash_code_parameter_info(p0 as *const Operator1<ParameterInfo>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_parameter_ostream_4(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static PARAMETER_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<ParameterOperator_2<5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterOperator_2::<5> {
            destroy: ParameterOperator::<5>::destroy,
            delete: |p0| unsafe {
                ParameterOperator::<5>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ParameterOperator<5>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<ParameterInfo>>::equals_parameter_info(p0 as *const Operator1<ParameterInfo>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<ParameterInfo>>::hash_code_parameter_info(p0 as *const Operator1<ParameterInfo>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_parameter_ostream_4(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static PARAMETER_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<ParameterOperator_2<6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterOperator_2::<6> {
            destroy: ParameterOperator::<6>::destroy,
            delete: |p0| unsafe {
                ParameterOperator::<6>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ParameterOperator<6>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<ParameterInfo>>::equals_parameter_info(p0 as *const Operator1<ParameterInfo>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<ParameterInfo>>::hash_code_parameter_info(p0 as *const Operator1<ParameterInfo>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_parameter_ostream_4(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static PROJECTION_OPERATOR_0_VTABLE: rt::Const<(rt::VTable<ProjectionOperatorVtable_2<0>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProjectionOperatorVtable_2::<0> {
            destroy: ProjectionOperatorVtable::<0>::destroy,
            delete: |p0| unsafe {
                ProjectionOperatorVtable::<0>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ProjectionOperatorVtable<0>>());
            },
            equals: |p0, p1| unsafe { <Operator1<usize>>::equals_usize(p0 as *const Operator1<usize>, p1) },
            hash_code: |p0| unsafe { <Operator1<usize>>::hash_code_usize(p0 as *const Operator1<usize>) },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<usize>>::print_to_impl_ostream(
                    p0 as *const Operator1<usize>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<usize>>::print_parameter_ostream(
                    p0 as *const Operator1<usize>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static PROJECTION_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<ProjectionOperatorVtable_2<1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProjectionOperatorVtable_2::<1> {
            destroy: ProjectionOperatorVtable::<1>::destroy,
            delete: |p0| unsafe {
                ProjectionOperatorVtable::<1>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ProjectionOperatorVtable<1>>());
            },
            equals: |p0, p1| unsafe { <Operator1<usize>>::equals_usize(p0 as *const Operator1<usize>, p1) },
            hash_code: |p0| unsafe { <Operator1<usize>>::hash_code_usize(p0 as *const Operator1<usize>) },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<usize>>::print_to_impl_ostream(
                    p0 as *const Operator1<usize>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<usize>>::print_parameter_ostream(
                    p0 as *const Operator1<usize>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_0_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable_2<0>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable_2::<0> {
            destroy: StateValuesOperatorVtable::<0>::destroy,
            delete: |p0| unsafe {
                StateValuesOperatorVtable::<0>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperatorVtable<0>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream_4(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_10_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable_2<10>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable_2::<10> {
            destroy: StateValuesOperatorVtable::<10>::destroy,
            delete: |p0| unsafe {
                StateValuesOperatorVtable::<10>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperatorVtable<10>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream_4(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_11_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable_2<11>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable_2::<11> {
            destroy: StateValuesOperatorVtable::<11>::destroy,
            delete: |p0| unsafe {
                StateValuesOperatorVtable::<11>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperatorVtable<11>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream_4(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_12_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable_2<12>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable_2::<12> {
            destroy: StateValuesOperatorVtable::<12>::destroy,
            delete: |p0| unsafe {
                StateValuesOperatorVtable::<12>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperatorVtable<12>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream_4(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_13_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable_2<13>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable_2::<13> {
            destroy: StateValuesOperatorVtable::<13>::destroy,
            delete: |p0| unsafe {
                StateValuesOperatorVtable::<13>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperatorVtable<13>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream_4(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_14_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable_2<14>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable_2::<14> {
            destroy: StateValuesOperatorVtable::<14>::destroy,
            delete: |p0| unsafe {
                StateValuesOperatorVtable::<14>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperatorVtable<14>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream_4(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable_2<1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable_2::<1> {
            destroy: StateValuesOperatorVtable::<1>::destroy,
            delete: |p0| unsafe {
                StateValuesOperatorVtable::<1>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperatorVtable<1>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream_4(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable_2<2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable_2::<2> {
            destroy: StateValuesOperatorVtable::<2>::destroy,
            delete: |p0| unsafe {
                StateValuesOperatorVtable::<2>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperatorVtable<2>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream_4(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable_2<3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable_2::<3> {
            destroy: StateValuesOperatorVtable::<3>::destroy,
            delete: |p0| unsafe {
                StateValuesOperatorVtable::<3>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperatorVtable<3>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream_4(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable_2<4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable_2::<4> {
            destroy: StateValuesOperatorVtable::<4>::destroy,
            delete: |p0| unsafe {
                StateValuesOperatorVtable::<4>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperatorVtable<4>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream_4(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable_2<5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable_2::<5> {
            destroy: StateValuesOperatorVtable::<5>::destroy,
            delete: |p0| unsafe {
                StateValuesOperatorVtable::<5>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperatorVtable<5>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream_4(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable_2<6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable_2::<6> {
            destroy: StateValuesOperatorVtable::<6>::destroy,
            delete: |p0| unsafe {
                StateValuesOperatorVtable::<6>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperatorVtable<6>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream_4(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_7_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable_2<7>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable_2::<7> {
            destroy: StateValuesOperatorVtable::<7>::destroy,
            delete: |p0| unsafe {
                StateValuesOperatorVtable::<7>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperatorVtable<7>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream_4(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_8_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable_2<8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable_2::<8> {
            destroy: StateValuesOperatorVtable::<8>::destroy,
            delete: |p0| unsafe {
                StateValuesOperatorVtable::<8>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperatorVtable<8>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream_3(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream_4(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::print_verbosity(p2),
                )
            },
        },
    },));
