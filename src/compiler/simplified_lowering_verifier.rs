// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/simplified-lowering-verifier.cc, src/compiler/simplified-lowering-verifier.h

use crate::include::v8_internal::is64;
use crate::include::v8_maybe::New;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::ostream::print_str;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::unordered_map::{UnorderedMapNodeVector, eq};
use crate::lib::vector::vector;
use crate::src::base::container_utils::vector_append_node_vector;
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::compiler::common_operator::{
    BranchSemantics, branch_parameters_of, machine_types_of, sl_verifier_hint_parameters_of,
    value_input_count_of_return,
};
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::node::{Node, NodeUses};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::operator::{OpEqualTo, OpHash, op_parameter};
use crate::src::compiler::simplified_operator::check_minus_zero_parameters_of;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::{IdentifyZeros, Truncation, TruncationKind};
use crate::src::copies::base::logging::cmp_eq_impl_lhs_truncation;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NodeVector, ZoneUnorderedMapNodeVector, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringVerifier {
    pub hints: NodeVector,
    pub machine_uses_of_constants: ZoneUnorderedMapNodeVector,
    pub data: ZoneVector<PerNodeData>,
    pub graph: Ptr<TFGraph>,
    pub zone: Ptr<Zone>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerNodeData {
    pub type_: optional_3<Type>,
    pub truncation: Truncation,
}

impl PerNodeData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: optional_3::from_nullopt_t(NULLOPT),
            truncation: Truncation::any(IdentifyZeros::DistinguishZeros, false),
        }
    }
}

impl SimplifiedLoweringVerifier {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, graph: Ptr<TFGraph>) {
        self.m().hints = NodeVector::new(zone);
        self.machine_uses_of_constants.construct(zone, 0);
        self.m().data = ZoneVector::<PerNodeData>::new(zone);
        self.m().graph = graph;
        self.m().zone = zone;
    }

    #[inline]
    pub unsafe fn record_hint(&self, node: Ptr<Node>) {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::SLVerifierHint));
        self.hints.push_back_copy(node.p());
    }

    #[inline]
    pub unsafe fn inserted_hints(&self) -> Ptr<NodeVector> { self.hints.p() }

    #[inline]
    pub unsafe fn record_machine_uses_of_constant(&self, mut constant: Ptr<Node>, uses: NodeUses) {
        rt::dcheck!(IrOpcode::is_machine_constant_opcode(constant.opcode()));
        let mut it = UnorderedMapNodeVector::find_mut(&self.machine_uses_of_constants, constant.p());
        if eq(it, UnorderedMapNodeVector::end_mut(&self.machine_uses_of_constants)) {
            it = UnorderedMapNodeVector::emplace(
                &self.machine_uses_of_constants,
                constant.p(),
                Ptr::to(&mut NodeVector::new(self.zone)),
            )
            .first;
        }
        vector_append_node_vector(it.second.p(), uses);
    }

    #[inline]
    pub unsafe fn machine_uses_of_constants(&self) -> Ptr<ZoneUnorderedMapNodeVector> {
        self.machine_uses_of_constants.p()
    }

    #[inline]
    pub unsafe fn get_type(&self, node: Ptr<Node>) -> optional_3<Type> {
        if NodeProperties::is_typed(node) {
            let type_ = NodeProperties::get_type(node);
            // We do not use the static type for constants, even if we have one,
            // because those are cached in the graph and shared between machine
            // and non-machine subgraphs. The former might have assigned
            // Type::machine() to them.
            // DCHECK(type.Is(Type::machine()));
            if !IrOpcode::is_machine_constant_opcode(node.opcode()) {
                return optional_3::from_value(type_);
            }
        }
        // For nodes that have not been typed before SL, we use the type that has
        // been inferred by the verifier.
        if (node.id() as usize) < self.data.size() {
            return self.data.index(node.id() as usize).type_;
        }
        optional_3::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn resize_data_if_necessary(&self, node: Ptr<Node>) {
        if self.data.size() <= node.id() as usize {
            self.data.resize(node.id().wrapping_add(1) as usize);
        }
        // DCHECK_EQ(data[node->id()].truncation, Truncation::Any(IdentifyZeros::DistinguishZeros));
    }

    #[inline]
    pub unsafe fn set_type(&self, node: Ptr<Node>, type_: Ptr<Type>) {
        self.resize_data_if_necessary(node);
        self.data.index_mut(node.id() as usize).type_.assign_value_3(*type_);
    }

    #[inline]
    pub unsafe fn input_type(&self, node: Ptr<Node>, input_index: i32) -> Type {
        // TODO(nicohartmann): Check that inputs are typed, once all operators are
        // supported.
        let type_opt = self.get_type(node.input_at(input_index));
        if type_opt.base.has_value() { *type_opt.deref_mut_2() } else { Type::none() }
    }

    #[inline]
    pub unsafe fn set_truncation(&self, node: Ptr<Node>, truncation: Ptr<Truncation>) {
        self.resize_data_if_necessary(node);
        self.data.index_mut(node.id() as usize).m().truncation = *truncation;
    }

    #[inline]
    pub unsafe fn input_truncation(&self, node: Ptr<Node>, input_index: i32) -> Truncation {
        if ANY_TRUNCATION_GUARD.begin() {
            *ANY_TRUNCATION.start().m() = Truncation::any(IdentifyZeros::DistinguishZeros, false);
            ANY_TRUNCATION_GUARD.end();
        }
        let input = node.input_at(input_index);
        if (input.id() as usize) < self.data.size() {
            return self.data.index(input.id() as usize).truncation;
        }
        *ANY_TRUNCATION.p()
    }
}

pub static ANY_TRUNCATION: rt::Late<Truncation> = rt::Late::zeroed();

pub static ANY_TRUNCATION_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SimplifiedLoweringVerifier {
    #[inline]
    pub unsafe fn join_truncation_with_t3(
        &self,
        t1: Ptr<Truncation>,
        t2: Ptr<Truncation>,
        t3: Ptr<Truncation>,
    ) -> Truncation {
        self.join_truncation(Ptr::to(&mut self.join_truncation(t1, t2)), t3)
    }

    #[inline]
    pub unsafe fn graph_zone(&self) -> Ptr<Zone> { self.graph.zone() }
}

rt::forward!(PerNodeData as New: new() -> Self = Self::new);

pub unsafe fn is_non_truncating_machine_type_for(
    mt: Ptr<MachineType>,
    type_: Ptr<Type>,
    graph_zone: Ptr<Zone>,
) -> bool {
    if type_.is_none() {
        return true;
    }
    // TODO(nicohartmann@): Add more cases here.
    if type_.is(Type::bigint()) {
        if matches!(mt.representation(), MachineRepresentation::Word64) {
            return type_.is(Type::signed_bigint64()) || type_.is(Type::unsigned_bigint64());
        }
        return matches!(mt.representation(), MachineRepresentation::TaggedPointer)
            || matches!(mt.representation(), MachineRepresentation::Tagged);
    }
    match mt.representation() {
        MachineRepresentation::Bit => {
            check!(
                matches!(mt.semantic(), MachineSemantic::Bool) || matches!(mt.semantic(), MachineSemantic::Any),
                c"mt.semantic() == MachineSemantic::kBool || mt.semantic() == MachineSemantic::kAny"
            );
            type_.is(Type::boolean()) || type_.is(Type::range_f64(0.0, 1.0, graph_zone))
        }
        _ => true,
    }
}

impl SimplifiedLoweringVerifier {
    pub unsafe fn check_type(&self, node: Ptr<Node>, type_: Ptr<Type>) {
        check!(NodeProperties::is_typed(node), c"NodeProperties::IsTyped(node)");
        let node_type = NodeProperties::get_type(node);
        if !type_.is(node_type) {
            rt::object!(type_str = ostringstream::construct());
            type_.print_to(type_str.cast());
            rt::object!(node_type_str = ostringstream::construct());
            node_type.print_to(node_type_str.cast());
            {
                rt::temp!(t, string);
                type_str.str(t.p());
                rt::temp!(t_2, string);
                v8_fatal(c"SimplifiedLoweringVerifierError: verified type %s of node #%d:%s does not match with type %s assigned during lowering".p(), rt::va!(t.live().c_str(), node.id(), node.op().mnemonic(), ({
                    node_type_str.str(t_2.p());
                    t_2.live()
                }).c_str()))
            }
        }
    }

    pub unsafe fn check_and_set(&self, node: Ptr<Node>, type_: Ptr<Type>, trunc: Ptr<Truncation>) {
        rt::dcheck!(!type_.is_invalid());
        if NodeProperties::is_typed(node) {
            self.check_type(node, type_);
        } else {
            // We store the type inferred by the verification pass. We do not update
            // the node's type directly, because following phases might encounter
            // unsound types as long as the verification is not complete.
            self.set_type(node, type_);
        }
        self.set_truncation(node, Ptr::to(&mut self.generalize_truncation(trunc, type_)));
    }

    pub unsafe fn report_invalid_type_combination(&self, node: Ptr<Node>, types: Ptr<vector<Type, allocator<Type>>>) {
        rt::object!(types_str = ostringstream::construct());
        let mut i: usize = 0;
        while i < types.size() {
            if i != 0 {
                print_str(types_str.cast(), c", ".p());
            }
            types.index(i).print_to(types_str.cast());
            i += 1;
        }
        rt::object!(graph_str = ostringstream::construct());
        node.print_with_os(graph_str.cast(), 2);
        {
            rt::temp!(t, string);
            types_str.str(t.p());
            rt::temp!(t_2, string);
            v8_fatal(c"SimplifiedLoweringVerifierError: invalid combination of input types %s  for node #%d:%s.\n\nGraph is: %s".p(), rt::va!(t.live().c_str(), node.id(), node.op().mnemonic(), ({
                graph_str.str(t_2.p());
                t_2.live()
            }).c_str()))
        }
    }
}

pub unsafe fn is_modulo_truncation(truncation: Ptr<Truncation>) -> bool {
    truncation.is_used_as_word32()
        || (is64() && truncation.is_used_as_word64())
        || Truncation::any(IdentifyZeros::DistinguishZeros, false).is_less_general_than(*truncation)
}

impl SimplifiedLoweringVerifier {
    /// Generalize to a less strict truncation in the context of a given type. For
    /// example, a Truncation::kWord32[IdentifyZeros] does not have any effect on
    /// a type Range(0, 100), because all equivalence classes are singleton, for
    /// the values of the given type. We can use Truncation::Any[DistinguishZeros]
    /// instead to avoid a combinatorial explosion of occurring type-truncation-
    /// pairs.
    pub unsafe fn generalize_truncation(&self, truncation: Ptr<Truncation>, type_: Ptr<Type>) -> Truncation {
        let mut identify_zeros = truncation.identify_zeros();
        if !type_.maybe(Type::minus_zero()) {
            identify_zeros = IdentifyZeros::DistinguishZeros;
        }
        match truncation.kind() {
            TruncationKind::Any => Truncation::any(identify_zeros, false),
            TruncationKind::Bool => {
                if type_.is(Type::boolean()) {
                    return Truncation::any(IdentifyZeros::DistinguishZeros, false);
                }
                Truncation::new(TruncationKind::Bool, identify_zeros, false)
            }
            TruncationKind::Word32 => {
                if type_.is(Type::signed32_or_minus_zero()) || type_.is(Type::unsigned32_or_minus_zero()) {
                    return Truncation::any(identify_zeros, false);
                }
                Truncation::new(TruncationKind::Word32, identify_zeros, false)
            }
            TruncationKind::Word64 => {
                if type_.is(Type::bigint()) {
                    rt::dcheck!(matches!(identify_zeros, IdentifyZeros::DistinguishZeros));
                    if type_.is(Type::signed_bigint64()) || type_.is(Type::unsigned_bigint64()) {
                        return Truncation::any(IdentifyZeros::DistinguishZeros, false);
                    }
                } else if type_.is(TypeCache::get().safe_integer_or_minus_zero) {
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

    pub unsafe fn join_truncation(&self, t1: Ptr<Truncation>, t2: Ptr<Truncation>) -> Truncation {
        let mut kind = TruncationKind::None;
        if Truncation::less_general(t1.kind(), t2.kind()) {
            kind = t1.kind();
        } else {
            check!(Truncation::less_general(t2.kind(), t1.kind()), c"Truncation::LessGeneral(t2.kind(), t1.kind())");
            kind = t2.kind();
        }
        let identify_zeros: IdentifyZeros =
            if Truncation::less_general_identify_zeros(t1.identify_zeros(), t2.identify_zeros()) {
                t1.identify_zeros()
            } else {
                t2.identify_zeros()
            };
        Truncation::new(kind, identify_zeros, false)
    }

    pub unsafe fn visit_node(&self, node: Ptr<Node>, op_typer: Ptr<OperationTyper>) {
        match node.opcode() {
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
                let value = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op());
                let type_ = Type::constant(value as f64, self.graph_zone());
                self.set_type(node, type_.p());
                self.set_truncation(
                    node,
                    Ptr::to(&mut self.generalize_truncation(Ptr::to(&mut Truncation::word32()), type_.p())),
                );
            }
            IrOpcodeValue::Int64Constant | IrOpcodeValue::Float64Constant => {
                // Constants might be untyped, because they are cached in the graph and
                // used in different contexts such that no single type can be assigned.
                // Their type is provided by an introduced type_guard where necessary.
            }
            IrOpcodeValue::HeapConstant => {}
            IrOpcodeValue::CheckedFloat64ToInt32 => {
                let mut input_type = self.input_type(node, 0);
                rt::dcheck!(input_type.is(Type::number()));
                let p = check_minus_zero_parameters_of(node.op());
                if matches!(p.mode(), CheckForMinusZeroMode::CheckForMinusZero) {
                    // Remove -0 from input_type.
                    input_type = Type::intersect(input_type, Type::signed32(), self.graph_zone());
                } else {
                    input_type = Type::intersect(input_type, Type::signed32_or_minus_zero(), self.graph_zone());
                }
                self.check_and_set(node, input_type.p(), Ptr::to(&mut Truncation::word32()));
            }
            IrOpcodeValue::CheckedTaggedToTaggedSigned => {
                let mut input_type = self.input_type(node, 0);
                let mut output_type = Type::intersect(input_type, Type::signed_small(), self.graph_zone());
                let output_trunc = self.input_truncation(node, 0);
                self.check_and_set(node, output_type.p(), output_trunc.p());
            }
            IrOpcodeValue::CheckedTaggedToTaggedPointer => {
                self.check_and_set(
                    node,
                    Ptr::to(&mut self.input_type(node, 0)),
                    Ptr::to(&mut self.input_truncation(node, 0)),
                );
            }
            IrOpcodeValue::TruncateTaggedToBit => {
                let mut input_type = self.input_type(node, 0);
                let mut input_trunc = self.input_truncation(node, 0);
                // Cannot have other truncation here, because identified values lead to
                // different results when converted to bit.
                check!(
                    input_trunc.eq(Truncation::bool())
                        || input_trunc.eq(Truncation::any(IdentifyZeros::DistinguishZeros, false)),
                    c"input_trunc == Truncation::Bool() || input_trunc == Truncation::Any()"
                );
                let mut output_type = op_typer.to_boolean(input_type);
                self.check_and_set(node, output_type.p(), Ptr::to(&mut Truncation::bool()));
            }
            IrOpcodeValue::Int32Add => {
                let mut left_type = self.input_type(node, 0);
                let mut right_type = self.input_type(node, 1);
                let mut output_type = Type::new();
                if left_type.is_none() && right_type.is_none() {
                    output_type = Type::none();
                } else if left_type.is(Type::machine()) && right_type.is(Type::machine()) {
                    output_type = Type::machine();
                } else if left_type.is(Type::number_or_oddball()) && right_type.is(Type::number_or_oddball()) {
                    left_type = op_typer.to_number(left_type);
                    right_type = op_typer.to_number(right_type);
                    output_type = op_typer.number_add(left_type, right_type);
                } else {
                    self.report_invalid_type_combination(
                        node,
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                left_type, right_type,
                            ])))
                            .0,
                        ),
                    );
                }
                let output_trunc = self.join_truncation_with_t3(
                    Ptr::to(&mut self.input_truncation(node, 0)),
                    Ptr::to(&mut self.input_truncation(node, 1)),
                    Ptr::to(&mut Truncation::word32()),
                );
                check!(is_modulo_truncation(output_trunc.p()), c"IsModuloTruncation(output_trunc)");
                self.check_and_set(node, output_type.p(), output_trunc.p());
            }
            IrOpcodeValue::Int32Sub => {
                let mut left_type = self.input_type(node, 0);
                let mut right_type = self.input_type(node, 1);
                let mut output_type = Type::new();
                if left_type.is_none() && right_type.is_none() {
                    output_type = Type::none();
                } else if left_type.is(Type::machine()) && right_type.is(Type::machine()) {
                    output_type = Type::machine();
                } else if left_type.is(Type::number_or_oddball()) && right_type.is(Type::number_or_oddball()) {
                    left_type = op_typer.to_number(left_type);
                    right_type = op_typer.to_number(right_type);
                    output_type = op_typer.number_subtract(left_type, right_type);
                } else {
                    self.report_invalid_type_combination(
                        node,
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                left_type, right_type,
                            ])))
                            .0,
                        ),
                    );
                }
                let output_trunc = self.join_truncation_with_t3(
                    Ptr::to(&mut self.input_truncation(node, 0)),
                    Ptr::to(&mut self.input_truncation(node, 1)),
                    Ptr::to(&mut Truncation::word32()),
                );
                check!(is_modulo_truncation(output_trunc.p()), c"IsModuloTruncation(output_trunc)");
                self.check_and_set(node, output_type.p(), output_trunc.p());
            }
            IrOpcodeValue::ChangeInt31ToTaggedSigned
            | IrOpcodeValue::ChangeInt32ToTagged
            | IrOpcodeValue::ChangeFloat32ToFloat64
            | IrOpcodeValue::ChangeInt32ToInt64
            | IrOpcodeValue::ChangeUint32ToUint64
            | IrOpcodeValue::ChangeUint64ToTagged => {
                // These change operators do not truncate any values and can simply
                // forward input type and truncation.
                self.check_and_set(
                    node,
                    Ptr::to(&mut self.input_type(node, 0)),
                    Ptr::to(&mut self.input_truncation(node, 0)),
                );
            }
            IrOpcodeValue::ChangeFloat64ToInt64 | IrOpcodeValue::TruncateFloat64ToInt64 => {
                let output_trunc = self
                    .join_truncation(Ptr::to(&mut self.input_truncation(node, 0)), Ptr::to(&mut Truncation::word64()));
                self.check_and_set(node, Ptr::to(&mut self.input_type(node, 0)), output_trunc.p());
            }
            IrOpcodeValue::Int64Add => {
                let mut left_type = self.input_type(node, 0);
                let mut right_type = self.input_type(node, 1);
                let mut output_type = Type::new();
                if left_type.is_none() && right_type.is_none() {
                    // None x None -> None
                    output_type = Type::none();
                } else if left_type.is(Type::machine()) && right_type.is(Type::machine()) {
                    // Machine x Machine -> Machine
                    output_type = Type::machine();
                } else if left_type.is(Type::bigint()) && right_type.is(Type::bigint()) {
                    // BigInt x BigInt -> BigInt
                    output_type = op_typer.bigint_add(left_type, right_type);
                } else if left_type.is(Type::number_or_oddball()) && right_type.is(Type::number_or_oddball()) {
                    // Number x Number -> Number
                    left_type = op_typer.to_number(left_type);
                    right_type = op_typer.to_number(right_type);
                    output_type = op_typer.number_add(left_type, right_type);
                } else {
                    // Invalid type combination.
                    self.report_invalid_type_combination(
                        node,
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                left_type, right_type,
                            ])))
                            .0,
                        ),
                    );
                }
                let output_trunc = self.join_truncation_with_t3(
                    Ptr::to(&mut self.input_truncation(node, 0)),
                    Ptr::to(&mut self.input_truncation(node, 1)),
                    Ptr::to(&mut Truncation::word64()),
                );
                check!(is_modulo_truncation(output_trunc.p()), c"IsModuloTruncation(output_trunc)");
                self.check_and_set(node, output_type.p(), output_trunc.p());
            }
            IrOpcodeValue::Int64Sub => {
                let mut left_type = self.input_type(node, 0);
                let mut right_type = self.input_type(node, 1);
                let mut output_type = Type::new();
                if left_type.is_none() && right_type.is_none() {
                    // None x None -> None
                    output_type = Type::none();
                } else if left_type.is(Type::machine()) && right_type.is(Type::machine()) {
                    // Machine x Machine -> Machine
                    output_type = Type::machine();
                } else if left_type.is(Type::bigint()) && right_type.is(Type::bigint()) {
                    // BigInt x BigInt -> BigInt
                    output_type = op_typer.bigint_subtract(left_type, right_type);
                } else if left_type.is(Type::number_or_oddball()) && right_type.is(Type::number_or_oddball()) {
                    // Number x Number -> Number
                    left_type = op_typer.to_number(left_type);
                    right_type = op_typer.to_number(right_type);
                    output_type = op_typer.number_subtract(left_type, right_type);
                } else {
                    // Invalid type combination.
                    self.report_invalid_type_combination(
                        node,
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                left_type, right_type,
                            ])))
                            .0,
                        ),
                    );
                }
                let output_trunc = self.join_truncation_with_t3(
                    Ptr::to(&mut self.input_truncation(node, 0)),
                    Ptr::to(&mut self.input_truncation(node, 1)),
                    Ptr::to(&mut Truncation::word64()),
                );
                check!(is_modulo_truncation(output_trunc.p()), c"IsModuloTruncation(output_trunc)");
                self.check_and_set(node, output_type.p(), output_trunc.p());
            }
            IrOpcodeValue::DeadValue => {
                for i in 0..node.op().value_input_count() {
                    let input = NodeProperties::get_value_input(node, i);
                    check!(
                        !IrOpcode::is_constant_opcode(input.opcode()),
                        c"!IrOpcode::IsConstantOpcode(input->opcode())"
                    );
                    check!(
                        !IrOpcode::is_machine_constant_opcode(input.opcode()),
                        c"!IrOpcode::IsMachineConstantOpcode(input->opcode())"
                    );
                    let _cmp = !matches!(input.opcode(), IrOpcodeValue::Plug);
                    rt::check!(_cmp, v8_fatal, c"input->opcode() != IrOpcode::kPlug");
                    check!(self.input_type(node, i).is_none(), c"InputType(node, i).IsNone()");
                }
                self.check_and_set(
                    node,
                    Ptr::to(&mut Type::none()),
                    Ptr::to(&mut Truncation::any(IdentifyZeros::DistinguishZeros, false)),
                );
            }
            IrOpcodeValue::TypeGuard => {
                let mut output_type = op_typer.type_type_guard(node.op(), self.input_type(node, 0));
                // type_guard has no effect on trunction, but the restricted type may help
                // generalize it.
                self.check_and_set(node, output_type.p(), Ptr::to(&mut self.input_truncation(node, 0)));
            }
            IrOpcodeValue::TruncateBigIntToWord64 => {
                let mut input_type = self.input_type(node, 0);
                check!(input_type.is(Type::bigint()), c"input_type.Is(Type::BigInt())");
                check!(
                    Truncation::word64().is_less_general_than(self.input_truncation(node, 0)),
                    c"Truncation::Word64().IsLessGeneralThan(InputTruncation(node, 0))"
                );
                self.check_and_set(node, input_type.p(), Ptr::to(&mut Truncation::word64()));
            }
            IrOpcodeValue::ChangeTaggedSignedToInt64 => {
                let mut input_type = self.input_type(node, 0);
                check!(input_type.is(Type::number()), c"input_type.Is(Type::Number())");
                let output_trunc = self
                    .join_truncation(Ptr::to(&mut self.input_truncation(node, 0)), Ptr::to(&mut Truncation::word64()));
                self.check_and_set(node, input_type.p(), output_trunc.p());
            }
            IrOpcodeValue::CheckBigInt => {
                let mut input_type = self.input_type(node, 0);
                input_type = Type::intersect(input_type, Type::bigint(), self.graph_zone());
                self.check_and_set(node, input_type.p(), Ptr::to(&mut self.input_truncation(node, 0)));
            }
            IrOpcodeValue::CheckedBigIntToBigInt64 => {
                let mut input_type = self.input_type(node, 0);
                check!(input_type.is(Type::bigint()), c"input_type.Is(Type::BigInt())");
                input_type = Type::intersect(input_type, Type::signed_bigint64(), self.graph_zone());
                self.check_and_set(node, input_type.p(), Ptr::to(&mut self.input_truncation(node, 0)));
            }
            IrOpcodeValue::Return => {
                let return_value_count = value_input_count_of_return(node.op());
                for i in 0..return_value_count {
                    let mut input_type = self.input_type(node, 1 + i);
                    let mut input_trunc = self.input_truncation(node, 1 + i);
                    input_trunc = self.generalize_truncation(input_trunc.p(), input_type.p());
                    // No values must be lost due to truncation.
                    let _cmp = cmp_eq_impl_lhs_truncation(
                        input_trunc,
                        Truncation::any(IdentifyZeros::DistinguishZeros, false),
                    );
                    rt::check!(_cmp, v8_fatal, c"input_trunc == Truncation::Any()");
                }
            }
            IrOpcodeValue::SLVerifierHint => {
                let mut output_type = self.input_type(node, 0);
                let output_trunc = self.input_truncation(node, 0);
                let p = sl_verifier_hint_parameters_of(node.op());
                let semantics = p.semantics();
                if !semantics.is_null() {
                    match IrOpcodeValue::try_from_raw(semantics.opcode() as u32) {
                        Some(IrOpcodeValue::PlainPrimitiveToNumber) => {
                            output_type = op_typer.to_number(output_type);
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                }
                if p.override_output_type().to_bool() {
                    output_type = *(*p.override_output_type()).deref();
                }
                self.set_type(node, output_type.p());
                self.set_truncation(node, Ptr::to(&mut self.generalize_truncation(output_trunc.p(), output_type.p())));
            }
            IrOpcodeValue::Branch => {
                let _cmp = matches!(branch_parameters_of(node.op()).semantics(), BranchSemantics::Machine);
                rt::check!(_cmp, v8_fatal, c"BranchParametersOf(node->op()).semantics() == BranchSemantics::kMachine");
                let mut input_type = self.input_type(node, 0);
                check!(
                    input_type.is(Type::boolean()) || input_type.is(Type::machine()),
                    c"input_type.Is(Type::Boolean()) || input_type.Is(Type::Machine())"
                );
            }
            IrOpcodeValue::TypedStateValues => {
                let machine_types = machine_types_of(node.op());
                let mut i: i32 = 0;
                while i < machine_types.size() as i32 {
                    // Inputs must not be truncated.
                    let _cmp = cmp_eq_impl_lhs_truncation(
                        self.input_truncation(node, i),
                        Truncation::any(IdentifyZeros::DistinguishZeros, false),
                    );
                    rt::check!(_cmp, v8_fatal, c"InputTruncation(node, i) == Truncation::Any()");
                    check!(
                        is_non_truncating_machine_type_for(
                            machine_types.at(i as usize),
                            Ptr::to(&mut self.input_type(node, i)),
                            self.graph_zone()
                        ),
                        c"IsNonTruncatingMachineTypeFor(machine_types->at(i), InputType(node, i), graph_zone())"
                    );
                    i += 1;
                }
            }
            IrOpcodeValue::Parameter => {
                check!(NodeProperties::is_typed(node), c"NodeProperties::IsTyped(node)");
                self.set_truncation(node, Ptr::to(&mut Truncation::any(IdentifyZeros::DistinguishZeros, false)));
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
