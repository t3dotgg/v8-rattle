// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/simplified-lowering-verifier.cc, src/compiler/simplified-lowering-verifier.h

use crate::experimental::redline::fast::scope::New;
use crate::include::v8_internal::is64;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{UnorderedMapNodePtrZoneVector, eq};
use crate::lib::vector::VectorTypeAllocator;
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::compiler::common_operator::{
    BranchSemantics, SLVerifierHintParameters, branch_parameters_of, machine_types_of, sl_verifier_hint_parameters_of,
    value_input_count_of_return,
};
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::node::{Node, NodeUses};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::operator::{OpEqualTo, OpHash, Operator, op_parameter};
use crate::src::compiler::simplified_operator::{CheckMinusZeroParameters, check_minus_zero_parameters_of};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::{IdentifyZeros, Truncation, TruncationKind};
use crate::src::copies::base::container_utils::vector_append;
use crate::src::copies::base::logging::{cmp_eq_impl_branch_semantics, cmp_eq_impl_truncation, cmp_ne_impl_ir_opcode_value};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneUnorderedMapNodePtrZoneVector, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringVerifier {
    pub hints: ZoneVector<*mut Node>,
    pub machine_uses_of_constants: ZoneUnorderedMapNodePtrZoneVector,
    pub data: ZoneVector<PerNodeData>,
    pub graph: *mut TFGraph,
    pub zone: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerNodeData {
    pub type_: optional<Type>,
    pub truncation: Truncation,
}

impl PerNodeData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: optional::<Type>::from_nullopt_t(NULLOPT),
            truncation: Truncation::any(IdentifyZeros::DistinguishZeros, false),
        }
    }
}

impl SimplifiedLoweringVerifier {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, graph: *mut TFGraph) {
        (*this).hints = ZoneVector::<*mut Node>::new(zone);
        ZoneUnorderedMapNodePtrZoneVector::construct(&raw mut (*this).machine_uses_of_constants, zone, 0);
        (*this).data = ZoneVector::<PerNodeData>::new(zone);
        (*this).graph = graph;
        (*this).zone = zone;
    }

    #[inline]
    pub unsafe fn record_hint(this: *mut Self, node: *mut Node) {
        ZoneVector::<*mut Node>::push_back(&raw mut (*this).hints, &raw const node);
    }

    #[inline]
    pub unsafe fn inserted_hints(this: *const Self) -> *const ZoneVector<*mut Node> { &raw const (*this).hints }

    #[inline]
    pub unsafe fn record_machine_uses_of_constant(this: *mut Self, mut constant: *mut Node, uses: NodeUses) {
        let mut it = UnorderedMapNodePtrZoneVector::find_node(
            &raw mut (*this).machine_uses_of_constants.base,
            &raw const constant,
        );
        if eq::<*mut Node, ZoneVector<*mut Node>>(
            it,
            UnorderedMapNodePtrZoneVector::end(&raw mut (*this).machine_uses_of_constants.base),
        ) {
            it = UnorderedMapNodePtrZoneVector::emplace::<*mut *mut Node, ZoneVector<*mut Node>>(
                &raw mut (*this).machine_uses_of_constants.base,
                &raw mut constant,
                &mut ZoneVector::<*mut Node>::new((*this).zone),
            )
            .first;
        }
        vector_append(&raw mut (*it.arrow()).second, uses);
    }

    #[inline]
    pub unsafe fn machine_uses_of_constants(this: *const Self) -> *const ZoneUnorderedMapNodePtrZoneVector {
        &raw const (*this).machine_uses_of_constants
    }

    #[inline]
    pub unsafe fn get_type(this: *const Self, node: *mut Node) -> optional<Type> {
        if NodeProperties::is_typed(node) {
            let type_ = NodeProperties::get_type(node);
            // We do not use the static type for constants, even if we have one,
            // because those are cached in the graph and shared between machine
            // and non-machine subgraphs. The former might have assigned
            // Type::machine() to them.
            if !IrOpcode::is_machine_constant_opcode(Node::opcode(node)) {
                return optional::from_v(type_);
            }
        }
        // For nodes that have not been typed before SL, we use the type that has
        // been inferred by the verifier.
        if (Node::id(node) as usize) < ZoneVector::<PerNodeData>::size(&raw const (*this).data) {
            return (*ZoneVector::<PerNodeData>::index_const(&raw const (*this).data, Node::id(node) as usize)).type_;
        }
        optional::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn resize_data_if_necessary(this: *mut Self, node: *mut Node) {
        if ZoneVector::<PerNodeData>::size(&raw const (*this).data) <= Node::id(node) as usize {
            ZoneVector::<PerNodeData>::resize_usize_3(&raw mut (*this).data, Node::id(node).wrapping_add(1) as usize);
        }
    }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, node: *mut Node, type_: *const Type) {
        Self::resize_data_if_necessary(this, node);
        optional::<Type>::assign_v(
            &raw mut (*ZoneVector::<PerNodeData>::index(&raw mut (*this).data, Node::id(node) as usize)).type_,
            *type_,
        );
    }

    #[inline]
    pub unsafe fn input_type(this: *const Self, node: *mut Node, input_index: i32) -> Type {
        // TODO(nicohartmann): Check that inputs are typed, once all operators are
        // supported.
        let mut type_opt = Self::get_type(this, Node::input_at(node, input_index));
        if type_opt.base.base.base.base.base.has_value() {
            *optional::<Type>::deref_mut(&raw mut type_opt)
        } else {
            Type::none()
        }
    }

    #[inline]
    pub unsafe fn set_truncation(this: *mut Self, node: *mut Node, truncation: *const Truncation) {
        Self::resize_data_if_necessary(this, node);
        (*ZoneVector::<PerNodeData>::index(&raw mut (*this).data, Node::id(node) as usize)).truncation = *truncation;
    }

    #[inline]
    pub unsafe fn input_truncation(this: *const Self, node: *mut Node, input_index: i32) -> Truncation {
        if ANY_TRUNCATION_GUARD.begin() {
            *ANY_TRUNCATION.start() = Truncation::any(IdentifyZeros::DistinguishZeros, false);
            ANY_TRUNCATION_GUARD.end();
        }
        let input = Node::input_at(node, input_index);
        if (Node::id(input) as usize) < ZoneVector::<PerNodeData>::size(&raw const (*this).data) {
            return (*ZoneVector::<PerNodeData>::index_const(&raw const (*this).data, Node::id(input) as usize))
                .truncation;
        }
        *ANY_TRUNCATION.p()
    }
}

pub static ANY_TRUNCATION: rt::Late<Truncation> = rt::Late::zeroed();

pub static ANY_TRUNCATION_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SimplifiedLoweringVerifier {
    #[inline]
    pub unsafe fn join_truncation_with_t3(
        this: *mut Self,
        t1: *const Truncation,
        t2: *const Truncation,
        t3: *const Truncation,
    ) -> Truncation {
        Self::join_truncation(this, &Self::join_truncation(this, t1, t2), t3)
    }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { TFGraph::zone((*this).graph) }
}

impl New for PerNodeData {
    #[inline(always)]
    unsafe fn new() -> Self { PerNodeData::new() }
}

pub unsafe fn is_non_truncating_machine_type_for(
    mt: *const MachineType,
    type_: *const Type,
    graph_zone: *mut Zone,
) -> bool {
    if (*type_).is_none() {
        return true;
    }
    // TODO(nicohartmann@): Add more cases here.
    if Type::is(type_, Type::bigint()) {
        if matches!((*mt).representation(), MachineRepresentation::Word64) {
            return Type::is(type_, Type::signed_bigint64()) || Type::is(type_, Type::unsigned_bigint64());
        }
        return matches!((*mt).representation(), MachineRepresentation::TaggedPointer)
            || matches!((*mt).representation(), MachineRepresentation::Tagged);
    }
    match (*mt).representation() {
        MachineRepresentation::Bit => {
            check!(
                matches!((*mt).semantic(), MachineSemantic::Bool) || matches!((*mt).semantic(), MachineSemantic::Any),
                c"mt.semantic() == MachineSemantic::kBool || mt.semantic() == MachineSemantic::kAny"
            );
            Type::is(type_, Type::boolean()) || Type::is(type_, Type::range_f64(0.0, 1.0, graph_zone))
        }
        _ => true,
    }
}

impl SimplifiedLoweringVerifier {
    pub unsafe fn check_type(this: *mut Self, node: *mut Node, type_: *const Type) {
        check!(NodeProperties::is_typed(node), c"NodeProperties::IsTyped(node)");
        let node_type = NodeProperties::get_type(node);
        if !Type::is(type_, node_type) {
            rt::object!(type_str = basic_ostringstream::construct());
            Type::print_to(type_, type_str as *mut basic_ostream);
            rt::object!(node_type_str = basic_ostringstream::construct());
            Type::print_to(&raw const node_type, node_type_str as *mut basic_ostream);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                v8_fatal(c"SimplifiedLoweringVerifierError: verified type %s of node #%d:%s does not match with type %s assigned during lowering".as_ptr(), rt::va!(<basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), type_str);
                    t.live()
                }), Node::id(node), Operator::mnemonic(Node::op(node)), <basic_string<i8>>::c_str({
                    basic_ostringstream::str(t_2.p(), node_type_str);
                    t_2.live()
                })))
            }
        }
    }

    pub unsafe fn check_and_set(this: *mut Self, node: *mut Node, type_: *const Type, trunc: *const Truncation) {
        if NodeProperties::is_typed(node) {
            Self::check_type(this, node, type_);
        } else {
            // We store the type inferred by the verification pass. We do not update
            // the node's type directly, because following phases might encounter
            // unsound types as long as the verification is not complete.
            Self::set_type(this, node, type_);
        }
        Self::set_truncation(this, node, &Self::generalize_truncation(this, trunc, type_));
    }

    pub unsafe fn report_invalid_type_combination(this: *mut Self, node: *mut Node, types: *const VectorTypeAllocator) {
        rt::object!(types_str = basic_ostringstream::construct());
        let mut i: usize = 0;
        while i < VectorTypeAllocator::size(types) {
            if i != 0 {
                print_str(types_str as *mut basic_ostream, c", ".as_ptr());
            }
            Type::print_to(VectorTypeAllocator::index_const(types, i), types_str as *mut basic_ostream);
            i += 1;
        }
        rt::object!(graph_str = basic_ostringstream::construct());
        Node::print_with_os(node, graph_str as *mut basic_ostream, 2);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            v8_fatal(c"SimplifiedLoweringVerifierError: invalid combination of input types %s  for node #%d:%s.\n\nGraph is: %s".as_ptr(), rt::va!(<basic_string<i8>>::c_str({
                basic_ostringstream::str(t.p(), types_str);
                t.live()
            }), Node::id(node), Operator::mnemonic(Node::op(node)), <basic_string<i8>>::c_str({
                basic_ostringstream::str(t_2.p(), graph_str);
                t_2.live()
            })))
        }
    }
}

pub unsafe fn is_modulo_truncation(truncation: *const Truncation) -> bool {
    (*truncation).is_used_as_word32()
        || (is64() && (*truncation).is_used_as_word64())
        || Truncation::is_less_general_than(&Truncation::any(IdentifyZeros::DistinguishZeros, false), *truncation)
}

impl SimplifiedLoweringVerifier {
    /// Generalize to a less strict truncation in the context of a given type. For
    /// example, a Truncation::kWord32[IdentifyZeros] does not have any effect on
    /// a type Range(0, 100), because all equivalence classes are singleton, for
    /// the values of the given type. We can use Truncation::Any[DistinguishZeros]
    /// instead to avoid a combinatorial explosion of occurring type-truncation-
    /// pairs.
    pub unsafe fn generalize_truncation(
        this: *const Self,
        truncation: *const Truncation,
        type_: *const Type,
    ) -> Truncation {
        let mut identify_zeros = (*truncation).identify_zeros();
        if !Type::maybe(type_, Type::minus_zero()) {
            identify_zeros = IdentifyZeros::DistinguishZeros;
        }
        match (*truncation).kind() {
            TruncationKind::Any => Truncation::any(identify_zeros, false),
            TruncationKind::Bool => {
                if Type::is(type_, Type::boolean()) {
                    return Truncation::any(IdentifyZeros::DistinguishZeros, false);
                }
                Truncation::new(TruncationKind::Bool, identify_zeros, false)
            }
            TruncationKind::Word32 => {
                if Type::is(type_, Type::signed32_or_minus_zero()) || Type::is(type_, Type::unsigned32_or_minus_zero())
                {
                    return Truncation::any(identify_zeros, false);
                }
                Truncation::new(TruncationKind::Word32, identify_zeros, false)
            }
            TruncationKind::Word64 => {
                if Type::is(type_, Type::bigint()) {
                    if Type::is(type_, Type::signed_bigint64()) || Type::is(type_, Type::unsigned_bigint64()) {
                        return Truncation::any(IdentifyZeros::DistinguishZeros, false);
                    }
                } else if Type::is(type_, (*TypeCache::get()).safe_integer_or_minus_zero) {
                    return Truncation::any(identify_zeros, false);
                }
                Truncation::new(TruncationKind::Word64, identify_zeros, false)
            }
            _ => {
                // TODO(nicohartmann): Support remaining truncations.
                unreachable!()
            }
        }
    }

    pub unsafe fn join_truncation(this: *mut Self, t1: *const Truncation, t2: *const Truncation) -> Truncation {
        let mut kind = TruncationKind::None;
        if Truncation::less_general((*t1).kind(), (*t2).kind()) {
            kind = (*t1).kind();
        } else {
            check!(
                Truncation::less_general((*t2).kind(), (*t1).kind()),
                c"Truncation::LessGeneral(t2.kind(), t1.kind())"
            );
            kind = (*t2).kind();
        }
        let identify_zeros: IdentifyZeros =
            if Truncation::less_general_identify_zeros((*t1).identify_zeros(), (*t2).identify_zeros()) {
                (*t1).identify_zeros()
            } else {
                (*t2).identify_zeros()
            };
        Truncation::new(kind, identify_zeros, false)
    }

    pub unsafe fn visit_node(this: *mut Self, node: *mut Node, op_typer: *mut OperationTyper) {
        match Node::opcode(node) {
            IrOpcodeValue::Start
            | IrOpcodeValue::IfTrue
            | IrOpcodeValue::IfFalse
            | IrOpcodeValue::Merge
            | IrOpcodeValue::End
            | IrOpcodeValue::EffectPhi
            | IrOpcodeValue::Checkpoint
            | IrOpcodeValue::FrameState
            | IrOpcodeValue::JSStackCheck => {}
            IrOpcodeValue::Int32Constant => {
                // NOTE: Constants require special handling as they are shared between
                // machine graphs and non-machine graphs lowered during SL. The former
                // might have assigned Type::machine() to the constant, but to be able
                // to provide a different type for uses of constants that don't come
                // from machine graphs, the machine-uses of Int32Constants have been
                // put behind additional SLVerifierHints to provide the required
                // Type::machine() to them, such that we can treat constants here as
                // having JS types to satisfy their non-machine uses.
                let value = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node));
                let type_ = Type::constant(value as f64, Self::graph_zone(this));
                Self::set_type(this, node, &raw const type_);
                Self::set_truncation(
                    this,
                    node,
                    &Self::generalize_truncation(this, &Truncation::word32(), &raw const type_),
                );
            }
            IrOpcodeValue::Int64Constant | IrOpcodeValue::Float64Constant => {
                // Constants might be untyped, because they are cached in the graph and
                // used in different contexts such that no single type can be assigned.
                // Their type is provided by an introduced type_guard where necessary.
            }
            IrOpcodeValue::HeapConstant => {}
            IrOpcodeValue::CheckedFloat64ToInt32 => {
                let mut input_type = Self::input_type(this, node, 0);
                let p = check_minus_zero_parameters_of(Node::op(node));
                if matches!(CheckMinusZeroParameters::mode(p), CheckForMinusZeroMode::CheckForMinusZero) {
                    // Remove -0 from input_type.
                    input_type = Type::intersect(input_type, Type::signed32(), Self::graph_zone(this));
                } else {
                    input_type = Type::intersect(input_type, Type::signed32_or_minus_zero(), Self::graph_zone(this));
                }
                Self::check_and_set(this, node, &raw const input_type, &Truncation::word32());
            }
            IrOpcodeValue::CheckedTaggedToTaggedSigned => {
                let mut input_type = Self::input_type(this, node, 0);
                let mut output_type = Type::intersect(input_type, Type::signed_small(), Self::graph_zone(this));
                let output_trunc = Self::input_truncation(this, node, 0);
                Self::check_and_set(this, node, &raw const output_type, &raw const output_trunc);
            }
            IrOpcodeValue::CheckedTaggedToTaggedPointer => {
                Self::check_and_set(
                    this,
                    node,
                    &Self::input_type(this, node, 0),
                    &Self::input_truncation(this, node, 0),
                );
            }
            IrOpcodeValue::TruncateTaggedToBit => {
                let mut input_type = Self::input_type(this, node, 0);
                let mut input_trunc = Self::input_truncation(this, node, 0);
                // Cannot have other truncation here, because identified values lead to
                // different results when converted to bit.
                check!(
                    input_trunc.eq(Truncation::bool())
                        || input_trunc.eq(Truncation::any(IdentifyZeros::DistinguishZeros, false)),
                    c"input_trunc == Truncation::Bool() || input_trunc == Truncation::Any()"
                );
                let mut output_type = OperationTyper::to_boolean(op_typer, input_type);
                Self::check_and_set(this, node, &raw const output_type, &Truncation::bool());
            }
            IrOpcodeValue::Int32Add => {
                let mut left_type = Self::input_type(this, node, 0);
                let mut right_type = Self::input_type(this, node, 1);
                let mut output_type = Type::new();
                if left_type.is_none() && right_type.is_none() {
                    output_type = Type::none();
                } else if Type::is(&raw const left_type, Type::machine())
                    && Type::is(&raw const right_type, Type::machine())
                {
                    output_type = Type::machine();
                } else if Type::is(&raw const left_type, Type::number_or_oddball())
                    && Type::is(&raw const right_type, Type::number_or_oddball())
                {
                    left_type = OperationTyper::to_number(op_typer, left_type);
                    right_type = OperationTyper::to_number(op_typer, right_type);
                    output_type = OperationTyper::number_add(op_typer, left_type, right_type);
                } else {
                    {
                        let mut t = rt::room!([Type; 2]);
                        rt::temp!(t_2, VectorTypeAllocator);
                        VectorTypeAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<Type> {
                                __begin: {
                                    t = [left_type, right_type];
                                    &raw const t
                                } as *const Type,
                                __size: 2,
                            },
                        );
                        Self::report_invalid_type_combination(this, node, t_2.live());
                    }
                }
                let output_trunc = Self::join_truncation_with_t3(
                    this,
                    &Self::input_truncation(this, node, 0),
                    &Self::input_truncation(this, node, 1),
                    &Truncation::word32(),
                );
                check!(is_modulo_truncation(&raw const output_trunc), c"IsModuloTruncation(output_trunc)");
                Self::check_and_set(this, node, &raw const output_type, &raw const output_trunc);
            }
            IrOpcodeValue::Int32Sub => {
                let mut left_type = Self::input_type(this, node, 0);
                let mut right_type = Self::input_type(this, node, 1);
                let mut output_type = Type::new();
                if left_type.is_none() && right_type.is_none() {
                    output_type = Type::none();
                } else if Type::is(&raw const left_type, Type::machine())
                    && Type::is(&raw const right_type, Type::machine())
                {
                    output_type = Type::machine();
                } else if Type::is(&raw const left_type, Type::number_or_oddball())
                    && Type::is(&raw const right_type, Type::number_or_oddball())
                {
                    left_type = OperationTyper::to_number(op_typer, left_type);
                    right_type = OperationTyper::to_number(op_typer, right_type);
                    output_type = OperationTyper::number_subtract(op_typer, left_type, right_type);
                } else {
                    {
                        let mut t = rt::room!([Type; 2]);
                        rt::temp!(t_2, VectorTypeAllocator);
                        VectorTypeAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<Type> {
                                __begin: {
                                    t = [left_type, right_type];
                                    &raw const t
                                } as *const Type,
                                __size: 2,
                            },
                        );
                        Self::report_invalid_type_combination(this, node, t_2.live());
                    }
                }
                let output_trunc = Self::join_truncation_with_t3(
                    this,
                    &Self::input_truncation(this, node, 0),
                    &Self::input_truncation(this, node, 1),
                    &Truncation::word32(),
                );
                check!(is_modulo_truncation(&raw const output_trunc), c"IsModuloTruncation(output_trunc)");
                Self::check_and_set(this, node, &raw const output_type, &raw const output_trunc);
            }
            IrOpcodeValue::ChangeInt31ToTaggedSigned
            | IrOpcodeValue::ChangeInt32ToTagged
            | IrOpcodeValue::ChangeFloat32ToFloat64
            | IrOpcodeValue::ChangeInt32ToInt64
            | IrOpcodeValue::ChangeUint32ToUint64
            | IrOpcodeValue::ChangeUint64ToTagged => {
                // These change operators do not truncate any values and can simply
                // forward input type and truncation.
                Self::check_and_set(
                    this,
                    node,
                    &Self::input_type(this, node, 0),
                    &Self::input_truncation(this, node, 0),
                );
            }
            IrOpcodeValue::ChangeFloat64ToInt64 | IrOpcodeValue::TruncateFloat64ToInt64 => {
                let output_trunc =
                    Self::join_truncation(this, &Self::input_truncation(this, node, 0), &Truncation::word64());
                Self::check_and_set(this, node, &Self::input_type(this, node, 0), &raw const output_trunc);
            }
            IrOpcodeValue::Int64Add => {
                let mut left_type = Self::input_type(this, node, 0);
                let mut right_type = Self::input_type(this, node, 1);
                let mut output_type = Type::new();
                if left_type.is_none() && right_type.is_none() {
                    // None x None -> None
                    output_type = Type::none();
                } else if Type::is(&raw const left_type, Type::machine())
                    && Type::is(&raw const right_type, Type::machine())
                {
                    // Machine x Machine -> Machine
                    output_type = Type::machine();
                } else if Type::is(&raw const left_type, Type::bigint())
                    && Type::is(&raw const right_type, Type::bigint())
                {
                    // BigInt x BigInt -> BigInt
                    output_type = OperationTyper::bigint_add(op_typer, left_type, right_type);
                } else if Type::is(&raw const left_type, Type::number_or_oddball())
                    && Type::is(&raw const right_type, Type::number_or_oddball())
                {
                    // Number x Number -> Number
                    left_type = OperationTyper::to_number(op_typer, left_type);
                    right_type = OperationTyper::to_number(op_typer, right_type);
                    output_type = OperationTyper::number_add(op_typer, left_type, right_type);
                } else {
                    // Invalid type combination.
                    {
                        let mut t = rt::room!([Type; 2]);
                        rt::temp!(t_2, VectorTypeAllocator);
                        VectorTypeAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<Type> {
                                __begin: {
                                    t = [left_type, right_type];
                                    &raw const t
                                } as *const Type,
                                __size: 2,
                            },
                        );
                        Self::report_invalid_type_combination(this, node, t_2.live());
                    }
                }
                let output_trunc = Self::join_truncation_with_t3(
                    this,
                    &Self::input_truncation(this, node, 0),
                    &Self::input_truncation(this, node, 1),
                    &Truncation::word64(),
                );
                check!(is_modulo_truncation(&raw const output_trunc), c"IsModuloTruncation(output_trunc)");
                Self::check_and_set(this, node, &raw const output_type, &raw const output_trunc);
            }
            IrOpcodeValue::Int64Sub => {
                let mut left_type = Self::input_type(this, node, 0);
                let mut right_type = Self::input_type(this, node, 1);
                let mut output_type = Type::new();
                if left_type.is_none() && right_type.is_none() {
                    // None x None -> None
                    output_type = Type::none();
                } else if Type::is(&raw const left_type, Type::machine())
                    && Type::is(&raw const right_type, Type::machine())
                {
                    // Machine x Machine -> Machine
                    output_type = Type::machine();
                } else if Type::is(&raw const left_type, Type::bigint())
                    && Type::is(&raw const right_type, Type::bigint())
                {
                    // BigInt x BigInt -> BigInt
                    output_type = OperationTyper::bigint_subtract(op_typer, left_type, right_type);
                } else if Type::is(&raw const left_type, Type::number_or_oddball())
                    && Type::is(&raw const right_type, Type::number_or_oddball())
                {
                    // Number x Number -> Number
                    left_type = OperationTyper::to_number(op_typer, left_type);
                    right_type = OperationTyper::to_number(op_typer, right_type);
                    output_type = OperationTyper::number_subtract(op_typer, left_type, right_type);
                } else {
                    // Invalid type combination.
                    {
                        let mut t = rt::room!([Type; 2]);
                        rt::temp!(t_2, VectorTypeAllocator);
                        VectorTypeAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<Type> {
                                __begin: {
                                    t = [left_type, right_type];
                                    &raw const t
                                } as *const Type,
                                __size: 2,
                            },
                        );
                        Self::report_invalid_type_combination(this, node, t_2.live());
                    }
                }
                let output_trunc = Self::join_truncation_with_t3(
                    this,
                    &Self::input_truncation(this, node, 0),
                    &Self::input_truncation(this, node, 1),
                    &Truncation::word64(),
                );
                check!(is_modulo_truncation(&raw const output_trunc), c"IsModuloTruncation(output_trunc)");
                Self::check_and_set(this, node, &raw const output_type, &raw const output_trunc);
            }
            IrOpcodeValue::DeadValue => {
                for i in 0..Operator::value_input_count(Node::op(node)) {
                    let input = NodeProperties::get_value_input(node, i);
                    check!(
                        !IrOpcode::is_constant_opcode(Node::opcode(input)),
                        c"!IrOpcode::IsConstantOpcode(input->opcode())"
                    );
                    check!(
                        !IrOpcode::is_machine_constant_opcode(Node::opcode(input)),
                        c"!IrOpcode::IsMachineConstantOpcode(input->opcode())"
                    );
                    let _cmp = cmp_ne_impl_ir_opcode_value(Node::opcode(input), IrOpcodeValue::Plug);
                    rt::check!(_cmp, v8_fatal, c"input->opcode() != IrOpcode::kPlug");
                    check!(Self::input_type(this, node, i).is_none(), c"InputType(node, i).IsNone()");
                }
                Self::check_and_set(
                    this,
                    node,
                    &Type::none(),
                    &Truncation::any(IdentifyZeros::DistinguishZeros, false),
                );
            }
            IrOpcodeValue::TypeGuard => {
                let mut output_type =
                    OperationTyper::type_type_guard(op_typer, Node::op(node), Self::input_type(this, node, 0));
                // type_guard has no effect on trunction, but the restricted type may help
                // generalize it.
                Self::check_and_set(this, node, &raw const output_type, &Self::input_truncation(this, node, 0));
            }
            IrOpcodeValue::TruncateBigIntToWord64 => {
                let mut input_type = Self::input_type(this, node, 0);
                check!(Type::is(&raw const input_type, Type::bigint()), c"input_type.Is(Type::BigInt())");
                check!(
                    Truncation::is_less_general_than(&Truncation::word64(), Self::input_truncation(this, node, 0)),
                    c"Truncation::Word64().IsLessGeneralThan(InputTruncation(node, 0))"
                );
                Self::check_and_set(this, node, &raw const input_type, &Truncation::word64());
            }
            IrOpcodeValue::ChangeTaggedSignedToInt64 => {
                let mut input_type = Self::input_type(this, node, 0);
                check!(Type::is(&raw const input_type, Type::number()), c"input_type.Is(Type::Number())");
                let output_trunc =
                    Self::join_truncation(this, &Self::input_truncation(this, node, 0), &Truncation::word64());
                Self::check_and_set(this, node, &raw const input_type, &raw const output_trunc);
            }
            IrOpcodeValue::CheckBigInt => {
                let mut input_type = Self::input_type(this, node, 0);
                input_type = Type::intersect(input_type, Type::bigint(), Self::graph_zone(this));
                Self::check_and_set(this, node, &raw const input_type, &Self::input_truncation(this, node, 0));
            }
            IrOpcodeValue::CheckedBigIntToBigInt64 => {
                let mut input_type = Self::input_type(this, node, 0);
                check!(Type::is(&raw const input_type, Type::bigint()), c"input_type.Is(Type::BigInt())");
                input_type = Type::intersect(input_type, Type::signed_bigint64(), Self::graph_zone(this));
                Self::check_and_set(this, node, &raw const input_type, &Self::input_truncation(this, node, 0));
            }
            IrOpcodeValue::Return => {
                let return_value_count = value_input_count_of_return(Node::op(node));
                for i in 0..return_value_count {
                    let mut input_type = Self::input_type(this, node, 1 + i);
                    let mut input_trunc = Self::input_truncation(this, node, 1 + i);
                    input_trunc = Self::generalize_truncation(this, &raw const input_trunc, &raw const input_type);
                    // No values must be lost due to truncation.
                    let _cmp =
                        cmp_eq_impl_truncation(input_trunc, Truncation::any(IdentifyZeros::DistinguishZeros, false));
                    rt::check!(_cmp, v8_fatal, c"input_trunc == Truncation::Any()");
                }
            }
            IrOpcodeValue::SLVerifierHint => {
                let mut output_type = Self::input_type(this, node, 0);
                let output_trunc = Self::input_truncation(this, node, 0);
                let p = sl_verifier_hint_parameters_of(Node::op(node));
                let semantics = SLVerifierHintParameters::semantics(p);
                if !semantics.is_null() {
                    match Operator::opcode(semantics) {
                        356 /* kPlainPrimitiveToNumber */ => {
                            output_type = OperationTyper::to_number(op_typer, output_type);
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                }
                if (*SLVerifierHintParameters::override_output_type(p)).to_bool() {
                    output_type = *optional::<Type>::deref(SLVerifierHintParameters::override_output_type(p));
                }
                Self::set_type(this, node, &raw const output_type);
                Self::set_truncation(
                    this,
                    node,
                    &Self::generalize_truncation(this, &raw const output_trunc, &raw const output_type),
                );
            }
            IrOpcodeValue::Branch => {
                let _cmp = cmp_eq_impl_branch_semantics(
                    (*branch_parameters_of(Node::op(node))).semantics(),
                    BranchSemantics::Machine,
                );
                rt::check!(_cmp, v8_fatal, c"BranchParametersOf(node->op()).semantics() == BranchSemantics::kMachine");
                let mut input_type = Self::input_type(this, node, 0);
                check!(
                    Type::is(&raw const input_type, Type::boolean())
                        || Type::is(&raw const input_type, Type::machine()),
                    c"input_type.Is(Type::Boolean()) || input_type.Is(Type::Machine())"
                );
            }
            IrOpcodeValue::TypedStateValues => {
                let machine_types = machine_types_of(Node::op(node));
                let mut i: i32 = 0;
                while i < ZoneVector::<MachineType>::size(machine_types) as i32 {
                    // Inputs must not be truncated.
                    let _cmp = cmp_eq_impl_truncation(
                        Self::input_truncation(this, node, i),
                        Truncation::any(IdentifyZeros::DistinguishZeros, false),
                    );
                    rt::check!(_cmp, v8_fatal, c"InputTruncation(node, i) == Truncation::Any()");
                    check!(
                        is_non_truncating_machine_type_for(
                            ZoneVector::<MachineType>::at_const(machine_types, i as usize),
                            &Self::input_type(this, node, i),
                            Self::graph_zone(this)
                        ),
                        c"IsNonTruncatingMachineTypeFor(machine_types->at(i), InputType(node, i), graph_zone())"
                    );
                    i += 1;
                }
            }
            IrOpcodeValue::Parameter => {
                check!(NodeProperties::is_typed(node), c"NodeProperties::IsTyped(node)");
                Self::set_truncation(this, node, &Truncation::any(IdentifyZeros::DistinguishZeros, false));
            }
            IrOpcodeValue::EnterMachineGraph | IrOpcodeValue::ExitMachineGraph => {
                // Eliminated during lowering.
                unreachable!();
            }
            // Control operators
            // Constant operators
            // Inner operators
            // Simplified change operators
            // Simplified checked operators
            // Simplified unary bigint operators
            // Binary 32bit machine operators
            // Binary 64bit machine operators
            IrOpcodeValue::Loop
            | IrOpcodeValue::Switch
            | IrOpcodeValue::IfSuccess
            | IrOpcodeValue::IfException
            | IrOpcodeValue::IfValue
            | IrOpcodeValue::IfDefault
            | IrOpcodeValue::Deoptimize
            | IrOpcodeValue::DeoptimizeIf
            | IrOpcodeValue::DeoptimizeUnless
            | IrOpcodeValue::TrapIf
            | IrOpcodeValue::TrapUnless
            | IrOpcodeValue::Assert
            | IrOpcodeValue::TailCall
            | IrOpcodeValue::Terminate
            | IrOpcodeValue::Throw
            | IrOpcodeValue::TraceInstruction
            | IrOpcodeValue::TaggedIndexConstant
            | IrOpcodeValue::Float32Constant
            | IrOpcodeValue::ExternalConstant
            | IrOpcodeValue::NumberConstant
            | IrOpcodeValue::PointerConstant
            | IrOpcodeValue::CompressedHeapConstant
            | IrOpcodeValue::TrustedHeapConstant
            | IrOpcodeValue::RelocatableInt32Constant
            | IrOpcodeValue::RelocatableInt64Constant
            | IrOpcodeValue::Select
            | IrOpcodeValue::Phi
            | IrOpcodeValue::InductionVariablePhi
            | IrOpcodeValue::BeginRegion
            | IrOpcodeValue::FinishRegion
            | IrOpcodeValue::StateValues
            | IrOpcodeValue::ArgumentsElementsState
            | IrOpcodeValue::ArgumentsLengthState
            | IrOpcodeValue::ObjectState
            | IrOpcodeValue::ObjectId
            | IrOpcodeValue::TypedObjectState
            | IrOpcodeValue::Call
            | IrOpcodeValue::OsrValue
            | IrOpcodeValue::LoopExit
            | IrOpcodeValue::LoopExitValue
            | IrOpcodeValue::LoopExitEffect
            | IrOpcodeValue::Projection
            | IrOpcodeValue::Retain
            | IrOpcodeValue::MapGuard
            | IrOpcodeValue::Unreachable
            | IrOpcodeValue::Dead
            | IrOpcodeValue::Plug
            | IrOpcodeValue::MajorGCForCompilerTesting
            | IrOpcodeValue::LoadTrustedPointer
            | IrOpcodeValue::StaticAssert
            | IrOpcodeValue::ChangeTaggedSignedToInt32
            | IrOpcodeValue::ChangeTaggedToInt32
            | IrOpcodeValue::ChangeTaggedToInt64
            | IrOpcodeValue::ChangeTaggedToUint32
            | IrOpcodeValue::ChangeTaggedToFloat64
            | IrOpcodeValue::ChangeTaggedToTaggedSigned
            | IrOpcodeValue::ChangeTaggedToTaggedPointer
            | IrOpcodeValue::ChangeSmiOrHoleToFloat64
            | IrOpcodeValue::ChangeNumberOrHoleToFloat64
            | IrOpcodeValue::ChangeInt64ToTagged
            | IrOpcodeValue::ChangeUint32ToTagged
            | IrOpcodeValue::ChangeFloat64ToTagged
            | IrOpcodeValue::ChangeFloat64ToTaggedPointer
            | IrOpcodeValue::ChangeFloat64OrUndefinedToTagged
            | IrOpcodeValue::ChangeTaggedToBit
            | IrOpcodeValue::ChangeBitToTagged
            | IrOpcodeValue::ChangeInt64ToBigInt
            | IrOpcodeValue::ChangeUint64ToBigInt
            | IrOpcodeValue::TruncateNumberOrOddballToWord32
            | IrOpcodeValue::TruncateSmiOrHoleToWord32
            | IrOpcodeValue::TruncateNumberOrOddballOrHoleToWord32
            | IrOpcodeValue::TruncateTaggedToFloat64
            | IrOpcodeValue::TruncateTaggedToFloat64PreserveUndefined
            | IrOpcodeValue::TruncateTaggedPointerToBit
            | IrOpcodeValue::CheckedInt32Add
            | IrOpcodeValue::CheckedInt32Sub
            | IrOpcodeValue::CheckedInt32Div
            | IrOpcodeValue::CheckedInt32Mod
            | IrOpcodeValue::CheckedUint32Div
            | IrOpcodeValue::CheckedUint32Mod
            | IrOpcodeValue::CheckedInt32Mul
            | IrOpcodeValue::CheckedAdditiveSafeIntegerAdd
            | IrOpcodeValue::CheckedAdditiveSafeIntegerSub
            | IrOpcodeValue::CheckedInt64Add
            | IrOpcodeValue::CheckedInt64Sub
            | IrOpcodeValue::CheckedInt64Mul
            | IrOpcodeValue::CheckedInt64Div
            | IrOpcodeValue::CheckedInt64Mod
            | IrOpcodeValue::CheckedInt32ToTaggedSigned
            | IrOpcodeValue::CheckedInt64ToInt32
            | IrOpcodeValue::CheckedInt64ToAdditiveSafeInteger
            | IrOpcodeValue::CheckedInt64ToTaggedSigned
            | IrOpcodeValue::CheckedUint32Bounds
            | IrOpcodeValue::CheckedUint32ToInt32
            | IrOpcodeValue::CheckedUint32ToTaggedSigned
            | IrOpcodeValue::CheckedUint64Bounds
            | IrOpcodeValue::CheckedUint64ToInt32
            | IrOpcodeValue::CheckedUint64ToInt64
            | IrOpcodeValue::CheckedUint64ToTaggedSigned
            | IrOpcodeValue::CheckedFloat64ToAdditiveSafeInteger
            | IrOpcodeValue::CheckedFloat64ToInt64
            | IrOpcodeValue::CheckedInt32ToUint64
            | IrOpcodeValue::CheckedInt64ToUint64
            | IrOpcodeValue::CheckedFloat64ToUint64
            | IrOpcodeValue::CheckedTaggedSignedToInt32
            | IrOpcodeValue::CheckedTaggedToInt32
            | IrOpcodeValue::CheckedTaggedToArrayIndex
            | IrOpcodeValue::CheckedTruncateTaggedToWord32
            | IrOpcodeValue::CheckedTaggedToFloat64
            | IrOpcodeValue::CheckedTaggedToAdditiveSafeInteger
            | IrOpcodeValue::CheckedTaggedToInt64
            | IrOpcodeValue::CheckedTaggedToUint64
            | IrOpcodeValue::NumberEqual
            | IrOpcodeValue::NumberLessThan
            | IrOpcodeValue::NumberLessThanOrEqual
            | IrOpcodeValue::SpeculativeNumberEqual
            | IrOpcodeValue::SpeculativeNumberLessThan
            | IrOpcodeValue::SpeculativeNumberLessThanOrEqual
            | IrOpcodeValue::ReferenceEqual
            | IrOpcodeValue::SameValue
            | IrOpcodeValue::SameValueNumbersOnly
            | IrOpcodeValue::NumberSameValue
            | IrOpcodeValue::StringEqual
            | IrOpcodeValue::StringLessThan
            | IrOpcodeValue::StringLessThanOrEqual
            | IrOpcodeValue::StringOrOddballStrictEqual
            | IrOpcodeValue::BigIntEqual
            | IrOpcodeValue::BigIntLessThan
            | IrOpcodeValue::BigIntLessThanOrEqual
            | IrOpcodeValue::SpeculativeBigIntEqual
            | IrOpcodeValue::SpeculativeBigIntLessThan
            | IrOpcodeValue::SpeculativeBigIntLessThanOrEqual
            | IrOpcodeValue::NumberAdd
            | IrOpcodeValue::NumberSubtract
            | IrOpcodeValue::NumberMultiply
            | IrOpcodeValue::NumberDivide
            | IrOpcodeValue::NumberModulus
            | IrOpcodeValue::NumberBitwiseOr
            | IrOpcodeValue::NumberBitwiseXor
            | IrOpcodeValue::NumberBitwiseAnd
            | IrOpcodeValue::NumberShiftLeft
            | IrOpcodeValue::NumberShiftRight
            | IrOpcodeValue::NumberShiftRightLogical
            | IrOpcodeValue::NumberAtan2
            | IrOpcodeValue::NumberImul
            | IrOpcodeValue::NumberMax
            | IrOpcodeValue::NumberMin
            | IrOpcodeValue::NumberPow
            | IrOpcodeValue::BigIntAdd
            | IrOpcodeValue::BigIntSubtract
            | IrOpcodeValue::BigIntMultiply
            | IrOpcodeValue::BigIntDivide
            | IrOpcodeValue::BigIntModulus
            | IrOpcodeValue::BigIntBitwiseAnd
            | IrOpcodeValue::BigIntBitwiseOr
            | IrOpcodeValue::BigIntBitwiseXor
            | IrOpcodeValue::BigIntShiftLeft
            | IrOpcodeValue::BigIntShiftRight
            | IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeNumberSubtract
            | IrOpcodeValue::SpeculativeNumberMultiply
            | IrOpcodeValue::SpeculativeNumberPow
            | IrOpcodeValue::SpeculativeNumberDivide
            | IrOpcodeValue::SpeculativeNumberModulus
            | IrOpcodeValue::SpeculativeNumberBitwiseAnd
            | IrOpcodeValue::SpeculativeNumberBitwiseOr
            | IrOpcodeValue::SpeculativeNumberBitwiseXor
            | IrOpcodeValue::SpeculativeNumberShiftLeft
            | IrOpcodeValue::SpeculativeNumberShiftRight
            | IrOpcodeValue::SpeculativeNumberShiftRightLogical
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract
            | IrOpcodeValue::SpeculativeSmallIntegerAdd
            | IrOpcodeValue::SpeculativeSmallIntegerSubtract
            | IrOpcodeValue::NumberAbs
            | IrOpcodeValue::NumberAcos
            | IrOpcodeValue::NumberAcosh
            | IrOpcodeValue::NumberAsin
            | IrOpcodeValue::NumberAsinh
            | IrOpcodeValue::NumberAtan
            | IrOpcodeValue::NumberAtanh
            | IrOpcodeValue::NumberCbrt
            | IrOpcodeValue::NumberCeil
            | IrOpcodeValue::NumberClz32
            | IrOpcodeValue::NumberCos
            | IrOpcodeValue::NumberCosh
            | IrOpcodeValue::NumberExp
            | IrOpcodeValue::NumberExpm1
            | IrOpcodeValue::NumberFloor
            | IrOpcodeValue::NumberFround
            | IrOpcodeValue::NumberLog
            | IrOpcodeValue::NumberLog1p
            | IrOpcodeValue::NumberLog2
            | IrOpcodeValue::NumberLog10
            | IrOpcodeValue::NumberRound
            | IrOpcodeValue::NumberSign
            | IrOpcodeValue::NumberSin
            | IrOpcodeValue::NumberSinh
            | IrOpcodeValue::NumberSqrt
            | IrOpcodeValue::NumberTan
            | IrOpcodeValue::NumberTanh
            | IrOpcodeValue::NumberTrunc
            | IrOpcodeValue::NumberToBoolean
            | IrOpcodeValue::NumberToInt32
            | IrOpcodeValue::NumberToString
            | IrOpcodeValue::NumberToUint32
            | IrOpcodeValue::NumberToUint8Clamped
            | IrOpcodeValue::Integral32OrMinusZeroToBigInt
            | IrOpcodeValue::NumberSilenceNaN
            | IrOpcodeValue::BigIntNegate
            | IrOpcodeValue::SpeculativeToNumber
            | IrOpcodeValue::SpeculativeBigIntAsIntN
            | IrOpcodeValue::SpeculativeBigIntAsUintN
            | IrOpcodeValue::SpeculativeBigIntNegate
            | IrOpcodeValue::SpeculativeToBigInt
            | IrOpcodeValue::SpeculativeBigIntAdd
            | IrOpcodeValue::SpeculativeBigIntSubtract
            | IrOpcodeValue::SpeculativeBigIntMultiply
            | IrOpcodeValue::SpeculativeBigIntDivide
            | IrOpcodeValue::SpeculativeBigIntModulus
            | IrOpcodeValue::SpeculativeBigIntBitwiseAnd
            | IrOpcodeValue::SpeculativeBigIntBitwiseOr
            | IrOpcodeValue::SpeculativeBigIntBitwiseXor
            | IrOpcodeValue::SpeculativeBigIntShiftLeft
            | IrOpcodeValue::SpeculativeBigIntShiftRight
            | IrOpcodeValue::Allocate
            | IrOpcodeValue::AllocateRaw
            | IrOpcodeValue::ArgumentsLength
            | IrOpcodeValue::AssertType
            | IrOpcodeValue::BooleanNot
            | IrOpcodeValue::ChangeFloat64HoleToTagged
            | IrOpcodeValue::ChangeFloat64OrUndefinedOrHoleToTagged
            | IrOpcodeValue::CheckBounds
            | IrOpcodeValue::CheckClosure
            | IrOpcodeValue::CheckEqualsInternalizedString
            | IrOpcodeValue::CheckEqualsSymbol
            | IrOpcodeValue::CheckFloat64Hole
            | IrOpcodeValue::CheckHeapObject
            | IrOpcodeValue::CheckIf
            | IrOpcodeValue::CheckInternalizedString
            | IrOpcodeValue::CheckMaps
            | IrOpcodeValue::CheckHomomorphic
            | IrOpcodeValue::CheckNotTaggedHole
            | IrOpcodeValue::CheckNumber
            | IrOpcodeValue::CheckNumberOrUndefined
            | IrOpcodeValue::CheckNumberFitsInt32
            | IrOpcodeValue::CheckReceiver
            | IrOpcodeValue::CheckReceiverOrNullOrUndefined
            | IrOpcodeValue::CheckSmi
            | IrOpcodeValue::CheckString
            | IrOpcodeValue::CheckStringOrStringWrapper
            | IrOpcodeValue::CheckStringOrOddball
            | IrOpcodeValue::CheckSymbol
            | IrOpcodeValue::CheckTurboshaftTypeOf
            | IrOpcodeValue::CompareMaps
            | IrOpcodeValue::ConvertReceiver
            | IrOpcodeValue::ConvertTaggedHoleToUndefined
            | IrOpcodeValue::DateNow
            | IrOpcodeValue::DoubleArrayMax
            | IrOpcodeValue::DoubleArrayMin
            | IrOpcodeValue::EnsureWritableFastElements
            | IrOpcodeValue::FastApiCall
            | IrOpcodeValue::FindOrderedHashMapEntry
            | IrOpcodeValue::FindOrderedHashMapEntryForInt32Key
            | IrOpcodeValue::FindOrderedHashSetEntry
            | IrOpcodeValue::WeakCollectionGet
            | IrOpcodeValue::InitializeImmutableInObject
            | IrOpcodeValue::LoadDataViewElement
            | IrOpcodeValue::LoadDictionaryField
            | IrOpcodeValue::LoadElement
            | IrOpcodeValue::LoadField
            | IrOpcodeValue::LoadFieldByIndex
            | IrOpcodeValue::LoadFromObject
            | IrOpcodeValue::LoadImmutableFromObject
            | IrOpcodeValue::LoadMessage
            | IrOpcodeValue::LoadStackArgument
            | IrOpcodeValue::LoadTypedElement
            | IrOpcodeValue::MaybeGrowFastElements
            | IrOpcodeValue::NewArgumentsElements
            | IrOpcodeValue::NewConsString
            | IrOpcodeValue::NewDoubleElements
            | IrOpcodeValue::NewSmiOrObjectElements
            | IrOpcodeValue::NumberIsFinite
            | IrOpcodeValue::NumberIsFloat64Hole
            | IrOpcodeValue::NumberIsInteger
            | IrOpcodeValue::NumberIsMinusZero
            | IrOpcodeValue::NumberIsNaN
            | IrOpcodeValue::NumberIsSafeInteger
            | IrOpcodeValue::ObjectIsArrayBufferView
            | IrOpcodeValue::ObjectIsBigInt
            | IrOpcodeValue::ObjectIsCallable
            | IrOpcodeValue::ObjectIsConstructor
            | IrOpcodeValue::ObjectIsDetectableCallable
            | IrOpcodeValue::ObjectIsFiniteNumber
            | IrOpcodeValue::ObjectIsInteger
            | IrOpcodeValue::ObjectIsMinusZero
            | IrOpcodeValue::ObjectIsNaN
            | IrOpcodeValue::ObjectIsNonCallable
            | IrOpcodeValue::ObjectIsNumber
            | IrOpcodeValue::ObjectIsReceiver
            | IrOpcodeValue::ObjectIsSafeInteger
            | IrOpcodeValue::ObjectIsSmi
            | IrOpcodeValue::ObjectIsString
            | IrOpcodeValue::ObjectIsSymbol
            | IrOpcodeValue::ObjectIsUndetectable
            | IrOpcodeValue::PlainPrimitiveToFloat64
            | IrOpcodeValue::PlainPrimitiveToNumber
            | IrOpcodeValue::PlainPrimitiveToWord32
            | IrOpcodeValue::RestLength
            | IrOpcodeValue::RuntimeAbort
            | IrOpcodeValue::StoreDataViewElement
            | IrOpcodeValue::StoreElement
            | IrOpcodeValue::StoreField
            | IrOpcodeValue::StoreMessage
            | IrOpcodeValue::StoreSignedSmallElement
            | IrOpcodeValue::StoreToObject
            | IrOpcodeValue::StoreTypedElement
            | IrOpcodeValue::StringCharCodeAt
            | IrOpcodeValue::StringCodePointAt
            | IrOpcodeValue::StringConcat
            | IrOpcodeValue::StringFromCodePointAt
            | IrOpcodeValue::StringFromSingleCharCode
            | IrOpcodeValue::StringFromSingleCodePoint
            | IrOpcodeValue::StringIndexOf
            | IrOpcodeValue::StringLength
            | IrOpcodeValue::StringWrapperLength
            | IrOpcodeValue::StringSubstring
            | IrOpcodeValue::StringLocaleCompareIntl
            | IrOpcodeValue::StringToLowerCaseIntl
            | IrOpcodeValue::StringToNumber
            | IrOpcodeValue::StringToUpperCaseIntl
            | IrOpcodeValue::ToBoolean
            | IrOpcodeValue::TransitionAndStoreElement
            | IrOpcodeValue::TransitionAndStoreNonNumberElement
            | IrOpcodeValue::TransitionAndStoreNumberElement
            | IrOpcodeValue::TransitionElementsKind
            | IrOpcodeValue::TransitionElementsKindOrCheckMap
            | IrOpcodeValue::TypedArrayLength
            | IrOpcodeValue::TypeOf
            | IrOpcodeValue::Unsigned32Divide
            | IrOpcodeValue::VerifyType
            | IrOpcodeValue::GetContinuationPreservedEmbedderData
            | IrOpcodeValue::SetContinuationPreservedEmbedderData
            | IrOpcodeValue::Word32Equal
            | IrOpcodeValue::Word64Equal
            | IrOpcodeValue::Int32LessThan
            | IrOpcodeValue::Int32LessThanOrEqual
            | IrOpcodeValue::Uint32LessThan
            | IrOpcodeValue::Uint32LessThanOrEqual
            | IrOpcodeValue::Int64LessThan
            | IrOpcodeValue::Int64LessThanOrEqual
            | IrOpcodeValue::Uint64LessThan
            | IrOpcodeValue::Uint64LessThanOrEqual
            | IrOpcodeValue::Float32Equal
            | IrOpcodeValue::Float32LessThan
            | IrOpcodeValue::Float32LessThanOrEqual
            | IrOpcodeValue::Float64Equal
            | IrOpcodeValue::Float64LessThan
            | IrOpcodeValue::Float64LessThanOrEqual
            | IrOpcodeValue::Word32Clz
            | IrOpcodeValue::Word32Ctz
            | IrOpcodeValue::Int32AbsWithOverflow
            | IrOpcodeValue::Word32ReverseBits
            | IrOpcodeValue::Word32ReverseBytes
            | IrOpcodeValue::Word32And
            | IrOpcodeValue::Word32Or
            | IrOpcodeValue::Word32Xor
            | IrOpcodeValue::Word32Shl
            | IrOpcodeValue::Word32Shr
            | IrOpcodeValue::Word32Sar
            | IrOpcodeValue::Word32Rol
            | IrOpcodeValue::Word32Ror
            | IrOpcodeValue::Int32AddWithOverflow
            | IrOpcodeValue::Int32SubWithOverflow
            | IrOpcodeValue::Int32Mul
            | IrOpcodeValue::Int32MulWithOverflow
            | IrOpcodeValue::Int32MulHigh
            | IrOpcodeValue::Int32Div
            | IrOpcodeValue::Int32Mod
            | IrOpcodeValue::Uint32Div
            | IrOpcodeValue::Uint32Mod
            | IrOpcodeValue::Uint32MulHigh
            | IrOpcodeValue::Word64And
            | IrOpcodeValue::Word64Or
            | IrOpcodeValue::Word64Xor
            | IrOpcodeValue::Word64Shl
            | IrOpcodeValue::Word64Shr
            | IrOpcodeValue::Word64Sar
            | IrOpcodeValue::Word64Rol
            | IrOpcodeValue::Word64Ror
            | IrOpcodeValue::Word64RolLowerable
            | IrOpcodeValue::Word64RorLowerable
            | IrOpcodeValue::Int64AddWithOverflow
            | IrOpcodeValue::Int64SubWithOverflow
            | IrOpcodeValue::Int64Mul
            | IrOpcodeValue::Int64MulHigh
            | IrOpcodeValue::Uint64MulHigh
            | IrOpcodeValue::Int64MulWithOverflow
            | IrOpcodeValue::Int64Div
            | IrOpcodeValue::Int64Mod
            | IrOpcodeValue::Uint64Div
            | IrOpcodeValue::Uint64Mod
            | IrOpcodeValue::Float32Abs
            | IrOpcodeValue::Float32Neg
            | IrOpcodeValue::Float32RoundDown
            | IrOpcodeValue::Float32RoundTiesEven
            | IrOpcodeValue::Float32RoundTruncate
            | IrOpcodeValue::Float32RoundUp
            | IrOpcodeValue::Float32Sqrt
            | IrOpcodeValue::Float32Add
            | IrOpcodeValue::Float32Sub
            | IrOpcodeValue::Float32Mul
            | IrOpcodeValue::Float32Div
            | IrOpcodeValue::Float32Max
            | IrOpcodeValue::Float32Min
            | IrOpcodeValue::Float64Abs
            | IrOpcodeValue::Float64Acos
            | IrOpcodeValue::Float64Acosh
            | IrOpcodeValue::Float64Asin
            | IrOpcodeValue::Float64Asinh
            | IrOpcodeValue::Float64Atan
            | IrOpcodeValue::Float64Atanh
            | IrOpcodeValue::Float64Cbrt
            | IrOpcodeValue::Float64Cos
            | IrOpcodeValue::Float64Cosh
            | IrOpcodeValue::Float64Exp
            | IrOpcodeValue::Float64Expm1
            | IrOpcodeValue::Float64Log
            | IrOpcodeValue::Float64Log1p
            | IrOpcodeValue::Float64Log10
            | IrOpcodeValue::Float64Log2
            | IrOpcodeValue::Float64Neg
            | IrOpcodeValue::Float64RoundDown
            | IrOpcodeValue::Float64RoundTiesAway
            | IrOpcodeValue::Float64RoundTiesEven
            | IrOpcodeValue::Float64RoundTruncate
            | IrOpcodeValue::Float64RoundUp
            | IrOpcodeValue::Float64Sin
            | IrOpcodeValue::Float64Sinh
            | IrOpcodeValue::Float64Sqrt
            | IrOpcodeValue::Float64Tan
            | IrOpcodeValue::Float64Tanh
            | IrOpcodeValue::Float64Atan2
            | IrOpcodeValue::Float64Max
            | IrOpcodeValue::Float64Min
            | IrOpcodeValue::Float64Add
            | IrOpcodeValue::Float64Sub
            | IrOpcodeValue::Float64Mul
            | IrOpcodeValue::Float64Div
            | IrOpcodeValue::Float64Mod
            | IrOpcodeValue::Float64Pow
            | IrOpcodeValue::Word32AtomicLoad
            | IrOpcodeValue::Word32AtomicStore
            | IrOpcodeValue::Word32AtomicExchange
            | IrOpcodeValue::Word32AtomicCompareExchange
            | IrOpcodeValue::Word32AtomicAdd
            | IrOpcodeValue::Word32AtomicSub
            | IrOpcodeValue::Word32AtomicAnd
            | IrOpcodeValue::Word32AtomicOr
            | IrOpcodeValue::Word32AtomicXor
            | IrOpcodeValue::Word32AtomicPairLoad
            | IrOpcodeValue::Word32AtomicPairStore
            | IrOpcodeValue::Word32AtomicPairAdd
            | IrOpcodeValue::Word32AtomicPairSub
            | IrOpcodeValue::Word32AtomicPairAnd
            | IrOpcodeValue::Word32AtomicPairOr
            | IrOpcodeValue::Word32AtomicPairXor
            | IrOpcodeValue::Word32AtomicPairExchange
            | IrOpcodeValue::Word32AtomicPairCompareExchange
            | IrOpcodeValue::Word64AtomicLoad
            | IrOpcodeValue::Word64AtomicStore
            | IrOpcodeValue::Word64AtomicAdd
            | IrOpcodeValue::Word64AtomicSub
            | IrOpcodeValue::Word64AtomicAnd
            | IrOpcodeValue::Word64AtomicOr
            | IrOpcodeValue::Word64AtomicXor
            | IrOpcodeValue::Word64AtomicExchange
            | IrOpcodeValue::Word64AtomicCompareExchange
            | IrOpcodeValue::AbortCSADcheck
            | IrOpcodeValue::DebugBreak
            | IrOpcodeValue::Comment
            | IrOpcodeValue::Load
            | IrOpcodeValue::LoadImmutable
            | IrOpcodeValue::Store
            | IrOpcodeValue::StorePair
            | IrOpcodeValue::StoreTrustedPointer
            | IrOpcodeValue::StackSlot
            | IrOpcodeValue::Word32Popcnt
            | IrOpcodeValue::Word64Popcnt
            | IrOpcodeValue::Word64Clz
            | IrOpcodeValue::Word64Ctz
            | IrOpcodeValue::Word64ClzLowerable
            | IrOpcodeValue::Word64CtzLowerable
            | IrOpcodeValue::Word64ReverseBits
            | IrOpcodeValue::Word64ReverseBytes
            | IrOpcodeValue::Simd128ReverseBytes
            | IrOpcodeValue::Int64AbsWithOverflow
            | IrOpcodeValue::BitcastTaggedToWord
            | IrOpcodeValue::BitcastTaggedToWordForTagAndSmiBits
            | IrOpcodeValue::BitcastWordToTagged
            | IrOpcodeValue::BitcastWordToTaggedSigned
            | IrOpcodeValue::TruncateFloat64ToWord32
            | IrOpcodeValue::ChangeFloat64ToInt32
            | IrOpcodeValue::ChangeFloat64ToUint32
            | IrOpcodeValue::ChangeFloat64ToUint64
            | IrOpcodeValue::Float64SilenceNaN
            | IrOpcodeValue::TruncateFloat64ToUint32
            | IrOpcodeValue::TruncateFloat32ToInt32
            | IrOpcodeValue::TruncateFloat32ToUint32
            | IrOpcodeValue::TryTruncateFloat32ToInt64
            | IrOpcodeValue::TryTruncateFloat64ToInt64
            | IrOpcodeValue::TryTruncateFloat32ToUint64
            | IrOpcodeValue::TryTruncateFloat64ToUint64
            | IrOpcodeValue::TryTruncateFloat64ToInt32
            | IrOpcodeValue::TryTruncateFloat64ToUint32
            | IrOpcodeValue::ChangeInt32ToFloat64
            | IrOpcodeValue::ChangeInt64ToFloat64
            | IrOpcodeValue::ChangeUint32ToFloat64
            | IrOpcodeValue::ChangeFloat16RawBitsToFloat64
            | IrOpcodeValue::TruncateFloat64ToFloat32
            | IrOpcodeValue::TruncateFloat64ToFloat16RawBits
            | IrOpcodeValue::TruncateInt64ToInt32
            | IrOpcodeValue::RoundFloat64ToInt32
            | IrOpcodeValue::RoundInt32ToFloat32
            | IrOpcodeValue::RoundInt64ToFloat32
            | IrOpcodeValue::RoundInt64ToFloat64
            | IrOpcodeValue::RoundUint32ToFloat32
            | IrOpcodeValue::RoundUint64ToFloat32
            | IrOpcodeValue::RoundUint64ToFloat64
            | IrOpcodeValue::BitcastFloat32ToInt32
            | IrOpcodeValue::BitcastFloat64ToInt64
            | IrOpcodeValue::BitcastInt32ToFloat32
            | IrOpcodeValue::BitcastInt64ToFloat64
            | IrOpcodeValue::Float64ExtractLowWord32
            | IrOpcodeValue::Float64ExtractHighWord32
            | IrOpcodeValue::Float64InsertLowWord32
            | IrOpcodeValue::Float64InsertHighWord32
            | IrOpcodeValue::Word32Select
            | IrOpcodeValue::Word64Select
            | IrOpcodeValue::Float32Select
            | IrOpcodeValue::Float64Select
            | IrOpcodeValue::LoadStackCheckOffset
            | IrOpcodeValue::LoadFramePointer
            | IrOpcodeValue::LoadStackPointer
            | IrOpcodeValue::SetStackPointer
            | IrOpcodeValue::LoadParentFramePointer
            | IrOpcodeValue::LoadRootRegister
            | IrOpcodeValue::UnalignedLoad
            | IrOpcodeValue::UnalignedStore
            | IrOpcodeValue::Int32PairAdd
            | IrOpcodeValue::Int32PairSub
            | IrOpcodeValue::Int32PairMul
            | IrOpcodeValue::Word32PairShl
            | IrOpcodeValue::Word32PairShr
            | IrOpcodeValue::Word32PairSar
            | IrOpcodeValue::TrappingLoad
            | IrOpcodeValue::TrappingStore
            | IrOpcodeValue::LoadTrapOnNull
            | IrOpcodeValue::StoreTrapOnNull
            | IrOpcodeValue::MemoryBarrier
            | IrOpcodeValue::SignExtendWord8ToInt32
            | IrOpcodeValue::SignExtendWord16ToInt32
            | IrOpcodeValue::SignExtendWord8ToInt64
            | IrOpcodeValue::SignExtendWord16ToInt64
            | IrOpcodeValue::SignExtendWord32ToInt64
            | IrOpcodeValue::StackPointerGreaterThan
            | IrOpcodeValue::JSEqual
            | IrOpcodeValue::JSStrictEqual
            | IrOpcodeValue::JSLessThan
            | IrOpcodeValue::JSGreaterThan
            | IrOpcodeValue::JSLessThanOrEqual
            | IrOpcodeValue::JSGreaterThanOrEqual
            | IrOpcodeValue::JSBitwiseOr
            | IrOpcodeValue::JSBitwiseXor
            | IrOpcodeValue::JSBitwiseAnd
            | IrOpcodeValue::JSShiftLeft
            | IrOpcodeValue::JSShiftRight
            | IrOpcodeValue::JSShiftRightLogical
            | IrOpcodeValue::JSAdd
            | IrOpcodeValue::JSSubtract
            | IrOpcodeValue::JSMultiply
            | IrOpcodeValue::JSDivide
            | IrOpcodeValue::JSModulus
            | IrOpcodeValue::JSExponentiate
            | IrOpcodeValue::JSHasInPrototypeChain
            | IrOpcodeValue::JSInstanceOf
            | IrOpcodeValue::JSOrdinaryHasInstance
            | IrOpcodeValue::JSDecrement
            | IrOpcodeValue::JSIncrement
            | IrOpcodeValue::JSBitwiseNot
            | IrOpcodeValue::JSNegate
            | IrOpcodeValue::JSToLength
            | IrOpcodeValue::JSToName
            | IrOpcodeValue::JSToNumber
            | IrOpcodeValue::JSToNumberConvertBigInt
            | IrOpcodeValue::JSToBigInt
            | IrOpcodeValue::JSToBigIntConvertNumber
            | IrOpcodeValue::JSToNumeric
            | IrOpcodeValue::JSToObject
            | IrOpcodeValue::JSToString
            | IrOpcodeValue::JSParseInt
            | IrOpcodeValue::JSCloneObject
            | IrOpcodeValue::JSCreate
            | IrOpcodeValue::JSCreateArguments
            | IrOpcodeValue::JSCreateArray
            | IrOpcodeValue::JSCreateArrayFromIterable
            | IrOpcodeValue::JSCreateArrayIterator
            | IrOpcodeValue::JSCreateAsyncFunctionObject
            | IrOpcodeValue::JSCreateBoundFunction
            | IrOpcodeValue::JSCreateClosure
            | IrOpcodeValue::JSCreateCollectionIterator
            | IrOpcodeValue::JSCreateEmptyLiteralArray
            | IrOpcodeValue::JSCreateEmptyLiteralObject
            | IrOpcodeValue::JSCreateGeneratorObject
            | IrOpcodeValue::JSCreateIterResultObject
            | IrOpcodeValue::JSCreateKeyValueArray
            | IrOpcodeValue::JSCreateLiteralArray
            | IrOpcodeValue::JSCreateLiteralObject
            | IrOpcodeValue::JSCreateLiteralRegExp
            | IrOpcodeValue::JSCreateObject
            | IrOpcodeValue::JSCreateStringWrapper
            | IrOpcodeValue::JSCreatePromise
            | IrOpcodeValue::JSCreateStringIterator
            | IrOpcodeValue::JSCreateTypedArray
            | IrOpcodeValue::JSGetTemplateObject
            | IrOpcodeValue::JSLoadProperty
            | IrOpcodeValue::JSLoadNamed
            | IrOpcodeValue::JSLoadNamedFromSuper
            | IrOpcodeValue::JSLoadGlobal
            | IrOpcodeValue::JSSetKeyedProperty
            | IrOpcodeValue::JSDefineKeyedOwnProperty
            | IrOpcodeValue::JSSetNamedProperty
            | IrOpcodeValue::JSSetPrototypeProperties
            | IrOpcodeValue::JSDefineNamedOwnProperty
            | IrOpcodeValue::JSStoreGlobal
            | IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral
            | IrOpcodeValue::JSStoreInArrayLiteral
            | IrOpcodeValue::JSDeleteProperty
            | IrOpcodeValue::JSHasProperty
            | IrOpcodeValue::JSGetSuperConstructor
            | IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct
            | IrOpcodeValue::JSHasContextExtension
            | IrOpcodeValue::JSLoadContextNoCell
            | IrOpcodeValue::JSLoadContext
            | IrOpcodeValue::JSStoreContextNoCell
            | IrOpcodeValue::JSStoreContext
            | IrOpcodeValue::JSCreateFunctionContext
            | IrOpcodeValue::JSCreateCatchContext
            | IrOpcodeValue::JSCreateWithContext
            | IrOpcodeValue::JSCreateBlockContext
            | IrOpcodeValue::JSCall
            | IrOpcodeValue::JSCallForwardVarargs
            | IrOpcodeValue::JSCallWithArrayLike
            | IrOpcodeValue::JSCallWithSpread
            | IrOpcodeValue::JSWasmCall
            | IrOpcodeValue::JSConstructForwardVarargs
            | IrOpcodeValue::JSConstructForwardAllArgs
            | IrOpcodeValue::JSConstruct
            | IrOpcodeValue::JSConstructWithArrayLike
            | IrOpcodeValue::JSConstructWithSpread
            | IrOpcodeValue::JSAsyncFunctionAwait
            | IrOpcodeValue::JSAsyncFunctionEnter
            | IrOpcodeValue::JSAsyncFunctionReject
            | IrOpcodeValue::JSAsyncFunctionResolve
            | IrOpcodeValue::JSCallRuntime
            | IrOpcodeValue::JSDetachContextCell
            | IrOpcodeValue::JSForInEnumerate
            | IrOpcodeValue::JSForInNext
            | IrOpcodeValue::JSForInPrepare
            | IrOpcodeValue::JSForOfNext
            | IrOpcodeValue::JSGetIterator
            | IrOpcodeValue::JSLoadMessage
            | IrOpcodeValue::JSStoreMessage
            | IrOpcodeValue::JSLoadModule
            | IrOpcodeValue::JSStoreModule
            | IrOpcodeValue::JSGetImportMeta
            | IrOpcodeValue::JSGeneratorStore
            | IrOpcodeValue::JSGeneratorRestoreContinuation
            | IrOpcodeValue::JSGeneratorRestoreContextNoCell
            | IrOpcodeValue::JSGeneratorRestoreRegister
            | IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos
            | IrOpcodeValue::JSFulfillPromise
            | IrOpcodeValue::JSPerformPromiseThen
            | IrOpcodeValue::JSPromiseResolve
            | IrOpcodeValue::JSRejectPromise
            | IrOpcodeValue::JSResolvePromise
            | IrOpcodeValue::JSObjectIsArray
            | IrOpcodeValue::JSRegExpTest
            | IrOpcodeValue::JSDebugger => {
                // TODO(nicohartmann@): These operators might need to be supported.
            }
            IrOpcodeValue::F64x2Splat
            | IrOpcodeValue::F64x2ExtractLane
            | IrOpcodeValue::F64x2ReplaceLane
            | IrOpcodeValue::F64x2MoveLane
            | IrOpcodeValue::F64x2Abs
            | IrOpcodeValue::F64x2Neg
            | IrOpcodeValue::F64x2Sqrt
            | IrOpcodeValue::F64x2Add
            | IrOpcodeValue::F64x2Sub
            | IrOpcodeValue::F64x2Mul
            | IrOpcodeValue::F64x2Div
            | IrOpcodeValue::F64x2Min
            | IrOpcodeValue::F64x2Max
            | IrOpcodeValue::F64x2Eq
            | IrOpcodeValue::F64x2Ne
            | IrOpcodeValue::F64x2Lt
            | IrOpcodeValue::F64x2Le
            | IrOpcodeValue::F64x2Qfma
            | IrOpcodeValue::F64x2Qfms
            | IrOpcodeValue::F64x2Pmin
            | IrOpcodeValue::F64x2Pmax
            | IrOpcodeValue::F64x2Ceil
            | IrOpcodeValue::F64x2Floor
            | IrOpcodeValue::F64x2Trunc
            | IrOpcodeValue::F64x2NearestInt
            | IrOpcodeValue::F64x2ConvertLowI32x4S
            | IrOpcodeValue::F64x2ConvertLowI32x4U
            | IrOpcodeValue::F64x2PromoteLowF32x4
            | IrOpcodeValue::F32x4Splat
            | IrOpcodeValue::F32x4ExtractLane
            | IrOpcodeValue::F32x4ReplaceLane
            | IrOpcodeValue::F32x4MoveLane
            | IrOpcodeValue::F32x4SConvertI32x4
            | IrOpcodeValue::F32x4UConvertI32x4
            | IrOpcodeValue::F32x4Abs
            | IrOpcodeValue::F32x4Neg
            | IrOpcodeValue::F32x4Sqrt
            | IrOpcodeValue::F32x4Add
            | IrOpcodeValue::F32x4Sub
            | IrOpcodeValue::F32x4Mul
            | IrOpcodeValue::F32x4Div
            | IrOpcodeValue::F32x4Min
            | IrOpcodeValue::F32x4Max
            | IrOpcodeValue::F32x4Eq
            | IrOpcodeValue::F32x4Ne
            | IrOpcodeValue::F32x4Lt
            | IrOpcodeValue::F32x4Le
            | IrOpcodeValue::F32x4Gt
            | IrOpcodeValue::F32x4Ge
            | IrOpcodeValue::F32x4Qfma
            | IrOpcodeValue::F32x4Qfms
            | IrOpcodeValue::F32x4Pmin
            | IrOpcodeValue::F32x4Pmax
            | IrOpcodeValue::F32x4Ceil
            | IrOpcodeValue::F32x4Floor
            | IrOpcodeValue::F32x4Trunc
            | IrOpcodeValue::F32x4NearestInt
            | IrOpcodeValue::F32x4DemoteF64x2Zero
            | IrOpcodeValue::F16x8Splat
            | IrOpcodeValue::F16x8ExtractLane
            | IrOpcodeValue::F16x8ReplaceLane
            | IrOpcodeValue::F16x8MoveLane
            | IrOpcodeValue::F16x8Abs
            | IrOpcodeValue::F16x8Neg
            | IrOpcodeValue::F16x8Sqrt
            | IrOpcodeValue::F16x8Ceil
            | IrOpcodeValue::F16x8Floor
            | IrOpcodeValue::F16x8Trunc
            | IrOpcodeValue::F16x8NearestInt
            | IrOpcodeValue::F16x8Add
            | IrOpcodeValue::F16x8Sub
            | IrOpcodeValue::F16x8Mul
            | IrOpcodeValue::F16x8Div
            | IrOpcodeValue::F16x8Min
            | IrOpcodeValue::F16x8Max
            | IrOpcodeValue::F16x8Pmin
            | IrOpcodeValue::F16x8Pmax
            | IrOpcodeValue::F16x8Eq
            | IrOpcodeValue::F16x8Ne
            | IrOpcodeValue::F16x8Lt
            | IrOpcodeValue::F16x8Le
            | IrOpcodeValue::F16x8Gt
            | IrOpcodeValue::F16x8Ge
            | IrOpcodeValue::I16x8SConvertF16x8
            | IrOpcodeValue::I16x8UConvertF16x8
            | IrOpcodeValue::F16x8SConvertI16x8
            | IrOpcodeValue::F16x8UConvertI16x8
            | IrOpcodeValue::F16x8DemoteF32x4Zero
            | IrOpcodeValue::F16x8DemoteF64x2Zero
            | IrOpcodeValue::F32x4PromoteLowF16x8
            | IrOpcodeValue::F16x8Qfma
            | IrOpcodeValue::F16x8Qfms
            | IrOpcodeValue::I64x2Splat
            | IrOpcodeValue::I64x2SplatI32Pair
            | IrOpcodeValue::I64x2ExtractLane
            | IrOpcodeValue::I64x2ReplaceLane
            | IrOpcodeValue::I64x2MoveLane
            | IrOpcodeValue::I64x2ReplaceLaneI32Pair
            | IrOpcodeValue::I64x2Abs
            | IrOpcodeValue::I64x2Neg
            | IrOpcodeValue::I64x2SConvertI32x4Low
            | IrOpcodeValue::I64x2SConvertI32x4High
            | IrOpcodeValue::I64x2UConvertI32x4Low
            | IrOpcodeValue::I64x2UConvertI32x4High
            | IrOpcodeValue::I64x2BitMask
            | IrOpcodeValue::I64x2Shl
            | IrOpcodeValue::I64x2ShrS
            | IrOpcodeValue::I64x2Add
            | IrOpcodeValue::I64x2Sub
            | IrOpcodeValue::I64x2Mul
            | IrOpcodeValue::I64x2Eq
            | IrOpcodeValue::I64x2Ne
            | IrOpcodeValue::I64x2GtS
            | IrOpcodeValue::I64x2GeS
            | IrOpcodeValue::I64x2ShrU
            | IrOpcodeValue::I64x2ExtMulLowI32x4S
            | IrOpcodeValue::I64x2ExtMulHighI32x4S
            | IrOpcodeValue::I64x2ExtMulLowI32x4U
            | IrOpcodeValue::I64x2ExtMulHighI32x4U
            | IrOpcodeValue::I32x4Splat
            | IrOpcodeValue::I32x4ExtractLane
            | IrOpcodeValue::I32x4ReplaceLane
            | IrOpcodeValue::I32x4MoveLane
            | IrOpcodeValue::I32x4SConvertF32x4
            | IrOpcodeValue::I32x4SConvertI16x8Low
            | IrOpcodeValue::I32x4SConvertI16x8High
            | IrOpcodeValue::I32x4Neg
            | IrOpcodeValue::I32x4Shl
            | IrOpcodeValue::I32x4ShrS
            | IrOpcodeValue::I32x4Add
            | IrOpcodeValue::I32x4Sub
            | IrOpcodeValue::I32x4Mul
            | IrOpcodeValue::I32x4MinS
            | IrOpcodeValue::I32x4MaxS
            | IrOpcodeValue::I32x4Eq
            | IrOpcodeValue::I32x4Ne
            | IrOpcodeValue::I32x4LtS
            | IrOpcodeValue::I32x4LeS
            | IrOpcodeValue::I32x4GtS
            | IrOpcodeValue::I32x4GeS
            | IrOpcodeValue::I32x4UConvertF32x4
            | IrOpcodeValue::I32x4UConvertI16x8Low
            | IrOpcodeValue::I32x4UConvertI16x8High
            | IrOpcodeValue::I32x4ShrU
            | IrOpcodeValue::I32x4MinU
            | IrOpcodeValue::I32x4MaxU
            | IrOpcodeValue::I32x4LtU
            | IrOpcodeValue::I32x4LeU
            | IrOpcodeValue::I32x4GtU
            | IrOpcodeValue::I32x4GeU
            | IrOpcodeValue::I32x4Abs
            | IrOpcodeValue::I32x4BitMask
            | IrOpcodeValue::I32x4DotI16x8S
            | IrOpcodeValue::I32x4DotI8x16S
            | IrOpcodeValue::I32x4AddPairwise
            | IrOpcodeValue::I32x4ExtMulLowI16x8S
            | IrOpcodeValue::I32x4ExtMulHighI16x8S
            | IrOpcodeValue::I32x4ExtMulLowI16x8U
            | IrOpcodeValue::I32x4ExtMulHighI16x8U
            | IrOpcodeValue::I32x4ExtAddPairwiseI16x8S
            | IrOpcodeValue::I32x4ExtAddPairwiseI16x8U
            | IrOpcodeValue::I32x4TruncSatF64x2SZero
            | IrOpcodeValue::I32x4TruncSatF64x2UZero
            | IrOpcodeValue::I16x8Splat
            | IrOpcodeValue::I16x8ExtractLaneU
            | IrOpcodeValue::I16x8ExtractLaneS
            | IrOpcodeValue::I16x8ReplaceLane
            | IrOpcodeValue::I16x8MoveLane
            | IrOpcodeValue::I16x8SConvertI8x16Low
            | IrOpcodeValue::I16x8SConvertI8x16High
            | IrOpcodeValue::I16x8Neg
            | IrOpcodeValue::I16x8Shl
            | IrOpcodeValue::I16x8ShrS
            | IrOpcodeValue::I16x8SConvertI32x4
            | IrOpcodeValue::I16x8Add
            | IrOpcodeValue::I16x8AddSatS
            | IrOpcodeValue::I16x8Sub
            | IrOpcodeValue::I16x8SubSatS
            | IrOpcodeValue::I16x8Mul
            | IrOpcodeValue::I16x8MinS
            | IrOpcodeValue::I16x8MaxS
            | IrOpcodeValue::I16x8Eq
            | IrOpcodeValue::I16x8Ne
            | IrOpcodeValue::I16x8LtS
            | IrOpcodeValue::I16x8LeS
            | IrOpcodeValue::I16x8GtS
            | IrOpcodeValue::I16x8GeS
            | IrOpcodeValue::I16x8UConvertI8x16Low
            | IrOpcodeValue::I16x8UConvertI8x16High
            | IrOpcodeValue::I16x8ShrU
            | IrOpcodeValue::I16x8UConvertI32x4
            | IrOpcodeValue::I16x8AddSatU
            | IrOpcodeValue::I16x8SubSatU
            | IrOpcodeValue::I16x8MinU
            | IrOpcodeValue::I16x8MaxU
            | IrOpcodeValue::I16x8LtU
            | IrOpcodeValue::I16x8LeU
            | IrOpcodeValue::I16x8GtU
            | IrOpcodeValue::I16x8GeU
            | IrOpcodeValue::I16x8RoundingAverageU
            | IrOpcodeValue::I16x8Q15MulRSatS
            | IrOpcodeValue::I16x8Abs
            | IrOpcodeValue::I16x8BitMask
            | IrOpcodeValue::I16x8ExtMulLowI8x16S
            | IrOpcodeValue::I16x8ExtMulHighI8x16S
            | IrOpcodeValue::I16x8ExtMulLowI8x16U
            | IrOpcodeValue::I16x8ExtMulHighI8x16U
            | IrOpcodeValue::I16x8ExtAddPairwiseI8x16S
            | IrOpcodeValue::I16x8ExtAddPairwiseI8x16U
            | IrOpcodeValue::I8x16Splat
            | IrOpcodeValue::I8x16ExtractLaneU
            | IrOpcodeValue::I8x16ExtractLaneS
            | IrOpcodeValue::I8x16ReplaceLane
            | IrOpcodeValue::I8x16MoveLane
            | IrOpcodeValue::I8x16SConvertI16x8
            | IrOpcodeValue::I8x16Neg
            | IrOpcodeValue::I8x16Shl
            | IrOpcodeValue::I8x16ShrS
            | IrOpcodeValue::I8x16Add
            | IrOpcodeValue::I8x16AddSatS
            | IrOpcodeValue::I8x16Sub
            | IrOpcodeValue::I8x16SubSatS
            | IrOpcodeValue::I8x16MinS
            | IrOpcodeValue::I8x16MaxS
            | IrOpcodeValue::I8x16Eq
            | IrOpcodeValue::I8x16Ne
            | IrOpcodeValue::I8x16LtS
            | IrOpcodeValue::I8x16LeS
            | IrOpcodeValue::I8x16GtS
            | IrOpcodeValue::I8x16GeS
            | IrOpcodeValue::I8x16UConvertI16x8
            | IrOpcodeValue::I8x16AddSatU
            | IrOpcodeValue::I8x16SubSatU
            | IrOpcodeValue::I8x16ShrU
            | IrOpcodeValue::I8x16MinU
            | IrOpcodeValue::I8x16MaxU
            | IrOpcodeValue::I8x16LtU
            | IrOpcodeValue::I8x16LeU
            | IrOpcodeValue::I8x16GtU
            | IrOpcodeValue::I8x16GeU
            | IrOpcodeValue::I8x16RoundingAverageU
            | IrOpcodeValue::I8x16Popcnt
            | IrOpcodeValue::I8x16Abs
            | IrOpcodeValue::I8x16BitMask
            | IrOpcodeValue::S128Zero
            | IrOpcodeValue::S128Const
            | IrOpcodeValue::S128Not
            | IrOpcodeValue::S128And
            | IrOpcodeValue::S128Or
            | IrOpcodeValue::S128Xor
            | IrOpcodeValue::S128Select
            | IrOpcodeValue::S128AndNot
            | IrOpcodeValue::I8x16Swizzle
            | IrOpcodeValue::I8x16RelaxedLaneSelect
            | IrOpcodeValue::I16x8RelaxedLaneSelect
            | IrOpcodeValue::I32x4RelaxedLaneSelect
            | IrOpcodeValue::I64x2RelaxedLaneSelect
            | IrOpcodeValue::F32x4RelaxedMin
            | IrOpcodeValue::F32x4RelaxedMax
            | IrOpcodeValue::F64x2RelaxedMin
            | IrOpcodeValue::F64x2RelaxedMax
            | IrOpcodeValue::I32x4RelaxedTruncF32x4S
            | IrOpcodeValue::I32x4RelaxedTruncF32x4U
            | IrOpcodeValue::I32x4RelaxedTruncF64x2SZero
            | IrOpcodeValue::I32x4RelaxedTruncF64x2UZero
            | IrOpcodeValue::I16x8RelaxedQ15MulRS
            | IrOpcodeValue::I16x8DotI8x16I7x16S
            | IrOpcodeValue::I32x4DotI8x16I7x16AddS
            | IrOpcodeValue::I8x16AddReduce
            | IrOpcodeValue::I16x8AddReduce
            | IrOpcodeValue::I32x4AddReduce
            | IrOpcodeValue::I64x2AddReduce
            | IrOpcodeValue::F32x4AddReduce
            | IrOpcodeValue::F64x2AddReduce
            | IrOpcodeValue::I8x16Shuffle
            | IrOpcodeValue::I8x8Shuffle
            | IrOpcodeValue::I8x4Shuffle
            | IrOpcodeValue::I8x2Shuffle
            | IrOpcodeValue::I8x1Shuffle
            | IrOpcodeValue::V128AnyTrue
            | IrOpcodeValue::I64x2AllTrue
            | IrOpcodeValue::I32x4AllTrue
            | IrOpcodeValue::I16x8AllTrue
            | IrOpcodeValue::I8x16AllTrue
            | IrOpcodeValue::LoadTransform
            | IrOpcodeValue::LoadLane
            | IrOpcodeValue::StoreLane
            | IrOpcodeValue::AssertNotNull
            | IrOpcodeValue::IsNull
            | IrOpcodeValue::IsNotNull
            | IrOpcodeValue::Null
            | IrOpcodeValue::RttCanon
            | IrOpcodeValue::WasmTypeCast
            | IrOpcodeValue::WasmTypeCastAbstract
            | IrOpcodeValue::WasmTypeCheck
            | IrOpcodeValue::WasmTypeCheckAbstract
            | IrOpcodeValue::WasmAnyConvertExtern
            | IrOpcodeValue::WasmExternConvertAny
            | IrOpcodeValue::WasmStructGet
            | IrOpcodeValue::WasmStructSet
            | IrOpcodeValue::WasmArrayGet
            | IrOpcodeValue::WasmArraySet
            | IrOpcodeValue::WasmArrayLength
            | IrOpcodeValue::WasmArrayInitializeLength
            | IrOpcodeValue::StringAsWtf16
            | IrOpcodeValue::StringPrepareForGetCodeunit => {
                // SIMD operators should not be in the graph, yet.
                unreachable!();
            }
        }
    }
}
