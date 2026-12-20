// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/simplified-lowering-verifier.cc, src/compiler/simplified-lowering-verifier.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::Is64;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::vector_Type;
use crate::lib::initializer_list::initializer_list;
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_Node_ptr_6cb6};
use crate::src::base::container_utils::vector_append_ZoneVector_Node_ptr_Uses;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_6562b, base_CmpNEImpl_T_T_425_f2b8f};
use crate::src::codegen::machine_type::{MachineType, machine_representation, machine_semantic};
use crate::src::compiler::common_operator::{
    BranchParametersOf, MachineTypesOf, SLVerifierHintParameters, SLVerifierHintParametersOf, ValueInputCountOfReturn,
    branch_semantics,
};
use crate::src::compiler::globals::check_for_minus_zero_mode;
use crate::src::compiler::node::{Node, Node_Uses};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::operator::{OpParameter, Operator, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5};
use crate::src::compiler::simplified_operator::{CheckMinusZeroParameters, CheckMinusZeroParametersOf};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::{
    IdentifyZeros, Truncation, Truncation_TruncationKind, kDistinguishZeros, truncation_truncation_kind,
};
use crate::src::copies::base::logging::CmpEQImpl_Truncation_ref_Truncation_ref;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneUnorderedMap_Node_ptr_ZoneVector_Node_ptr, ZoneVector};

pub unsafe fn IsNonTruncatingMachineTypeFor(mt: *const MachineType, type_: *const Type, graph_zone: *mut Zone) -> bool {
    if (*type_).IsNone() {
        return true;
    }
    // TODO(nicohartmann@): Add more cases here.
    if Type::Is(type_, Type::BigInt()) {
        if (*mt).representation() == machine_representation::kWord64 {
            return Type::Is(type_, Type::SignedBigInt64()) || Type::Is(type_, Type::UnsignedBigInt64());
        }
        return (*mt).representation() == machine_representation::kTaggedPointer
            || (*mt).representation() == machine_representation::kTagged;
    }
    match (*mt).representation() {
        machine_representation::kBit => {
            rt::check!(
                (*mt).semantic() == machine_semantic::kBool || (*mt).semantic() == machine_semantic::kAny,
                V8_Fatal,
                c"mt.semantic() == MachineSemantic::kBool || mt.semantic() == MachineSemantic::kAny"
            );
            Type::Is(type_, Type::Boolean()) || Type::Is(type_, Type::Range_f64(0.0, 1.0, graph_zone))
        }
        _ => true,
    }
}

impl SimplifiedLoweringVerifier {
    pub unsafe fn CheckType(this: *mut Self, node: *mut Node, type_: *const Type) {
        rt::check!(NodeProperties::IsTyped(node), V8_Fatal, c"NodeProperties::IsTyped(node)");
        let node_type = NodeProperties::GetType(node);
        if !Type::Is(type_, node_type) {
            rt::local!(type_str, ostringstream);
            ostringstream::ctor(type_str);
            let _type_str = rt::guard(type_str);
            Type::PrintTo(type_, type_str as *mut ostream);
            rt::local!(node_type_str, ostringstream);
            ostringstream::ctor(node_type_str);
            let _node_type_str = rt::guard(node_type_str);
            Type::PrintTo(&raw const node_type, node_type_str as *mut ostream);
            {
                rt::temp!(t_1, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                V8_Fatal(c"SimplifiedLoweringVerifierError: verified type %s of node #%d:%s does not match with type %s assigned during lowering".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    ostringstream::str__const(t_1.p(), type_str);
                    t_1.live()
                }), Node::id(node), Operator::mnemonic(Node::op(node)), <basic_string<i8>>::__Cr_c_str_const_e0295({
                    ostringstream::str__const(t_2.p(), node_type_str);
                    t_2.live()
                })))
            }
        }
    }

    pub unsafe fn CheckAndSet(this: *mut Self, node: *mut Node, type_: *const Type, trunc: *const Truncation) {
        if NodeProperties::IsTyped(node) {
            Self::CheckType(this, node, type_);
        } else {
            // We store the type inferred by the verification pass. We do not update
            // the node's type directly, because following phases might encounter
            // unsound types as long as the verification is not complete.
            Self::SetType(this, node, type_);
        }
        Self::SetTruncation(this, node, &Self::GeneralizeTruncation(this, trunc, type_));
    }

    pub unsafe fn ReportInvalidTypeCombination(this: *mut Self, node: *mut Node, types: *const vector_Type) {
        rt::local!(types_str, ostringstream);
        ostringstream::ctor(types_str);
        let _types_str = rt::guard(types_str);
        let mut i: usize = 0;
        while i < vector_Type::size(types) {
            if i != 0 {
                op_shl_char_traits_i8_i8_ptr(types_str as *mut ostream, c", ".as_ptr());
            }
            Type::PrintTo(vector_Type::op_index_const(types, i), types_str as *mut ostream);
            i = i.wrapping_add(1);
        }
        rt::local!(graph_str, ostringstream);
        ostringstream::ctor(graph_str);
        let _graph_str = rt::guard(graph_str);
        Node::Print_ostream_ref(node, graph_str as *mut ostream, 2);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            V8_Fatal(c"SimplifiedLoweringVerifierError: invalid combination of input types %s  for node #%d:%s.\n\nGraph is: %s".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                ostringstream::str__const(t_1.p(), types_str);
                t_1.live()
            }), Node::id(node), Operator::mnemonic(Node::op(node)), <basic_string<i8>>::__Cr_c_str_const_e0295({
                ostringstream::str__const(t_2.p(), graph_str);
                t_2.live()
            })))
        }
    }
}

pub unsafe fn IsModuloTruncation(truncation: *const Truncation) -> bool {
    (*truncation).IsUsedAsWord32()
        || (Is64() && (*truncation).IsUsedAsWord64())
        || Truncation::IsLessGeneralThan(&Truncation::Any(kDistinguishZeros, false), *truncation)
}

impl SimplifiedLoweringVerifier {
    /// Generalize to a less strict truncation in the context of a given type. For
    /// example, a Truncation::kWord32[kIdentifyZeros] does not have any effect on
    /// a type Range(0, 100), because all equivalence classes are singleton, for
    /// the values of the given type. We can use Truncation::Any[kDistinguishZeros]
    /// instead to avoid a combinatorial explosion of occurring type-truncation-
    /// pairs.
    pub unsafe fn GeneralizeTruncation(
        this: *const Self,
        truncation: *const Truncation,
        type_: *const Type,
    ) -> Truncation {
        let mut identify_zeros = (*truncation).identify_zeros();
        if !Type::Maybe(type_, Type::MinusZero()) {
            identify_zeros = kDistinguishZeros;
        }
        match (*truncation).kind() {
            truncation_truncation_kind::kAny => Truncation::Any(identify_zeros, false),
            truncation_truncation_kind::kBool => {
                if Type::Is(type_, Type::Boolean()) {
                    return Truncation::Any(kDistinguishZeros, false);
                }
                Truncation::new(truncation_truncation_kind::kBool, identify_zeros, false)
            }
            truncation_truncation_kind::kWord32 => {
                if Type::Is(type_, Type::Signed32OrMinusZero()) || Type::Is(type_, Type::Unsigned32OrMinusZero()) {
                    return Truncation::Any(identify_zeros, false);
                }
                Truncation::new(truncation_truncation_kind::kWord32, identify_zeros, false)
            }
            truncation_truncation_kind::kWord64 => {
                if Type::Is(type_, Type::BigInt()) {
                    if Type::Is(type_, Type::SignedBigInt64()) || Type::Is(type_, Type::UnsignedBigInt64()) {
                        return Truncation::Any(kDistinguishZeros, false);
                    }
                } else if Type::Is(type_, (*TypeCache::Get()).kSafeIntegerOrMinusZero) {
                    return Truncation::Any(identify_zeros, false);
                }
                Truncation::new(truncation_truncation_kind::kWord64, identify_zeros, false)
            }
            _ => {
                // TODO(nicohartmann): Support remaining truncations.
                rt::fatal!(V8_Fatal, c"unreachable code")
            }
        }
    }

    pub unsafe fn JoinTruncation(this: *mut Self, t1: *const Truncation, t2: *const Truncation) -> Truncation {
        let kind: Truncation_TruncationKind = if Truncation::LessGeneral((*t1).kind(), (*t2).kind()) {
            (*t1).kind()
        } else {
            rt::check!(
                Truncation::LessGeneral((*t2).kind(), (*t1).kind()),
                V8_Fatal,
                c"Truncation::LessGeneral(t2.kind(), t1.kind())"
            );
            (*t2).kind()
        };
        let identify_zeros: IdentifyZeros =
            if Truncation::LessGeneralIdentifyZeros((*t1).identify_zeros(), (*t2).identify_zeros()) {
                (*t1).identify_zeros()
            } else {
                (*t2).identify_zeros()
            };
        Truncation::new(kind, identify_zeros, false)
    }

    pub unsafe fn VisitNode(this: *mut Self, node: *mut Node, op_typer: *mut OperationTyper) {
        match Node::opcode(node) {
            IrOpcode::kStart
            | IrOpcode::kIfTrue
            | IrOpcode::kIfFalse
            | IrOpcode::kMerge
            | IrOpcode::kEnd
            | IrOpcode::kEffectPhi
            | IrOpcode::kCheckpoint
            | IrOpcode::kFrameState
            | IrOpcode::kJSStackCheck => {}
            IrOpcode::kInt32Constant => {
                // NOTE: Constants require special handling as they are shared between
                // machine graphs and non-machine graphs lowered during SL. The former
                // might have assigned Type::Machine() to the constant, but to be able
                // to provide a different type for uses of constants that don't come
                // from machine graphs, the machine-uses of Int32Constants have been
                // put behind additional SLVerifierHints to provide the required
                // Type::Machine() to them, such that we can treat constants here as
                // having JS types to satisfy their non-machine uses.
                let value =
                    *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node));
                let type_ = Type::Constant(value as f64, Self::graph_zone(this));
                Self::SetType(this, node, &raw const type_);
                Self::SetTruncation(
                    this,
                    node,
                    &Self::GeneralizeTruncation(this, &Truncation::Word32(), &raw const type_),
                );
            }
            IrOpcode::kInt64Constant | IrOpcode::kFloat64Constant => {
                // Constants might be untyped, because they are cached in the graph and
                // used in different contexts such that no single type can be assigned.
                // Their type is provided by an introduced TypeGuard where necessary.
            }
            IrOpcode::kHeapConstant => {}
            IrOpcode::kCheckedFloat64ToInt32 => {
                let mut input_type = Self::InputType(this, node, 0);
                let p = CheckMinusZeroParametersOf(Node::op(node));
                if CheckMinusZeroParameters::mode(p) == check_for_minus_zero_mode::kCheckForMinusZero {
                    // Remove -0 from input_type.
                    input_type = Type::Intersect(input_type, Type::Signed32(), Self::graph_zone(this));
                } else {
                    input_type = Type::Intersect(input_type, Type::Signed32OrMinusZero(), Self::graph_zone(this));
                }
                Self::CheckAndSet(this, node, &raw const input_type, &Truncation::Word32());
            }
            IrOpcode::kCheckedTaggedToTaggedSigned => {
                let mut input_type = Self::InputType(this, node, 0);
                let mut output_type = Type::Intersect(input_type, Type::SignedSmall(), Self::graph_zone(this));
                let output_trunc = Self::InputTruncation(this, node, 0);
                Self::CheckAndSet(this, node, &raw const output_type, &raw const output_trunc);
            }
            IrOpcode::kCheckedTaggedToTaggedPointer => {
                Self::CheckAndSet(this, node, &Self::InputType(this, node, 0), &Self::InputTruncation(this, node, 0));
            }
            IrOpcode::kTruncateTaggedToBit => {
                let mut input_type = Self::InputType(this, node, 0);
                let mut input_trunc = Self::InputTruncation(this, node, 0);
                // Cannot have other truncation here, because identified values lead to
                // different results when converted to bit.
                rt::check!(
                    input_trunc.op_eq(Truncation::Bool())
                        || input_trunc.op_eq(Truncation::Any(kDistinguishZeros, false)),
                    V8_Fatal,
                    c"input_trunc == Truncation::Bool() || input_trunc == Truncation::Any()"
                );
                let mut output_type = OperationTyper::ToBoolean(op_typer, input_type);
                Self::CheckAndSet(this, node, &raw const output_type, &Truncation::Bool());
            }
            IrOpcode::kInt32Add => {
                let mut left_type = Self::InputType(this, node, 0);
                let mut right_type = Self::InputType(this, node, 1);
                let mut output_type = Type::new();
                if left_type.IsNone() && right_type.IsNone() {
                    output_type = Type::None_();
                } else if Type::Is(&raw const left_type, Type::Machine())
                    && Type::Is(&raw const right_type, Type::Machine())
                {
                    output_type = Type::Machine();
                } else if Type::Is(&raw const left_type, Type::NumberOrOddball())
                    && Type::Is(&raw const right_type, Type::NumberOrOddball())
                {
                    left_type = OperationTyper::ToNumber(op_typer, left_type);
                    right_type = OperationTyper::ToNumber(op_typer, right_type);
                    output_type = OperationTyper::NumberAdd(op_typer, left_type, right_type);
                } else {
                    {
                        let mut t_2 = rt::room!([Type; 2]);
                        rt::temp!(t_1, vector_Type);
                        vector_Type::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<Type> {
                                __begin_: {
                                    t_2 = [left_type, right_type];
                                    &raw const t_2
                                } as *const Type,
                                __size_: 2,
                            },
                        );
                        Self::ReportInvalidTypeCombination(this, node, t_1.live());
                    }
                }
                let output_trunc = Self::JoinTruncation_Truncation_ref(
                    this,
                    &Self::InputTruncation(this, node, 0),
                    &Self::InputTruncation(this, node, 1),
                    &Truncation::Word32(),
                );
                rt::check!(IsModuloTruncation(&raw const output_trunc), V8_Fatal, c"IsModuloTruncation(output_trunc)");
                Self::CheckAndSet(this, node, &raw const output_type, &raw const output_trunc);
            }
            IrOpcode::kInt32Sub => {
                let mut left_type = Self::InputType(this, node, 0);
                let mut right_type = Self::InputType(this, node, 1);
                let mut output_type = Type::new();
                if left_type.IsNone() && right_type.IsNone() {
                    output_type = Type::None_();
                } else if Type::Is(&raw const left_type, Type::Machine())
                    && Type::Is(&raw const right_type, Type::Machine())
                {
                    output_type = Type::Machine();
                } else if Type::Is(&raw const left_type, Type::NumberOrOddball())
                    && Type::Is(&raw const right_type, Type::NumberOrOddball())
                {
                    left_type = OperationTyper::ToNumber(op_typer, left_type);
                    right_type = OperationTyper::ToNumber(op_typer, right_type);
                    output_type = OperationTyper::NumberSubtract(op_typer, left_type, right_type);
                } else {
                    {
                        let mut t_4 = rt::room!([Type; 2]);
                        rt::temp!(t_3, vector_Type);
                        vector_Type::__Cr_ctor_T_494ed(
                            t_3.p(),
                            initializer_list::<Type> {
                                __begin_: {
                                    t_4 = [left_type, right_type];
                                    &raw const t_4
                                } as *const Type,
                                __size_: 2,
                            },
                        );
                        Self::ReportInvalidTypeCombination(this, node, t_3.live());
                    }
                }
                let output_trunc = Self::JoinTruncation_Truncation_ref(
                    this,
                    &Self::InputTruncation(this, node, 0),
                    &Self::InputTruncation(this, node, 1),
                    &Truncation::Word32(),
                );
                rt::check!(IsModuloTruncation(&raw const output_trunc), V8_Fatal, c"IsModuloTruncation(output_trunc)");
                Self::CheckAndSet(this, node, &raw const output_type, &raw const output_trunc);
            }
            IrOpcode::kChangeInt31ToTaggedSigned
            | IrOpcode::kChangeInt32ToTagged
            | IrOpcode::kChangeFloat32ToFloat64
            | IrOpcode::kChangeInt32ToInt64
            | IrOpcode::kChangeUint32ToUint64
            | IrOpcode::kChangeUint64ToTagged => {
                // These change operators do not truncate any values and can simply
                // forward input type and truncation.
                Self::CheckAndSet(this, node, &Self::InputType(this, node, 0), &Self::InputTruncation(this, node, 0));
            }
            IrOpcode::kChangeFloat64ToInt64 | IrOpcode::kTruncateFloat64ToInt64 => {
                let output_trunc =
                    Self::JoinTruncation(this, &Self::InputTruncation(this, node, 0), &Truncation::Word64());
                Self::CheckAndSet(this, node, &Self::InputType(this, node, 0), &raw const output_trunc);
            }
            IrOpcode::kInt64Add => {
                let mut left_type = Self::InputType(this, node, 0);
                let mut right_type = Self::InputType(this, node, 1);
                let mut output_type = Type::new();
                if left_type.IsNone() && right_type.IsNone() {
                    // None x None -> None
                    output_type = Type::None_();
                } else if Type::Is(&raw const left_type, Type::Machine())
                    && Type::Is(&raw const right_type, Type::Machine())
                {
                    // Machine x Machine -> Machine
                    output_type = Type::Machine();
                } else if Type::Is(&raw const left_type, Type::BigInt())
                    && Type::Is(&raw const right_type, Type::BigInt())
                {
                    // BigInt x BigInt -> BigInt
                    output_type = OperationTyper::BigIntAdd(op_typer, left_type, right_type);
                } else if Type::Is(&raw const left_type, Type::NumberOrOddball())
                    && Type::Is(&raw const right_type, Type::NumberOrOddball())
                {
                    // Number x Number -> Number
                    left_type = OperationTyper::ToNumber(op_typer, left_type);
                    right_type = OperationTyper::ToNumber(op_typer, right_type);
                    output_type = OperationTyper::NumberAdd(op_typer, left_type, right_type);
                } else {
                    // Invalid type combination.
                    {
                        let mut t_6 = rt::room!([Type; 2]);
                        rt::temp!(t_5, vector_Type);
                        vector_Type::__Cr_ctor_T_494ed(
                            t_5.p(),
                            initializer_list::<Type> {
                                __begin_: {
                                    t_6 = [left_type, right_type];
                                    &raw const t_6
                                } as *const Type,
                                __size_: 2,
                            },
                        );
                        Self::ReportInvalidTypeCombination(this, node, t_5.live());
                    }
                }
                let output_trunc = Self::JoinTruncation_Truncation_ref(
                    this,
                    &Self::InputTruncation(this, node, 0),
                    &Self::InputTruncation(this, node, 1),
                    &Truncation::Word64(),
                );
                rt::check!(IsModuloTruncation(&raw const output_trunc), V8_Fatal, c"IsModuloTruncation(output_trunc)");
                Self::CheckAndSet(this, node, &raw const output_type, &raw const output_trunc);
            }
            IrOpcode::kInt64Sub => {
                let mut left_type = Self::InputType(this, node, 0);
                let mut right_type = Self::InputType(this, node, 1);
                let mut output_type = Type::new();
                if left_type.IsNone() && right_type.IsNone() {
                    // None x None -> None
                    output_type = Type::None_();
                } else if Type::Is(&raw const left_type, Type::Machine())
                    && Type::Is(&raw const right_type, Type::Machine())
                {
                    // Machine x Machine -> Machine
                    output_type = Type::Machine();
                } else if Type::Is(&raw const left_type, Type::BigInt())
                    && Type::Is(&raw const right_type, Type::BigInt())
                {
                    // BigInt x BigInt -> BigInt
                    output_type = OperationTyper::BigIntSubtract(op_typer, left_type, right_type);
                } else if Type::Is(&raw const left_type, Type::NumberOrOddball())
                    && Type::Is(&raw const right_type, Type::NumberOrOddball())
                {
                    // Number x Number -> Number
                    left_type = OperationTyper::ToNumber(op_typer, left_type);
                    right_type = OperationTyper::ToNumber(op_typer, right_type);
                    output_type = OperationTyper::NumberSubtract(op_typer, left_type, right_type);
                } else {
                    // Invalid type combination.
                    {
                        let mut t_8 = rt::room!([Type; 2]);
                        rt::temp!(t_7, vector_Type);
                        vector_Type::__Cr_ctor_T_494ed(
                            t_7.p(),
                            initializer_list::<Type> {
                                __begin_: {
                                    t_8 = [left_type, right_type];
                                    &raw const t_8
                                } as *const Type,
                                __size_: 2,
                            },
                        );
                        Self::ReportInvalidTypeCombination(this, node, t_7.live());
                    }
                }
                let output_trunc = Self::JoinTruncation_Truncation_ref(
                    this,
                    &Self::InputTruncation(this, node, 0),
                    &Self::InputTruncation(this, node, 1),
                    &Truncation::Word64(),
                );
                rt::check!(IsModuloTruncation(&raw const output_trunc), V8_Fatal, c"IsModuloTruncation(output_trunc)");
                Self::CheckAndSet(this, node, &raw const output_type, &raw const output_trunc);
            }
            IrOpcode::kDeadValue => {
                for i in 0..Operator::ValueInputCount(Node::op(node)) {
                    let input = NodeProperties::GetValueInput(node, i);
                    rt::check!(
                        !IrOpcode::IsConstantOpcode(Node::opcode(input)),
                        V8_Fatal,
                        c"!IrOpcode::IsConstantOpcode(input->opcode())"
                    );
                    rt::check!(
                        !IrOpcode::IsMachineConstantOpcode(Node::opcode(input)),
                        V8_Fatal,
                        c"!IrOpcode::IsMachineConstantOpcode(input->opcode())"
                    );
                    let _cmp = base_CmpNEImpl_T_T_425_f2b8f(Node::opcode(input), IrOpcode::kPlug);
                    rt::check!(_cmp, V8_Fatal, c"input->opcode() != IrOpcode::kPlug");
                    rt::check!(Self::InputType(this, node, i).IsNone(), V8_Fatal, c"InputType(node, i).IsNone()");
                }
                Self::CheckAndSet(this, node, &Type::None_(), &Truncation::Any(kDistinguishZeros, false));
            }
            IrOpcode::kTypeGuard => {
                let mut output_type =
                    OperationTyper::TypeTypeGuard(op_typer, Node::op(node), Self::InputType(this, node, 0));
                // TypeGuard has no effect on trunction, but the restricted type may help
                // generalize it.
                Self::CheckAndSet(this, node, &raw const output_type, &Self::InputTruncation(this, node, 0));
            }
            IrOpcode::kTruncateBigIntToWord64 => {
                let mut input_type = Self::InputType(this, node, 0);
                rt::check!(Type::Is(&raw const input_type, Type::BigInt()), V8_Fatal, c"input_type.Is(Type::BigInt())");
                rt::check!(
                    Truncation::IsLessGeneralThan(&Truncation::Word64(), Self::InputTruncation(this, node, 0)),
                    V8_Fatal,
                    c"Truncation::Word64().IsLessGeneralThan(InputTruncation(node, 0))"
                );
                Self::CheckAndSet(this, node, &raw const input_type, &Truncation::Word64());
            }
            IrOpcode::kChangeTaggedSignedToInt64 => {
                let mut input_type = Self::InputType(this, node, 0);
                rt::check!(Type::Is(&raw const input_type, Type::Number()), V8_Fatal, c"input_type.Is(Type::Number())");
                let output_trunc =
                    Self::JoinTruncation(this, &Self::InputTruncation(this, node, 0), &Truncation::Word64());
                Self::CheckAndSet(this, node, &raw const input_type, &raw const output_trunc);
            }
            IrOpcode::kCheckBigInt => {
                let mut input_type = Self::InputType(this, node, 0);
                input_type = Type::Intersect(input_type, Type::BigInt(), Self::graph_zone(this));
                Self::CheckAndSet(this, node, &raw const input_type, &Self::InputTruncation(this, node, 0));
            }
            IrOpcode::kCheckedBigIntToBigInt64 => {
                let mut input_type = Self::InputType(this, node, 0);
                rt::check!(Type::Is(&raw const input_type, Type::BigInt()), V8_Fatal, c"input_type.Is(Type::BigInt())");
                input_type = Type::Intersect(input_type, Type::SignedBigInt64(), Self::graph_zone(this));
                Self::CheckAndSet(this, node, &raw const input_type, &Self::InputTruncation(this, node, 0));
            }
            IrOpcode::kReturn => {
                let return_value_count = ValueInputCountOfReturn(Node::op(node));
                for i in 0..return_value_count {
                    let mut input_type = Self::InputType(this, node, 1i32.wrapping_add(i));
                    let mut input_trunc = Self::InputTruncation(this, node, 1i32.wrapping_add(i));
                    input_trunc = Self::GeneralizeTruncation(this, &raw const input_trunc, &raw const input_type);
                    // No values must be lost due to truncation.
                    let _cmp =
                        CmpEQImpl_Truncation_ref_Truncation_ref(input_trunc, Truncation::Any(kDistinguishZeros, false));
                    rt::check!(_cmp, V8_Fatal, c"input_trunc == Truncation::Any()");
                }
            }
            IrOpcode::kSLVerifierHint => {
                let mut output_type = Self::InputType(this, node, 0);
                let output_trunc = Self::InputTruncation(this, node, 0);
                let p = SLVerifierHintParametersOf(Node::op(node));
                let semantics = SLVerifierHintParameters::semantics(p);
                if !semantics.is_null() {
                    match Operator::opcode(semantics) as IrOpcode_Value {
                        IrOpcode::kPlainPrimitiveToNumber => {
                            output_type = OperationTyper::ToNumber(op_typer, output_type);
                        }
                        _ => {
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                    }
                }
                if (*SLVerifierHintParameters::override_output_type(p)).__Cr_to_bool_const_b2e93() {
                    output_type = *__Cr_optional_15d95::<Type>::__Cr_op_deref_const_d5249(
                        SLVerifierHintParameters::override_output_type(p),
                    );
                }
                Self::SetType(this, node, &raw const output_type);
                Self::SetTruncation(
                    this,
                    node,
                    &Self::GeneralizeTruncation(this, &raw const output_trunc, &raw const output_type),
                );
            }
            IrOpcode::kBranch => {
                let _cmp = base_CmpEQImpl_T_T_424_6562b(
                    (*BranchParametersOf(Node::op(node))).semantics(),
                    branch_semantics::kMachine,
                );
                rt::check!(_cmp, V8_Fatal, c"BranchParametersOf(node->op()).semantics() == BranchSemantics::kMachine");
                let mut input_type = Self::InputType(this, node, 0);
                rt::check!(
                    Type::Is(&raw const input_type, Type::Boolean())
                        || Type::Is(&raw const input_type, Type::Machine()),
                    V8_Fatal,
                    c"input_type.Is(Type::Boolean()) || input_type.Is(Type::Machine())"
                );
            }
            IrOpcode::kTypedStateValues => {
                let machine_types = MachineTypesOf(Node::op(node));
                let mut i: i32 = 0;
                while i < ZoneVector::<MachineType>::size(machine_types) as i32 {
                    // Inputs must not be truncated.
                    let _cmp = CmpEQImpl_Truncation_ref_Truncation_ref(
                        Self::InputTruncation(this, node, i),
                        Truncation::Any(kDistinguishZeros, false),
                    );
                    rt::check!(_cmp, V8_Fatal, c"InputTruncation(node, i) == Truncation::Any()");
                    rt::check!(
                        IsNonTruncatingMachineTypeFor(
                            ZoneVector::<MachineType>::at_const(machine_types, i as usize),
                            &Self::InputType(this, node, i),
                            Self::graph_zone(this)
                        ),
                        V8_Fatal,
                        c"IsNonTruncatingMachineTypeFor(machine_types->at(i), InputType(node, i), graph_zone())"
                    );
                    i = i.wrapping_add(1);
                }
            }
            IrOpcode::kParameter => {
                rt::check!(NodeProperties::IsTyped(node), V8_Fatal, c"NodeProperties::IsTyped(node)");
                Self::SetTruncation(this, node, &Truncation::Any(kDistinguishZeros, false));
            }
            IrOpcode::kEnterMachineGraph | IrOpcode::kExitMachineGraph => {
                // Eliminated during lowering.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            // Control operators
            // Constant operators
            // Inner operators
            // Simplified change operators
            // Simplified checked operators
            // Simplified unary bigint operators
            // Binary 32bit machine operators
            // Binary 64bit machine operators
            IrOpcode::kLoop
            | IrOpcode::kSwitch
            | IrOpcode::kIfSuccess
            | IrOpcode::kIfException
            | IrOpcode::kIfValue
            | IrOpcode::kIfDefault
            | IrOpcode::kDeoptimize
            | IrOpcode::kDeoptimizeIf
            | IrOpcode::kDeoptimizeUnless
            | IrOpcode::kTrapIf
            | IrOpcode::kTrapUnless
            | IrOpcode::kAssert
            | IrOpcode::kTailCall
            | IrOpcode::kTerminate
            | IrOpcode::kThrow
            | IrOpcode::kTraceInstruction
            | IrOpcode::kTaggedIndexConstant
            | IrOpcode::kFloat32Constant
            | IrOpcode::kExternalConstant
            | IrOpcode::kNumberConstant
            | IrOpcode::kPointerConstant
            | IrOpcode::kCompressedHeapConstant
            | IrOpcode::kTrustedHeapConstant
            | IrOpcode::kRelocatableInt32Constant
            | IrOpcode::kRelocatableInt64Constant
            | IrOpcode::kSelect
            | IrOpcode::kPhi
            | IrOpcode::kInductionVariablePhi
            | IrOpcode::kBeginRegion
            | IrOpcode::kFinishRegion
            | IrOpcode::kStateValues
            | IrOpcode::kArgumentsElementsState
            | IrOpcode::kArgumentsLengthState
            | IrOpcode::kObjectState
            | IrOpcode::kObjectId
            | IrOpcode::kTypedObjectState
            | IrOpcode::kCall
            | IrOpcode::kOsrValue
            | IrOpcode::kLoopExit
            | IrOpcode::kLoopExitValue
            | IrOpcode::kLoopExitEffect
            | IrOpcode::kProjection
            | IrOpcode::kRetain
            | IrOpcode::kMapGuard
            | IrOpcode::kUnreachable
            | IrOpcode::kDead
            | IrOpcode::kPlug
            | IrOpcode::kMajorGCForCompilerTesting
            | IrOpcode::kLoadTrustedPointer
            | IrOpcode::kStaticAssert
            | IrOpcode::kChangeTaggedSignedToInt32
            | IrOpcode::kChangeTaggedToInt32
            | IrOpcode::kChangeTaggedToInt64
            | IrOpcode::kChangeTaggedToUint32
            | IrOpcode::kChangeTaggedToFloat64
            | IrOpcode::kChangeTaggedToTaggedSigned
            | IrOpcode::kChangeTaggedToTaggedPointer
            | IrOpcode::kChangeSmiOrHoleToFloat64
            | IrOpcode::kChangeNumberOrHoleToFloat64
            | IrOpcode::kChangeInt64ToTagged
            | IrOpcode::kChangeUint32ToTagged
            | IrOpcode::kChangeFloat64ToTagged
            | IrOpcode::kChangeFloat64ToTaggedPointer
            | IrOpcode::kChangeFloat64OrUndefinedToTagged
            | IrOpcode::kChangeTaggedToBit
            | IrOpcode::kChangeBitToTagged
            | IrOpcode::kChangeInt64ToBigInt
            | IrOpcode::kChangeUint64ToBigInt
            | IrOpcode::kTruncateNumberOrOddballToWord32
            | IrOpcode::kTruncateSmiOrHoleToWord32
            | IrOpcode::kTruncateNumberOrOddballOrHoleToWord32
            | IrOpcode::kTruncateTaggedToFloat64
            | IrOpcode::kTruncateTaggedToFloat64PreserveUndefined
            | IrOpcode::kTruncateTaggedPointerToBit
            | IrOpcode::kCheckedInt32Add
            | IrOpcode::kCheckedInt32Sub
            | IrOpcode::kCheckedInt32Div
            | IrOpcode::kCheckedInt32Mod
            | IrOpcode::kCheckedUint32Div
            | IrOpcode::kCheckedUint32Mod
            | IrOpcode::kCheckedInt32Mul
            | IrOpcode::kCheckedAdditiveSafeIntegerAdd
            | IrOpcode::kCheckedAdditiveSafeIntegerSub
            | IrOpcode::kCheckedInt64Add
            | IrOpcode::kCheckedInt64Sub
            | IrOpcode::kCheckedInt64Mul
            | IrOpcode::kCheckedInt64Div
            | IrOpcode::kCheckedInt64Mod
            | IrOpcode::kCheckedInt32ToTaggedSigned
            | IrOpcode::kCheckedInt64ToInt32
            | IrOpcode::kCheckedInt64ToAdditiveSafeInteger
            | IrOpcode::kCheckedInt64ToTaggedSigned
            | IrOpcode::kCheckedUint32Bounds
            | IrOpcode::kCheckedUint32ToInt32
            | IrOpcode::kCheckedUint32ToTaggedSigned
            | IrOpcode::kCheckedUint64Bounds
            | IrOpcode::kCheckedUint64ToInt32
            | IrOpcode::kCheckedUint64ToInt64
            | IrOpcode::kCheckedUint64ToTaggedSigned
            | IrOpcode::kCheckedFloat64ToAdditiveSafeInteger
            | IrOpcode::kCheckedFloat64ToInt64
            | IrOpcode::kCheckedInt32ToUint64
            | IrOpcode::kCheckedInt64ToUint64
            | IrOpcode::kCheckedFloat64ToUint64
            | IrOpcode::kCheckedTaggedSignedToInt32
            | IrOpcode::kCheckedTaggedToInt32
            | IrOpcode::kCheckedTaggedToArrayIndex
            | IrOpcode::kCheckedTruncateTaggedToWord32
            | IrOpcode::kCheckedTaggedToFloat64
            | IrOpcode::kCheckedTaggedToAdditiveSafeInteger
            | IrOpcode::kCheckedTaggedToInt64
            | IrOpcode::kCheckedTaggedToUint64
            | IrOpcode::kNumberEqual
            | IrOpcode::kNumberLessThan
            | IrOpcode::kNumberLessThanOrEqual
            | IrOpcode::kSpeculativeNumberEqual
            | IrOpcode::kSpeculativeNumberLessThan
            | IrOpcode::kSpeculativeNumberLessThanOrEqual
            | IrOpcode::kReferenceEqual
            | IrOpcode::kSameValue
            | IrOpcode::kSameValueNumbersOnly
            | IrOpcode::kNumberSameValue
            | IrOpcode::kStringEqual
            | IrOpcode::kStringLessThan
            | IrOpcode::kStringLessThanOrEqual
            | IrOpcode::kStringOrOddballStrictEqual
            | IrOpcode::kBigIntEqual
            | IrOpcode::kBigIntLessThan
            | IrOpcode::kBigIntLessThanOrEqual
            | IrOpcode::kSpeculativeBigIntEqual
            | IrOpcode::kSpeculativeBigIntLessThan
            | IrOpcode::kSpeculativeBigIntLessThanOrEqual
            | IrOpcode::kNumberAdd
            | IrOpcode::kNumberSubtract
            | IrOpcode::kNumberMultiply
            | IrOpcode::kNumberDivide
            | IrOpcode::kNumberModulus
            | IrOpcode::kNumberBitwiseOr
            | IrOpcode::kNumberBitwiseXor
            | IrOpcode::kNumberBitwiseAnd
            | IrOpcode::kNumberShiftLeft
            | IrOpcode::kNumberShiftRight
            | IrOpcode::kNumberShiftRightLogical
            | IrOpcode::kNumberAtan2
            | IrOpcode::kNumberImul
            | IrOpcode::kNumberMax
            | IrOpcode::kNumberMin
            | IrOpcode::kNumberPow
            | IrOpcode::kBigIntAdd
            | IrOpcode::kBigIntSubtract
            | IrOpcode::kBigIntMultiply
            | IrOpcode::kBigIntDivide
            | IrOpcode::kBigIntModulus
            | IrOpcode::kBigIntBitwiseAnd
            | IrOpcode::kBigIntBitwiseOr
            | IrOpcode::kBigIntBitwiseXor
            | IrOpcode::kBigIntShiftLeft
            | IrOpcode::kBigIntShiftRight
            | IrOpcode::kSpeculativeNumberAdd
            | IrOpcode::kSpeculativeNumberSubtract
            | IrOpcode::kSpeculativeNumberMultiply
            | IrOpcode::kSpeculativeNumberPow
            | IrOpcode::kSpeculativeNumberDivide
            | IrOpcode::kSpeculativeNumberModulus
            | IrOpcode::kSpeculativeNumberBitwiseAnd
            | IrOpcode::kSpeculativeNumberBitwiseOr
            | IrOpcode::kSpeculativeNumberBitwiseXor
            | IrOpcode::kSpeculativeNumberShiftLeft
            | IrOpcode::kSpeculativeNumberShiftRight
            | IrOpcode::kSpeculativeNumberShiftRightLogical
            | IrOpcode::kSpeculativeAdditiveSafeIntegerAdd
            | IrOpcode::kSpeculativeAdditiveSafeIntegerSubtract
            | IrOpcode::kSpeculativeSmallIntegerAdd
            | IrOpcode::kSpeculativeSmallIntegerSubtract
            | IrOpcode::kNumberAbs
            | IrOpcode::kNumberAcos
            | IrOpcode::kNumberAcosh
            | IrOpcode::kNumberAsin
            | IrOpcode::kNumberAsinh
            | IrOpcode::kNumberAtan
            | IrOpcode::kNumberAtanh
            | IrOpcode::kNumberCbrt
            | IrOpcode::kNumberCeil
            | IrOpcode::kNumberClz32
            | IrOpcode::kNumberCos
            | IrOpcode::kNumberCosh
            | IrOpcode::kNumberExp
            | IrOpcode::kNumberExpm1
            | IrOpcode::kNumberFloor
            | IrOpcode::kNumberFround
            | IrOpcode::kNumberLog
            | IrOpcode::kNumberLog1p
            | IrOpcode::kNumberLog2
            | IrOpcode::kNumberLog10
            | IrOpcode::kNumberRound
            | IrOpcode::kNumberSign
            | IrOpcode::kNumberSin
            | IrOpcode::kNumberSinh
            | IrOpcode::kNumberSqrt
            | IrOpcode::kNumberTan
            | IrOpcode::kNumberTanh
            | IrOpcode::kNumberTrunc
            | IrOpcode::kNumberToBoolean
            | IrOpcode::kNumberToInt32
            | IrOpcode::kNumberToString
            | IrOpcode::kNumberToUint32
            | IrOpcode::kNumberToUint8Clamped
            | IrOpcode::kIntegral32OrMinusZeroToBigInt
            | IrOpcode::kNumberSilenceNaN
            | IrOpcode::kBigIntNegate
            | IrOpcode::kSpeculativeToNumber
            | IrOpcode::kSpeculativeBigIntAsIntN
            | IrOpcode::kSpeculativeBigIntAsUintN
            | IrOpcode::kSpeculativeBigIntNegate
            | IrOpcode::kSpeculativeToBigInt
            | IrOpcode::kSpeculativeBigIntAdd
            | IrOpcode::kSpeculativeBigIntSubtract
            | IrOpcode::kSpeculativeBigIntMultiply
            | IrOpcode::kSpeculativeBigIntDivide
            | IrOpcode::kSpeculativeBigIntModulus
            | IrOpcode::kSpeculativeBigIntBitwiseAnd
            | IrOpcode::kSpeculativeBigIntBitwiseOr
            | IrOpcode::kSpeculativeBigIntBitwiseXor
            | IrOpcode::kSpeculativeBigIntShiftLeft
            | IrOpcode::kSpeculativeBigIntShiftRight
            | IrOpcode::kAllocate
            | IrOpcode::kAllocateRaw
            | IrOpcode::kArgumentsLength
            | IrOpcode::kAssertType
            | IrOpcode::kBooleanNot
            | IrOpcode::kChangeFloat64HoleToTagged
            | IrOpcode::kChangeFloat64OrUndefinedOrHoleToTagged
            | IrOpcode::kCheckBounds
            | IrOpcode::kCheckClosure
            | IrOpcode::kCheckEqualsInternalizedString
            | IrOpcode::kCheckEqualsSymbol
            | IrOpcode::kCheckFloat64Hole
            | IrOpcode::kCheckHeapObject
            | IrOpcode::kCheckIf
            | IrOpcode::kCheckInternalizedString
            | IrOpcode::kCheckMaps
            | IrOpcode::kCheckHomomorphic
            | IrOpcode::kCheckNotTaggedHole
            | IrOpcode::kCheckNumber
            | IrOpcode::kCheckNumberOrUndefined
            | IrOpcode::kCheckNumberFitsInt32
            | IrOpcode::kCheckReceiver
            | IrOpcode::kCheckReceiverOrNullOrUndefined
            | IrOpcode::kCheckSmi
            | IrOpcode::kCheckString
            | IrOpcode::kCheckStringOrStringWrapper
            | IrOpcode::kCheckStringOrOddball
            | IrOpcode::kCheckSymbol
            | IrOpcode::kCheckTurboshaftTypeOf
            | IrOpcode::kCompareMaps
            | IrOpcode::kConvertReceiver
            | IrOpcode::kConvertTaggedHoleToUndefined
            | IrOpcode::kDateNow
            | IrOpcode::kDoubleArrayMax
            | IrOpcode::kDoubleArrayMin
            | IrOpcode::kEnsureWritableFastElements
            | IrOpcode::kFastApiCall
            | IrOpcode::kFindOrderedHashMapEntry
            | IrOpcode::kFindOrderedHashMapEntryForInt32Key
            | IrOpcode::kFindOrderedHashSetEntry
            | IrOpcode::kWeakCollectionGet
            | IrOpcode::kInitializeImmutableInObject
            | IrOpcode::kLoadDataViewElement
            | IrOpcode::kLoadDictionaryField
            | IrOpcode::kLoadElement
            | IrOpcode::kLoadField
            | IrOpcode::kLoadFieldByIndex
            | IrOpcode::kLoadFromObject
            | IrOpcode::kLoadImmutableFromObject
            | IrOpcode::kLoadMessage
            | IrOpcode::kLoadStackArgument
            | IrOpcode::kLoadTypedElement
            | IrOpcode::kMaybeGrowFastElements
            | IrOpcode::kNewArgumentsElements
            | IrOpcode::kNewConsString
            | IrOpcode::kNewDoubleElements
            | IrOpcode::kNewSmiOrObjectElements
            | IrOpcode::kNumberIsFinite
            | IrOpcode::kNumberIsFloat64Hole
            | IrOpcode::kNumberIsInteger
            | IrOpcode::kNumberIsMinusZero
            | IrOpcode::kNumberIsNaN
            | IrOpcode::kNumberIsSafeInteger
            | IrOpcode::kObjectIsArrayBufferView
            | IrOpcode::kObjectIsBigInt
            | IrOpcode::kObjectIsCallable
            | IrOpcode::kObjectIsConstructor
            | IrOpcode::kObjectIsDetectableCallable
            | IrOpcode::kObjectIsFiniteNumber
            | IrOpcode::kObjectIsInteger
            | IrOpcode::kObjectIsMinusZero
            | IrOpcode::kObjectIsNaN
            | IrOpcode::kObjectIsNonCallable
            | IrOpcode::kObjectIsNumber
            | IrOpcode::kObjectIsReceiver
            | IrOpcode::kObjectIsSafeInteger
            | IrOpcode::kObjectIsSmi
            | IrOpcode::kObjectIsString
            | IrOpcode::kObjectIsSymbol
            | IrOpcode::kObjectIsUndetectable
            | IrOpcode::kPlainPrimitiveToFloat64
            | IrOpcode::kPlainPrimitiveToNumber
            | IrOpcode::kPlainPrimitiveToWord32
            | IrOpcode::kRestLength
            | IrOpcode::kRuntimeAbort
            | IrOpcode::kStoreDataViewElement
            | IrOpcode::kStoreElement
            | IrOpcode::kStoreField
            | IrOpcode::kStoreMessage
            | IrOpcode::kStoreSignedSmallElement
            | IrOpcode::kStoreToObject
            | IrOpcode::kStoreTypedElement
            | IrOpcode::kStringCharCodeAt
            | IrOpcode::kStringCodePointAt
            | IrOpcode::kStringConcat
            | IrOpcode::kStringFromCodePointAt
            | IrOpcode::kStringFromSingleCharCode
            | IrOpcode::kStringFromSingleCodePoint
            | IrOpcode::kStringIndexOf
            | IrOpcode::kStringLength
            | IrOpcode::kStringWrapperLength
            | IrOpcode::kStringSubstring
            | IrOpcode::kStringLocaleCompareIntl
            | IrOpcode::kStringToLowerCaseIntl
            | IrOpcode::kStringToNumber
            | IrOpcode::kStringToUpperCaseIntl
            | IrOpcode::kToBoolean
            | IrOpcode::kTransitionAndStoreElement
            | IrOpcode::kTransitionAndStoreNonNumberElement
            | IrOpcode::kTransitionAndStoreNumberElement
            | IrOpcode::kTransitionElementsKind
            | IrOpcode::kTransitionElementsKindOrCheckMap
            | IrOpcode::kTypedArrayLength
            | IrOpcode::kTypeOf
            | IrOpcode::kUnsigned32Divide
            | IrOpcode::kVerifyType
            | IrOpcode::kGetContinuationPreservedEmbedderData
            | IrOpcode::kSetContinuationPreservedEmbedderData
            | IrOpcode::kWord32Equal
            | IrOpcode::kWord64Equal
            | IrOpcode::kInt32LessThan
            | IrOpcode::kInt32LessThanOrEqual
            | IrOpcode::kUint32LessThan
            | IrOpcode::kUint32LessThanOrEqual
            | IrOpcode::kInt64LessThan
            | IrOpcode::kInt64LessThanOrEqual
            | IrOpcode::kUint64LessThan
            | IrOpcode::kUint64LessThanOrEqual
            | IrOpcode::kFloat32Equal
            | IrOpcode::kFloat32LessThan
            | IrOpcode::kFloat32LessThanOrEqual
            | IrOpcode::kFloat64Equal
            | IrOpcode::kFloat64LessThan
            | IrOpcode::kFloat64LessThanOrEqual
            | IrOpcode::kWord32Clz
            | IrOpcode::kWord32Ctz
            | IrOpcode::kInt32AbsWithOverflow
            | IrOpcode::kWord32ReverseBits
            | IrOpcode::kWord32ReverseBytes
            | IrOpcode::kWord32And
            | IrOpcode::kWord32Or
            | IrOpcode::kWord32Xor
            | IrOpcode::kWord32Shl
            | IrOpcode::kWord32Shr
            | IrOpcode::kWord32Sar
            | IrOpcode::kWord32Rol
            | IrOpcode::kWord32Ror
            | IrOpcode::kInt32AddWithOverflow
            | IrOpcode::kInt32SubWithOverflow
            | IrOpcode::kInt32Mul
            | IrOpcode::kInt32MulWithOverflow
            | IrOpcode::kInt32MulHigh
            | IrOpcode::kInt32Div
            | IrOpcode::kInt32Mod
            | IrOpcode::kUint32Div
            | IrOpcode::kUint32Mod
            | IrOpcode::kUint32MulHigh
            | IrOpcode::kWord64And
            | IrOpcode::kWord64Or
            | IrOpcode::kWord64Xor
            | IrOpcode::kWord64Shl
            | IrOpcode::kWord64Shr
            | IrOpcode::kWord64Sar
            | IrOpcode::kWord64Rol
            | IrOpcode::kWord64Ror
            | IrOpcode::kWord64RolLowerable
            | IrOpcode::kWord64RorLowerable
            | IrOpcode::kInt64AddWithOverflow
            | IrOpcode::kInt64SubWithOverflow
            | IrOpcode::kInt64Mul
            | IrOpcode::kInt64MulHigh
            | IrOpcode::kUint64MulHigh
            | IrOpcode::kInt64MulWithOverflow
            | IrOpcode::kInt64Div
            | IrOpcode::kInt64Mod
            | IrOpcode::kUint64Div
            | IrOpcode::kUint64Mod
            | IrOpcode::kFloat32Abs
            | IrOpcode::kFloat32Neg
            | IrOpcode::kFloat32RoundDown
            | IrOpcode::kFloat32RoundTiesEven
            | IrOpcode::kFloat32RoundTruncate
            | IrOpcode::kFloat32RoundUp
            | IrOpcode::kFloat32Sqrt
            | IrOpcode::kFloat32Add
            | IrOpcode::kFloat32Sub
            | IrOpcode::kFloat32Mul
            | IrOpcode::kFloat32Div
            | IrOpcode::kFloat32Max
            | IrOpcode::kFloat32Min
            | IrOpcode::kFloat64Abs
            | IrOpcode::kFloat64Acos
            | IrOpcode::kFloat64Acosh
            | IrOpcode::kFloat64Asin
            | IrOpcode::kFloat64Asinh
            | IrOpcode::kFloat64Atan
            | IrOpcode::kFloat64Atanh
            | IrOpcode::kFloat64Cbrt
            | IrOpcode::kFloat64Cos
            | IrOpcode::kFloat64Cosh
            | IrOpcode::kFloat64Exp
            | IrOpcode::kFloat64Expm1
            | IrOpcode::kFloat64Log
            | IrOpcode::kFloat64Log1p
            | IrOpcode::kFloat64Log10
            | IrOpcode::kFloat64Log2
            | IrOpcode::kFloat64Neg
            | IrOpcode::kFloat64RoundDown
            | IrOpcode::kFloat64RoundTiesAway
            | IrOpcode::kFloat64RoundTiesEven
            | IrOpcode::kFloat64RoundTruncate
            | IrOpcode::kFloat64RoundUp
            | IrOpcode::kFloat64Sin
            | IrOpcode::kFloat64Sinh
            | IrOpcode::kFloat64Sqrt
            | IrOpcode::kFloat64Tan
            | IrOpcode::kFloat64Tanh
            | IrOpcode::kFloat64Atan2
            | IrOpcode::kFloat64Max
            | IrOpcode::kFloat64Min
            | IrOpcode::kFloat64Add
            | IrOpcode::kFloat64Sub
            | IrOpcode::kFloat64Mul
            | IrOpcode::kFloat64Div
            | IrOpcode::kFloat64Mod
            | IrOpcode::kFloat64Pow
            | IrOpcode::kWord32AtomicLoad
            | IrOpcode::kWord32AtomicStore
            | IrOpcode::kWord32AtomicExchange
            | IrOpcode::kWord32AtomicCompareExchange
            | IrOpcode::kWord32AtomicAdd
            | IrOpcode::kWord32AtomicSub
            | IrOpcode::kWord32AtomicAnd
            | IrOpcode::kWord32AtomicOr
            | IrOpcode::kWord32AtomicXor
            | IrOpcode::kWord32AtomicPairLoad
            | IrOpcode::kWord32AtomicPairStore
            | IrOpcode::kWord32AtomicPairAdd
            | IrOpcode::kWord32AtomicPairSub
            | IrOpcode::kWord32AtomicPairAnd
            | IrOpcode::kWord32AtomicPairOr
            | IrOpcode::kWord32AtomicPairXor
            | IrOpcode::kWord32AtomicPairExchange
            | IrOpcode::kWord32AtomicPairCompareExchange
            | IrOpcode::kWord64AtomicLoad
            | IrOpcode::kWord64AtomicStore
            | IrOpcode::kWord64AtomicAdd
            | IrOpcode::kWord64AtomicSub
            | IrOpcode::kWord64AtomicAnd
            | IrOpcode::kWord64AtomicOr
            | IrOpcode::kWord64AtomicXor
            | IrOpcode::kWord64AtomicExchange
            | IrOpcode::kWord64AtomicCompareExchange
            | IrOpcode::kAbortCSADcheck
            | IrOpcode::kDebugBreak
            | IrOpcode::kComment
            | IrOpcode::kLoad
            | IrOpcode::kLoadImmutable
            | IrOpcode::kStore
            | IrOpcode::kStorePair
            | IrOpcode::kStoreTrustedPointer
            | IrOpcode::kStackSlot
            | IrOpcode::kWord32Popcnt
            | IrOpcode::kWord64Popcnt
            | IrOpcode::kWord64Clz
            | IrOpcode::kWord64Ctz
            | IrOpcode::kWord64ClzLowerable
            | IrOpcode::kWord64CtzLowerable
            | IrOpcode::kWord64ReverseBits
            | IrOpcode::kWord64ReverseBytes
            | IrOpcode::kSimd128ReverseBytes
            | IrOpcode::kInt64AbsWithOverflow
            | IrOpcode::kBitcastTaggedToWord
            | IrOpcode::kBitcastTaggedToWordForTagAndSmiBits
            | IrOpcode::kBitcastWordToTagged
            | IrOpcode::kBitcastWordToTaggedSigned
            | IrOpcode::kTruncateFloat64ToWord32
            | IrOpcode::kChangeFloat64ToInt32
            | IrOpcode::kChangeFloat64ToUint32
            | IrOpcode::kChangeFloat64ToUint64
            | IrOpcode::kFloat64SilenceNaN
            | IrOpcode::kTruncateFloat64ToUint32
            | IrOpcode::kTruncateFloat32ToInt32
            | IrOpcode::kTruncateFloat32ToUint32
            | IrOpcode::kTryTruncateFloat32ToInt64
            | IrOpcode::kTryTruncateFloat64ToInt64
            | IrOpcode::kTryTruncateFloat32ToUint64
            | IrOpcode::kTryTruncateFloat64ToUint64
            | IrOpcode::kTryTruncateFloat64ToInt32
            | IrOpcode::kTryTruncateFloat64ToUint32
            | IrOpcode::kChangeInt32ToFloat64
            | IrOpcode::kChangeInt64ToFloat64
            | IrOpcode::kChangeUint32ToFloat64
            | IrOpcode::kChangeFloat16RawBitsToFloat64
            | IrOpcode::kTruncateFloat64ToFloat32
            | IrOpcode::kTruncateFloat64ToFloat16RawBits
            | IrOpcode::kTruncateInt64ToInt32
            | IrOpcode::kRoundFloat64ToInt32
            | IrOpcode::kRoundInt32ToFloat32
            | IrOpcode::kRoundInt64ToFloat32
            | IrOpcode::kRoundInt64ToFloat64
            | IrOpcode::kRoundUint32ToFloat32
            | IrOpcode::kRoundUint64ToFloat32
            | IrOpcode::kRoundUint64ToFloat64
            | IrOpcode::kBitcastFloat32ToInt32
            | IrOpcode::kBitcastFloat64ToInt64
            | IrOpcode::kBitcastInt32ToFloat32
            | IrOpcode::kBitcastInt64ToFloat64
            | IrOpcode::kFloat64ExtractLowWord32
            | IrOpcode::kFloat64ExtractHighWord32
            | IrOpcode::kFloat64InsertLowWord32
            | IrOpcode::kFloat64InsertHighWord32
            | IrOpcode::kWord32Select
            | IrOpcode::kWord64Select
            | IrOpcode::kFloat32Select
            | IrOpcode::kFloat64Select
            | IrOpcode::kLoadStackCheckOffset
            | IrOpcode::kLoadFramePointer
            | IrOpcode::kLoadStackPointer
            | IrOpcode::kSetStackPointer
            | IrOpcode::kLoadParentFramePointer
            | IrOpcode::kLoadRootRegister
            | IrOpcode::kUnalignedLoad
            | IrOpcode::kUnalignedStore
            | IrOpcode::kInt32PairAdd
            | IrOpcode::kInt32PairSub
            | IrOpcode::kInt32PairMul
            | IrOpcode::kWord32PairShl
            | IrOpcode::kWord32PairShr
            | IrOpcode::kWord32PairSar
            | IrOpcode::kTrappingLoad
            | IrOpcode::kTrappingStore
            | IrOpcode::kLoadTrapOnNull
            | IrOpcode::kStoreTrapOnNull
            | IrOpcode::kMemoryBarrier
            | IrOpcode::kSignExtendWord8ToInt32
            | IrOpcode::kSignExtendWord16ToInt32
            | IrOpcode::kSignExtendWord8ToInt64
            | IrOpcode::kSignExtendWord16ToInt64
            | IrOpcode::kSignExtendWord32ToInt64
            | IrOpcode::kStackPointerGreaterThan
            | IrOpcode::kJSEqual
            | IrOpcode::kJSStrictEqual
            | IrOpcode::kJSLessThan
            | IrOpcode::kJSGreaterThan
            | IrOpcode::kJSLessThanOrEqual
            | IrOpcode::kJSGreaterThanOrEqual
            | IrOpcode::kJSBitwiseOr
            | IrOpcode::kJSBitwiseXor
            | IrOpcode::kJSBitwiseAnd
            | IrOpcode::kJSShiftLeft
            | IrOpcode::kJSShiftRight
            | IrOpcode::kJSShiftRightLogical
            | IrOpcode::kJSAdd
            | IrOpcode::kJSSubtract
            | IrOpcode::kJSMultiply
            | IrOpcode::kJSDivide
            | IrOpcode::kJSModulus
            | IrOpcode::kJSExponentiate
            | IrOpcode::kJSHasInPrototypeChain
            | IrOpcode::kJSInstanceOf
            | IrOpcode::kJSOrdinaryHasInstance
            | IrOpcode::kJSDecrement
            | IrOpcode::kJSIncrement
            | IrOpcode::kJSBitwiseNot
            | IrOpcode::kJSNegate
            | IrOpcode::kJSToLength
            | IrOpcode::kJSToName
            | IrOpcode::kJSToNumber
            | IrOpcode::kJSToNumberConvertBigInt
            | IrOpcode::kJSToBigInt
            | IrOpcode::kJSToBigIntConvertNumber
            | IrOpcode::kJSToNumeric
            | IrOpcode::kJSToObject
            | IrOpcode::kJSToString
            | IrOpcode::kJSParseInt
            | IrOpcode::kJSCloneObject
            | IrOpcode::kJSCreate
            | IrOpcode::kJSCreateArguments
            | IrOpcode::kJSCreateArray
            | IrOpcode::kJSCreateArrayFromIterable
            | IrOpcode::kJSCreateArrayIterator
            | IrOpcode::kJSCreateAsyncFunctionObject
            | IrOpcode::kJSCreateBoundFunction
            | IrOpcode::kJSCreateClosure
            | IrOpcode::kJSCreateCollectionIterator
            | IrOpcode::kJSCreateEmptyLiteralArray
            | IrOpcode::kJSCreateEmptyLiteralObject
            | IrOpcode::kJSCreateGeneratorObject
            | IrOpcode::kJSCreateIterResultObject
            | IrOpcode::kJSCreateKeyValueArray
            | IrOpcode::kJSCreateLiteralArray
            | IrOpcode::kJSCreateLiteralObject
            | IrOpcode::kJSCreateLiteralRegExp
            | IrOpcode::kJSCreateObject
            | IrOpcode::kJSCreateStringWrapper
            | IrOpcode::kJSCreatePromise
            | IrOpcode::kJSCreateStringIterator
            | IrOpcode::kJSCreateTypedArray
            | IrOpcode::kJSGetTemplateObject
            | IrOpcode::kJSLoadProperty
            | IrOpcode::kJSLoadNamed
            | IrOpcode::kJSLoadNamedFromSuper
            | IrOpcode::kJSLoadGlobal
            | IrOpcode::kJSSetKeyedProperty
            | IrOpcode::kJSDefineKeyedOwnProperty
            | IrOpcode::kJSSetNamedProperty
            | IrOpcode::kJSSetPrototypeProperties
            | IrOpcode::kJSDefineNamedOwnProperty
            | IrOpcode::kJSStoreGlobal
            | IrOpcode::kJSDefineKeyedOwnPropertyInLiteral
            | IrOpcode::kJSStoreInArrayLiteral
            | IrOpcode::kJSDeleteProperty
            | IrOpcode::kJSHasProperty
            | IrOpcode::kJSGetSuperConstructor
            | IrOpcode::kJSFindNonDefaultConstructorOrConstruct
            | IrOpcode::kJSHasContextExtension
            | IrOpcode::kJSLoadContextNoCell
            | IrOpcode::kJSLoadContext
            | IrOpcode::kJSStoreContextNoCell
            | IrOpcode::kJSStoreContext
            | IrOpcode::kJSCreateFunctionContext
            | IrOpcode::kJSCreateCatchContext
            | IrOpcode::kJSCreateWithContext
            | IrOpcode::kJSCreateBlockContext
            | IrOpcode::kJSCall
            | IrOpcode::kJSCallForwardVarargs
            | IrOpcode::kJSCallWithArrayLike
            | IrOpcode::kJSCallWithSpread
            | IrOpcode::kJSWasmCall
            | IrOpcode::kJSConstructForwardVarargs
            | IrOpcode::kJSConstructForwardAllArgs
            | IrOpcode::kJSConstruct
            | IrOpcode::kJSConstructWithArrayLike
            | IrOpcode::kJSConstructWithSpread
            | IrOpcode::kJSAsyncFunctionAwait
            | IrOpcode::kJSAsyncFunctionEnter
            | IrOpcode::kJSAsyncFunctionReject
            | IrOpcode::kJSAsyncFunctionResolve
            | IrOpcode::kJSCallRuntime
            | IrOpcode::kJSDetachContextCell
            | IrOpcode::kJSForInEnumerate
            | IrOpcode::kJSForInNext
            | IrOpcode::kJSForInPrepare
            | IrOpcode::kJSForOfNext
            | IrOpcode::kJSGetIterator
            | IrOpcode::kJSLoadMessage
            | IrOpcode::kJSStoreMessage
            | IrOpcode::kJSLoadModule
            | IrOpcode::kJSStoreModule
            | IrOpcode::kJSGetImportMeta
            | IrOpcode::kJSGeneratorStore
            | IrOpcode::kJSGeneratorRestoreContinuation
            | IrOpcode::kJSGeneratorRestoreContextNoCell
            | IrOpcode::kJSGeneratorRestoreRegister
            | IrOpcode::kJSGeneratorRestoreInputOrDebugPos
            | IrOpcode::kJSFulfillPromise
            | IrOpcode::kJSPerformPromiseThen
            | IrOpcode::kJSPromiseResolve
            | IrOpcode::kJSRejectPromise
            | IrOpcode::kJSResolvePromise
            | IrOpcode::kJSObjectIsArray
            | IrOpcode::kJSRegExpTest
            | IrOpcode::kJSDebugger => {
                // TODO(nicohartmann@): These operators might need to be supported.
            }
            IrOpcode::kF64x2Splat
            | IrOpcode::kF64x2ExtractLane
            | IrOpcode::kF64x2ReplaceLane
            | IrOpcode::kF64x2MoveLane
            | IrOpcode::kF64x2Abs
            | IrOpcode::kF64x2Neg
            | IrOpcode::kF64x2Sqrt
            | IrOpcode::kF64x2Add
            | IrOpcode::kF64x2Sub
            | IrOpcode::kF64x2Mul
            | IrOpcode::kF64x2Div
            | IrOpcode::kF64x2Min
            | IrOpcode::kF64x2Max
            | IrOpcode::kF64x2Eq
            | IrOpcode::kF64x2Ne
            | IrOpcode::kF64x2Lt
            | IrOpcode::kF64x2Le
            | IrOpcode::kF64x2Qfma
            | IrOpcode::kF64x2Qfms
            | IrOpcode::kF64x2Pmin
            | IrOpcode::kF64x2Pmax
            | IrOpcode::kF64x2Ceil
            | IrOpcode::kF64x2Floor
            | IrOpcode::kF64x2Trunc
            | IrOpcode::kF64x2NearestInt
            | IrOpcode::kF64x2ConvertLowI32x4S
            | IrOpcode::kF64x2ConvertLowI32x4U
            | IrOpcode::kF64x2PromoteLowF32x4
            | IrOpcode::kF32x4Splat
            | IrOpcode::kF32x4ExtractLane
            | IrOpcode::kF32x4ReplaceLane
            | IrOpcode::kF32x4MoveLane
            | IrOpcode::kF32x4SConvertI32x4
            | IrOpcode::kF32x4UConvertI32x4
            | IrOpcode::kF32x4Abs
            | IrOpcode::kF32x4Neg
            | IrOpcode::kF32x4Sqrt
            | IrOpcode::kF32x4Add
            | IrOpcode::kF32x4Sub
            | IrOpcode::kF32x4Mul
            | IrOpcode::kF32x4Div
            | IrOpcode::kF32x4Min
            | IrOpcode::kF32x4Max
            | IrOpcode::kF32x4Eq
            | IrOpcode::kF32x4Ne
            | IrOpcode::kF32x4Lt
            | IrOpcode::kF32x4Le
            | IrOpcode::kF32x4Gt
            | IrOpcode::kF32x4Ge
            | IrOpcode::kF32x4Qfma
            | IrOpcode::kF32x4Qfms
            | IrOpcode::kF32x4Pmin
            | IrOpcode::kF32x4Pmax
            | IrOpcode::kF32x4Ceil
            | IrOpcode::kF32x4Floor
            | IrOpcode::kF32x4Trunc
            | IrOpcode::kF32x4NearestInt
            | IrOpcode::kF32x4DemoteF64x2Zero
            | IrOpcode::kF16x8Splat
            | IrOpcode::kF16x8ExtractLane
            | IrOpcode::kF16x8ReplaceLane
            | IrOpcode::kF16x8MoveLane
            | IrOpcode::kF16x8Abs
            | IrOpcode::kF16x8Neg
            | IrOpcode::kF16x8Sqrt
            | IrOpcode::kF16x8Ceil
            | IrOpcode::kF16x8Floor
            | IrOpcode::kF16x8Trunc
            | IrOpcode::kF16x8NearestInt
            | IrOpcode::kF16x8Add
            | IrOpcode::kF16x8Sub
            | IrOpcode::kF16x8Mul
            | IrOpcode::kF16x8Div
            | IrOpcode::kF16x8Min
            | IrOpcode::kF16x8Max
            | IrOpcode::kF16x8Pmin
            | IrOpcode::kF16x8Pmax
            | IrOpcode::kF16x8Eq
            | IrOpcode::kF16x8Ne
            | IrOpcode::kF16x8Lt
            | IrOpcode::kF16x8Le
            | IrOpcode::kF16x8Gt
            | IrOpcode::kF16x8Ge
            | IrOpcode::kI16x8SConvertF16x8
            | IrOpcode::kI16x8UConvertF16x8
            | IrOpcode::kF16x8SConvertI16x8
            | IrOpcode::kF16x8UConvertI16x8
            | IrOpcode::kF16x8DemoteF32x4Zero
            | IrOpcode::kF16x8DemoteF64x2Zero
            | IrOpcode::kF32x4PromoteLowF16x8
            | IrOpcode::kF16x8Qfma
            | IrOpcode::kF16x8Qfms
            | IrOpcode::kI64x2Splat
            | IrOpcode::kI64x2SplatI32Pair
            | IrOpcode::kI64x2ExtractLane
            | IrOpcode::kI64x2ReplaceLane
            | IrOpcode::kI64x2MoveLane
            | IrOpcode::kI64x2ReplaceLaneI32Pair
            | IrOpcode::kI64x2Abs
            | IrOpcode::kI64x2Neg
            | IrOpcode::kI64x2SConvertI32x4Low
            | IrOpcode::kI64x2SConvertI32x4High
            | IrOpcode::kI64x2UConvertI32x4Low
            | IrOpcode::kI64x2UConvertI32x4High
            | IrOpcode::kI64x2BitMask
            | IrOpcode::kI64x2Shl
            | IrOpcode::kI64x2ShrS
            | IrOpcode::kI64x2Add
            | IrOpcode::kI64x2Sub
            | IrOpcode::kI64x2Mul
            | IrOpcode::kI64x2Eq
            | IrOpcode::kI64x2Ne
            | IrOpcode::kI64x2GtS
            | IrOpcode::kI64x2GeS
            | IrOpcode::kI64x2ShrU
            | IrOpcode::kI64x2ExtMulLowI32x4S
            | IrOpcode::kI64x2ExtMulHighI32x4S
            | IrOpcode::kI64x2ExtMulLowI32x4U
            | IrOpcode::kI64x2ExtMulHighI32x4U
            | IrOpcode::kI32x4Splat
            | IrOpcode::kI32x4ExtractLane
            | IrOpcode::kI32x4ReplaceLane
            | IrOpcode::kI32x4MoveLane
            | IrOpcode::kI32x4SConvertF32x4
            | IrOpcode::kI32x4SConvertI16x8Low
            | IrOpcode::kI32x4SConvertI16x8High
            | IrOpcode::kI32x4Neg
            | IrOpcode::kI32x4Shl
            | IrOpcode::kI32x4ShrS
            | IrOpcode::kI32x4Add
            | IrOpcode::kI32x4Sub
            | IrOpcode::kI32x4Mul
            | IrOpcode::kI32x4MinS
            | IrOpcode::kI32x4MaxS
            | IrOpcode::kI32x4Eq
            | IrOpcode::kI32x4Ne
            | IrOpcode::kI32x4LtS
            | IrOpcode::kI32x4LeS
            | IrOpcode::kI32x4GtS
            | IrOpcode::kI32x4GeS
            | IrOpcode::kI32x4UConvertF32x4
            | IrOpcode::kI32x4UConvertI16x8Low
            | IrOpcode::kI32x4UConvertI16x8High
            | IrOpcode::kI32x4ShrU
            | IrOpcode::kI32x4MinU
            | IrOpcode::kI32x4MaxU
            | IrOpcode::kI32x4LtU
            | IrOpcode::kI32x4LeU
            | IrOpcode::kI32x4GtU
            | IrOpcode::kI32x4GeU
            | IrOpcode::kI32x4Abs
            | IrOpcode::kI32x4BitMask
            | IrOpcode::kI32x4DotI16x8S
            | IrOpcode::kI32x4DotI8x16S
            | IrOpcode::kI32x4AddPairwise
            | IrOpcode::kI32x4ExtMulLowI16x8S
            | IrOpcode::kI32x4ExtMulHighI16x8S
            | IrOpcode::kI32x4ExtMulLowI16x8U
            | IrOpcode::kI32x4ExtMulHighI16x8U
            | IrOpcode::kI32x4ExtAddPairwiseI16x8S
            | IrOpcode::kI32x4ExtAddPairwiseI16x8U
            | IrOpcode::kI32x4TruncSatF64x2SZero
            | IrOpcode::kI32x4TruncSatF64x2UZero
            | IrOpcode::kI16x8Splat
            | IrOpcode::kI16x8ExtractLaneU
            | IrOpcode::kI16x8ExtractLaneS
            | IrOpcode::kI16x8ReplaceLane
            | IrOpcode::kI16x8MoveLane
            | IrOpcode::kI16x8SConvertI8x16Low
            | IrOpcode::kI16x8SConvertI8x16High
            | IrOpcode::kI16x8Neg
            | IrOpcode::kI16x8Shl
            | IrOpcode::kI16x8ShrS
            | IrOpcode::kI16x8SConvertI32x4
            | IrOpcode::kI16x8Add
            | IrOpcode::kI16x8AddSatS
            | IrOpcode::kI16x8Sub
            | IrOpcode::kI16x8SubSatS
            | IrOpcode::kI16x8Mul
            | IrOpcode::kI16x8MinS
            | IrOpcode::kI16x8MaxS
            | IrOpcode::kI16x8Eq
            | IrOpcode::kI16x8Ne
            | IrOpcode::kI16x8LtS
            | IrOpcode::kI16x8LeS
            | IrOpcode::kI16x8GtS
            | IrOpcode::kI16x8GeS
            | IrOpcode::kI16x8UConvertI8x16Low
            | IrOpcode::kI16x8UConvertI8x16High
            | IrOpcode::kI16x8ShrU
            | IrOpcode::kI16x8UConvertI32x4
            | IrOpcode::kI16x8AddSatU
            | IrOpcode::kI16x8SubSatU
            | IrOpcode::kI16x8MinU
            | IrOpcode::kI16x8MaxU
            | IrOpcode::kI16x8LtU
            | IrOpcode::kI16x8LeU
            | IrOpcode::kI16x8GtU
            | IrOpcode::kI16x8GeU
            | IrOpcode::kI16x8RoundingAverageU
            | IrOpcode::kI16x8Q15MulRSatS
            | IrOpcode::kI16x8Abs
            | IrOpcode::kI16x8BitMask
            | IrOpcode::kI16x8ExtMulLowI8x16S
            | IrOpcode::kI16x8ExtMulHighI8x16S
            | IrOpcode::kI16x8ExtMulLowI8x16U
            | IrOpcode::kI16x8ExtMulHighI8x16U
            | IrOpcode::kI16x8ExtAddPairwiseI8x16S
            | IrOpcode::kI16x8ExtAddPairwiseI8x16U
            | IrOpcode::kI8x16Splat
            | IrOpcode::kI8x16ExtractLaneU
            | IrOpcode::kI8x16ExtractLaneS
            | IrOpcode::kI8x16ReplaceLane
            | IrOpcode::kI8x16MoveLane
            | IrOpcode::kI8x16SConvertI16x8
            | IrOpcode::kI8x16Neg
            | IrOpcode::kI8x16Shl
            | IrOpcode::kI8x16ShrS
            | IrOpcode::kI8x16Add
            | IrOpcode::kI8x16AddSatS
            | IrOpcode::kI8x16Sub
            | IrOpcode::kI8x16SubSatS
            | IrOpcode::kI8x16MinS
            | IrOpcode::kI8x16MaxS
            | IrOpcode::kI8x16Eq
            | IrOpcode::kI8x16Ne
            | IrOpcode::kI8x16LtS
            | IrOpcode::kI8x16LeS
            | IrOpcode::kI8x16GtS
            | IrOpcode::kI8x16GeS
            | IrOpcode::kI8x16UConvertI16x8
            | IrOpcode::kI8x16AddSatU
            | IrOpcode::kI8x16SubSatU
            | IrOpcode::kI8x16ShrU
            | IrOpcode::kI8x16MinU
            | IrOpcode::kI8x16MaxU
            | IrOpcode::kI8x16LtU
            | IrOpcode::kI8x16LeU
            | IrOpcode::kI8x16GtU
            | IrOpcode::kI8x16GeU
            | IrOpcode::kI8x16RoundingAverageU
            | IrOpcode::kI8x16Popcnt
            | IrOpcode::kI8x16Abs
            | IrOpcode::kI8x16BitMask
            | IrOpcode::kS128Zero
            | IrOpcode::kS128Const
            | IrOpcode::kS128Not
            | IrOpcode::kS128And
            | IrOpcode::kS128Or
            | IrOpcode::kS128Xor
            | IrOpcode::kS128Select
            | IrOpcode::kS128AndNot
            | IrOpcode::kI8x16Swizzle
            | IrOpcode::kI8x16RelaxedLaneSelect
            | IrOpcode::kI16x8RelaxedLaneSelect
            | IrOpcode::kI32x4RelaxedLaneSelect
            | IrOpcode::kI64x2RelaxedLaneSelect
            | IrOpcode::kF32x4RelaxedMin
            | IrOpcode::kF32x4RelaxedMax
            | IrOpcode::kF64x2RelaxedMin
            | IrOpcode::kF64x2RelaxedMax
            | IrOpcode::kI32x4RelaxedTruncF32x4S
            | IrOpcode::kI32x4RelaxedTruncF32x4U
            | IrOpcode::kI32x4RelaxedTruncF64x2SZero
            | IrOpcode::kI32x4RelaxedTruncF64x2UZero
            | IrOpcode::kI16x8RelaxedQ15MulRS
            | IrOpcode::kI16x8DotI8x16I7x16S
            | IrOpcode::kI32x4DotI8x16I7x16AddS
            | IrOpcode::kI8x16AddReduce
            | IrOpcode::kI16x8AddReduce
            | IrOpcode::kI32x4AddReduce
            | IrOpcode::kI64x2AddReduce
            | IrOpcode::kF32x4AddReduce
            | IrOpcode::kF64x2AddReduce
            | IrOpcode::kI8x16Shuffle
            | IrOpcode::kI8x8Shuffle
            | IrOpcode::kI8x4Shuffle
            | IrOpcode::kI8x2Shuffle
            | IrOpcode::kI8x1Shuffle
            | IrOpcode::kV128AnyTrue
            | IrOpcode::kI64x2AllTrue
            | IrOpcode::kI32x4AllTrue
            | IrOpcode::kI16x8AllTrue
            | IrOpcode::kI8x16AllTrue
            | IrOpcode::kLoadTransform
            | IrOpcode::kLoadLane
            | IrOpcode::kStoreLane
            | IrOpcode::kAssertNotNull
            | IrOpcode::kIsNull
            | IrOpcode::kIsNotNull
            | IrOpcode::kNull
            | IrOpcode::kRttCanon
            | IrOpcode::kWasmTypeCast
            | IrOpcode::kWasmTypeCastAbstract
            | IrOpcode::kWasmTypeCheck
            | IrOpcode::kWasmTypeCheckAbstract
            | IrOpcode::kWasmAnyConvertExtern
            | IrOpcode::kWasmExternConvertAny
            | IrOpcode::kWasmStructGet
            | IrOpcode::kWasmStructSet
            | IrOpcode::kWasmArrayGet
            | IrOpcode::kWasmArraySet
            | IrOpcode::kWasmArrayLength
            | IrOpcode::kWasmArrayInitializeLength
            | IrOpcode::kStringAsWtf16
            | IrOpcode::kStringPrepareForGetCodeunit => {
                // SIMD operators should not be in the graph, yet.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringVerifier {
    pub hints_: ZoneVector<*mut Node>,
    pub machine_uses_of_constants_: ZoneUnorderedMap_Node_ptr_ZoneVector_Node_ptr,
    pub data_: ZoneVector<SimplifiedLoweringVerifier_PerNodeData>,
    pub graph_: *mut TFGraph,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringVerifier_PerNodeData {
    pub type_: __Cr_optional_15d95<Type>,
    pub truncation: Truncation,
}

impl SimplifiedLoweringVerifier_PerNodeData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: __Cr_optional_15d95::<Type>::__Cr_new_nullopt_t_7c9c5(nullopt),
            truncation: Truncation::Any(kDistinguishZeros, false),
        }
    }
}

impl SimplifiedLoweringVerifier {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, graph: *mut TFGraph) {
        (*this).hints_ = ZoneVector::<*mut Node>::new(zone);
        ZoneUnorderedMap_Node_ptr_ZoneVector_Node_ptr::ctor_Zone_ptr(
            &raw mut (*this).machine_uses_of_constants_,
            zone,
            0,
        );
        (*this).data_ = ZoneVector::<SimplifiedLoweringVerifier_PerNodeData>::new(zone);
        (*this).graph_ = graph;
        (*this).zone_ = zone;
    }

    #[inline]
    pub unsafe fn RecordHint(this: *mut Self, node: *mut Node) {
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut (*this).hints_, &raw const node);
    }

    #[inline]
    pub unsafe fn inserted_hints(this: *const Self) -> *const ZoneVector<*mut Node> { &raw const (*this).hints_ }

    #[inline]
    pub unsafe fn RecordMachineUsesOfConstant(this: *mut Self, mut constant: *mut Node, uses: Node_Uses) {
        let mut it = unordered_map_Node_ptr_6cb6::find_Node_ptr_ref(
            &raw mut (*this).machine_uses_of_constants_.base,
            &raw const constant,
        );
        if __Cr_op_eq_T_T_95895::<*mut Node, ZoneVector<*mut Node>>(
            it,
            unordered_map_Node_ptr_6cb6::end(&raw mut (*this).machine_uses_of_constants_.base),
        ) {
            it = unordered_map_Node_ptr_6cb6::emplace_Node_ptr_ref_ZoneVector_Node_ptr(
                &raw mut (*this).machine_uses_of_constants_.base,
                &raw mut constant,
                &mut ZoneVector::<*mut Node>::new((*this).zone_),
            )
            .first;
        }
        vector_append_ZoneVector_Node_ptr_Uses(&raw mut (*it.op_arrow()).second, uses);
    }

    #[inline]
    pub unsafe fn machine_uses_of_constants(this: *const Self) -> *const ZoneUnorderedMap_Node_ptr_ZoneVector_Node_ptr {
        &raw const (*this).machine_uses_of_constants_
    }

    #[inline]
    pub unsafe fn GetType(this: *const Self, node: *mut Node) -> __Cr_optional_15d95<Type> {
        if NodeProperties::IsTyped(node) {
            let type_ = NodeProperties::GetType(node);
            // We do not use the static type for constants, even if we have one,
            // because those are cached in the graph and shared between machine
            // and non-machine subgraphs. The former might have assigned
            // Type::Machine() to them.
            if !IrOpcode::IsMachineConstantOpcode(Node::opcode(node)) {
                return __Cr_optional_15d95::<Type>::__Cr_new_T_389_124fd(type_);
            }
        }
        // For nodes that have not been typed before SL, we use the type that has
        // been inferred by the verifier.
        if (Node::id(node) as usize)
            < ZoneVector::<SimplifiedLoweringVerifier_PerNodeData>::size(&raw const (*this).data_)
        {
            return (*ZoneVector::<SimplifiedLoweringVerifier_PerNodeData>::op_index_const(
                &raw const (*this).data_,
                Node::id(node) as usize,
            ))
            .type_;
        }
        __Cr_optional_15d95::<Type>::__Cr_new_nullopt_t_7c9c5(nullopt)
    }

    #[inline]
    pub unsafe fn ResizeDataIfNecessary(this: *mut Self, node: *mut Node) {
        if ZoneVector::<SimplifiedLoweringVerifier_PerNodeData>::size(&raw const (*this).data_)
            <= Node::id(node) as usize
        {
            ZoneVector::<SimplifiedLoweringVerifier_PerNodeData>::internal_resize_usize_ce6cc(
                &raw mut (*this).data_,
                Node::id(node).wrapping_add(1) as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn SetType(this: *mut Self, node: *mut Node, type_: *const Type) {
        Self::ResizeDataIfNecessary(this, node);
        __Cr_optional_15d95::<Type>::__Cr_op_assign_T_444_1bbeb(
            &raw mut (*ZoneVector::<SimplifiedLoweringVerifier_PerNodeData>::op_index(
                &raw mut (*this).data_,
                Node::id(node) as usize,
            ))
            .type_,
            *type_,
        );
    }

    #[inline]
    pub unsafe fn InputType(this: *const Self, node: *mut Node, input_index: i32) -> Type {
        // TODO(nicohartmann): Check that inputs are typed, once all operators are
        // supported.
        let mut type_opt = Self::GetType(this, Node::InputAt(node, input_index));
        if type_opt.base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__Cr_optional_15d95::<Type>::__Cr_op_deref_67575(&raw mut type_opt)
        } else {
            Type::None_()
        }
    }

    #[inline]
    pub unsafe fn SetTruncation(this: *mut Self, node: *mut Node, truncation: *const Truncation) {
        Self::ResizeDataIfNecessary(this, node);
        (*ZoneVector::<SimplifiedLoweringVerifier_PerNodeData>::op_index(
            &raw mut (*this).data_,
            Node::id(node) as usize,
        ))
        .truncation = *truncation;
    }

    #[inline]
    pub unsafe fn InputTruncation(this: *const Self, node: *mut Node, input_index: i32) -> Truncation {
        if SimplifiedLoweringVerifier_InputTruncation_any_truncation_guard.begin() {
            *SimplifiedLoweringVerifier_InputTruncation_any_truncation.start() =
                Truncation::Any(kDistinguishZeros, false);
            SimplifiedLoweringVerifier_InputTruncation_any_truncation_guard.end();
        }
        let input = Node::InputAt(node, input_index);
        if (Node::id(input) as usize)
            < ZoneVector::<SimplifiedLoweringVerifier_PerNodeData>::size(&raw const (*this).data_)
        {
            return (*ZoneVector::<SimplifiedLoweringVerifier_PerNodeData>::op_index_const(
                &raw const (*this).data_,
                Node::id(input) as usize,
            ))
            .truncation;
        }
        *SimplifiedLoweringVerifier_InputTruncation_any_truncation.p()
    }
}

pub static SimplifiedLoweringVerifier_InputTruncation_any_truncation: rt::Late<Truncation> = rt::Late::zeroed();

pub static SimplifiedLoweringVerifier_InputTruncation_any_truncation_guard: rt::StaticGuard = rt::StaticGuard::new();

impl SimplifiedLoweringVerifier {
    #[inline]
    pub unsafe fn JoinTruncation_Truncation_ref(
        this: *mut Self,
        t1: *const Truncation,
        t2: *const Truncation,
        t3: *const Truncation,
    ) -> Truncation {
        Self::JoinTruncation(this, &Self::JoinTruncation(this, t1, t2), t3)
    }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { TFGraph::zone((*this).graph_) }
}
