// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/type-visitor.cc, src/torque/type-visitor.h

use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalGenericType, OptionalMoveBaseUsizeTuple, OptionalStorageBaseGenericTypeSpecializationKey,
    OptionalStorageBaseUsizeTuple, OptionalStringBasicString, optional, optional_2,
};
use crate::lib::string::{basic_string, eq};
use crate::lib::tuple::{
    IGNORE_STATIC, TupleStringBasicStringUsize, __ignore_type, get_0_tuple_ref, get_move, tie, tuple_2,
};
use crate::lib::vector::{
    VectorBitFieldDeclaration, VectorClassFieldExpression, VectorDeclarationPtrAllocator, VectorGenericParameter,
    VectorIdentifier_2, VectorLabelAndTypes, VectorLabelDeclaration, VectorStringAllocator,
    VectorStructFieldExpression, VectorTypeExpression, VectorTypePtrAllocator, VectorTypePtrOptionalAllocator,
    VectorValuePtrAllocator,
};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::bitand_4;
use crate::src::base::logging::{UNIMPLEMENTED_CODE_MESSAGE, fatal_no_security_impact};
use crate::src::torque::ast::{
    AbstractTypeDeclaration, AstNode, AstNodeKind, BasicTypeExpression, BitFieldStructDeclaration, CallableDeclaration,
    ClassDeclaration, ClassFieldIndexInfo, FunctionTypeExpression, GenericTypeDeclaration, Identifier,
    IdentifierExpression, IntegerLiteralExpression, PrecomputedTypeExpression, Statement, StructDeclaration,
    THIS_PARAMETER_NAME, TorqueMacroDeclaration, TypeAliasDeclaration, TypeDeclaration, TypeExpression,
    UnionTypeExpression, make_node_identifier_str,
};
use crate::src::torque::constants::{ClassFlag, FieldSynchronization, get_non_constexpr_name};
use crate::src::torque::declarable::{
    Callable, CurrentScope, Declarable, GenericDeclarableVtable, GenericType, Method, Namespace, QualifiedName, Scope,
    SpecializationRequester, TypeAlias, Value,
};
use crate::src::torque::declarations::Declarations;
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition};
use crate::src::torque::type_inference::TypeArgumentInference;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AbstractType, AggregateType, BitField, BitFieldStructType, ClassType, Field, LabelDeclaration, ParameterTypes,
    Signature, StructType, Type, TypeBase, TypeVtable, is_allowed_as_bit_field, is_any_unsigned_integer, size_of_,
};
use crate::src::torque::utils::{
    MessageBuilder, ResidueClass, add, error, error_5, error_i8_6, lint, mul, report_error, report_error_4,
    report_error_5, report_error_i8_3, report_error_i8_4, report_error_i8_5, transform_vector,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeVisitor {
    pub _empty: u8,
}

impl TypeVisitor {
    #[inline]
    pub unsafe fn compute_type_vector(ret: *mut VectorTypePtrAllocator, v: *const VectorTypeExpression) {
        *ret = VectorTypePtrAllocator::new();
        let _result = rt::guard(ret);
        for t in rt::values(VectorTypeExpression::begin_const(v).__i, VectorTypeExpression::end_const(v).__i) {
            VectorTypePtrAllocator::push_back_move_move_5(ret, rt::ok!(Self::compute_type(t)));
        }
        core::mem::forget(_result);
    }

    pub unsafe fn compute_type_type_declaration(
        decl: *mut TypeDeclaration,
        specialized_from: *mut OptionalGenericType,
        specialization_requester: *mut Scope,
    ) -> *const Type {
        let requester_position = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get();
        rt::local!(scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
            scope,
            &raw mut (*decl).base.base.pos,
        );
        let _scope = rt::guard(scope);
        let mut current_scope = *ContextualVariable::<CurrentScope, *mut Scope>::get();
        if OptionalGenericType::to_bool(specialized_from) {
            current_scope = TypeOracle::create_generic_type_instantiation_namespace() as *mut Scope;
            {
                rt::temp!(t, OptionalGenericType);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, SpecializationRequester);
                Scope::set_specialization_requester(current_scope, {
                    SpecializationRequester::construct(t_3.p(), requester_position, specialization_requester, {
                        rt::ok!(Type::compute_name(t_2.p(), &raw const (*(*decl).name).value, {
                            OptionalGenericType::construct_copy(t.p(), specialized_from);
                            t.live()
                        }));
                        t_2.live()
                    });
                    t_3.live()
                });
            }
        }
        rt::local!(new_current_scope_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_6(new_current_scope_scope, current_scope);
        let _new_current_scope_scope = rt::guard(new_current_scope_scope);
        if OptionalGenericType::to_bool(specialized_from) {
            let params: *const VectorGenericParameter =
                GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration>::generic_parameters(
                    (*OptionalGenericType::arrow_mut_2(specialized_from)).generic
                        as *const GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration>,
                );
            let mut arg_types_iterator: __wrap_iter<*mut *const Type> = VectorTypePtrAllocator::begin(
                &raw mut (*OptionalGenericType::arrow_mut_2(specialized_from)).specialized_types,
            );
            for param in rt::values(
                VectorGenericParameter::begin_const(params).__i,
                VectorGenericParameter::end_const(params).__i,
            ) {
                let alias: *mut TypeAlias =
                    rt::ok!(Declarations::declare_type(param.name, *arg_types_iterator.deref()));
                Declarable::set_is_user_defined(alias as *mut Declarable, false);
                __wrap_iter::<*mut *const Type>::post_inc(&raw mut arg_types_iterator, 0);
            }
        }
        match (*decl).base.base.kind {
            AstNodeKind::AbstractTypeDeclaration => {
                return {
                    rt::temp!(t, OptionalGenericType);
                    rt::ok!(Self::compute_type_abstract_type_declaration(
                        AbstractTypeDeclaration::cast(&raw mut (*decl).base.base),
                        {
                            OptionalGenericType::construct_copy(t.p(), specialized_from);
                            t.live()
                        }
                    )) as *const Type
                };
            }
            AstNodeKind::TypeAliasDeclaration => {
                return {
                    rt::temp!(t, OptionalGenericType);
                    rt::ok!(Self::compute_type_type_alias_declaration(
                        TypeAliasDeclaration::cast(&raw mut (*decl).base.base),
                        {
                            OptionalGenericType::construct_copy(t.p(), specialized_from);
                            t.live()
                        }
                    ))
                };
            }
            AstNodeKind::BitFieldStructDeclaration => {
                return {
                    rt::temp!(t, OptionalGenericType);
                    rt::ok!(Self::compute_type_bit_field_struct_declaration(
                        BitFieldStructDeclaration::cast(&raw mut (*decl).base.base),
                        {
                            OptionalGenericType::construct_copy(t.p(), specialized_from);
                            t.live()
                        }
                    )) as *const Type
                };
            }
            AstNodeKind::ClassDeclaration => {
                return {
                    rt::temp!(t, OptionalGenericType);
                    rt::ok!(Self::compute_type_class_declaration(ClassDeclaration::cast(&raw mut (*decl).base.base), {
                        OptionalGenericType::construct_copy(t.p(), specialized_from);
                        t.live()
                    })) as *const Type
                };
            }
            AstNodeKind::StructDeclaration => {
                return {
                    rt::temp!(t, OptionalGenericType);
                    rt::ok!(Self::compute_type_struct_declaration(
                        StructDeclaration::cast(&raw mut (*decl).base.base),
                        {
                            OptionalGenericType::construct_copy(t.p(), specialized_from);
                            t.live()
                        }
                    )) as *const Type
                };
            }
            _ => {
                fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!());
            }
        }
    }

    pub unsafe fn compute_type_type_alias_declaration(
        decl: *mut TypeAliasDeclaration,
        specialized_from: *mut OptionalGenericType,
    ) -> *const Type {
        let type_: *const Type = rt::ok!(Self::compute_type((*decl).type_));
        {
            rt::temp!(t, basic_string<i8>);
            Type::add_alias(type_, {
                <basic_string<i8>>::construct_copy(t.p(), &raw const (*(*decl).base.name).value);
                t.live()
            });
        }
        type_
    }
}

pub unsafe fn compute_generates_type(ret: *mut basic_string<i8>, opt_gen: *mut OptionalStringBasicString) {
    if !OptionalStringBasicString::to_bool(opt_gen) {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    <basic_string<i8>>::construct_copy(ret, OptionalStringBasicString::deref_mut(opt_gen));
}

impl TypeVisitor {
    pub unsafe fn compute_type_abstract_type_declaration(
        decl: *mut AbstractTypeDeclaration,
        specialized_from: *mut OptionalGenericType,
    ) -> *const AbstractType {
        rt::local!(generates, basic_string<i8>);
        {
            rt::temp!(t, OptionalStringBasicString);
            compute_generates_type(generates, {
                OptionalStringBasicString::construct_copy(t.p(), &raw const (*decl).generates);
                t.live()
            });
        }
        let _generates = rt::guard(generates);
        let mut parent_type: *const Type = std::ptr::null::<Type>();
        if (*decl).extends.to_bool() {
            parent_type =
                rt::ok!(Self::compute_type(*optional::<*mut TypeExpression>::deref_mut(&raw mut (*decl).extends)));
            if TypeBase::is_union_type(parent_type as *const TypeBase) {
                // UnionType::is_supertype_of requires that types can only extend from non-
                // union types in order to work correctly.
                {
                    report_error_i8_5::<7, *mut basic_string<i8>, 29, *mut basic_string<i8>>(
                        rt::literal(b"type \"\0"),
                        &raw mut (*(*decl).base.name).value,
                        rt::literal(b"\" cannot extend a type union\0"),
                    );
                    return rt::nothing();
                };
            }
        }
        if AbstractTypeDeclaration::is_constexpr(decl) && AbstractTypeDeclaration::is_transient(decl) {
            {
                report_error::<*const [i8; 55], *const [i8; 55]>(rt::literal(
                    b"cannot declare a transient type that is also constexpr\0",
                ));
                return rt::nothing();
            };
        }
        let mut non_constexpr_version: *const Type = std::ptr::null::<Type>();
        if AbstractTypeDeclaration::is_constexpr(decl) {
            rt::local!(non_constexpr_name, QualifiedName);
            {
                rt::temp!(t, basic_string<i8>);
                QualifiedName::construct(non_constexpr_name, {
                    get_non_constexpr_name(t.p(), &raw const (*(*decl).base.name).value);
                    t.live()
                });
            }
            let _non_constexpr_name = rt::guard(non_constexpr_name);
            let mut type_: optional<*const Type> = rt::ok!(Declarations::try_lookup_type(non_constexpr_name));
            if type_.to_bool() {
                non_constexpr_version = *optional::<*const Type>::deref_mut(&raw mut type_);
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, OptionalGenericType);
            TypeOracle::get_abstract_type(
                parent_type,
                {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*(*decl).base.name).value);
                    t.live()
                },
                (*decl).flags,
                {
                    <basic_string<i8>>::construct_copy(t_2.p(), generates);
                    t_2.live()
                },
                non_constexpr_version,
                {
                    OptionalGenericType::construct_copy(t_3.p(), specialized_from);
                    t_3.live()
                },
            )
        }
    }
}

pub unsafe fn declare_methods(container_type: *mut AggregateType, methods: *const VectorDeclarationPtrAllocator) {
    for declaration in rt::values(
        VectorDeclarationPtrAllocator::begin_const(methods).__i,
        VectorDeclarationPtrAllocator::end_const(methods).__i,
    ) {
        rt::local!(pos_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
            pos_scope,
            &raw mut (*declaration).base.pos,
        );
        let _pos_scope = rt::guard(pos_scope);
        let method: *mut TorqueMacroDeclaration = TorqueMacroDeclaration::dynamic_cast(declaration as *mut AstNode);
        rt::local!(signature, Signature);
        rt::ok!(TypeVisitor::make_signature(signature, method as *const CallableDeclaration));
        let _signature = rt::guard(signature);
        VectorIdentifier_2::insert_move_ptr_ptr___wrap_iter(
            &raw mut (*signature).parameter_names,
            __wrap_iter::<*const *mut Identifier>::from_ptr(
                VectorIdentifier_2::begin(&raw mut (*signature).parameter_names)
                    .add((*signature).implicit_count as isize),
            ),
            &mut make_node_identifier_str(*THIS_PARAMETER_NAME.p()),
        );
        let body = *optional::<*mut Statement>::deref_mut(&raw mut (*method).body);
        let method_name = &raw const (*(*method).base.base.name).value;
        VectorTypePtrAllocator::insert_move_ptr_ptr___wrap_iter(
            &raw mut (*signature).parameter_types.types,
            __wrap_iter::<*const *const Type>::from_ptr(
                VectorTypePtrAllocator::begin(&raw mut (*signature).parameter_types.types)
                    .add((*signature).implicit_count as isize),
            ),
            &mut (container_type as *const Type),
        );
        let m: *mut Method = {
            rt::temp!(t, Signature);
            rt::ok!(Declarations::create_method(
                container_type,
                method_name,
                {
                    Signature::construct_copy(t.p(), signature);
                    t.live()
                },
                body
            ))
        };
        Declarable::set_position(m as *mut Declarable, &raw const (*(method as *mut AstNode)).pos);
        Declarable::set_identifier_position(m as *mut Declarable, &raw const (*(*method).base.base.name).base.pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::add_function_definition(m as *mut Callable);
        }
    }
}

impl TypeVisitor {
    pub unsafe fn compute_type_bit_field_struct_declaration(
        decl: *mut BitFieldStructDeclaration,
        specialized_from: *mut OptionalGenericType,
    ) -> *const BitFieldStructType {
        rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
            position_scope,
            &raw mut (*(decl as *mut AstNode)).pos,
        );
        let _position_scope = rt::guard(position_scope);
        if OptionalStorageBaseGenericTypeSpecializationKey::has_value_2(
            &raw const (*specialized_from).base.base.base.base.base,
        ) {
            {
                report_error::<*const [i8; 48], *const [i8; 48]>(rt::literal(
                    b"Bitfield struct specialization is not supported\0",
                ));
                return rt::nothing();
            };
        }
        let parent: *const Type = rt::ok!(Self::compute_type((*decl).parent));
        if !rt::ok!(is_any_unsigned_integer(parent)) {
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error_i8_4::<64, *mut basic_string<i8>, basic_string<i8>>(
                        rt::literal(b"Bitfield struct must extend from an unsigned integer type, not \0"),
                        {
                            rt::ok!(Type::to_string(t.p(), parent));
                            t.live()
                        },
                    );
                    return rt::nothing();
                }
            }
        }
        rt::local!(opt_size, optional_2<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>);
        rt::ok!(size_of_(opt_size, parent));
        let _opt_size = rt::guard(opt_size);
        if !OptionalStorageBaseUsizeTuple::has_value_2(&raw const (*opt_size).base.base.base.base.base) {
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error_4::<42, *mut basic_string<i8>, 33, *mut basic_string<i8>, basic_string<i8>>(
                        rt::literal(b"Cannot determine size of bitfield struct \0"),
                        &raw mut (*(*decl).base.name).value,
                        rt::literal(b" because of unsized parent type \0"),
                        {
                            rt::ok!(Type::to_string(t.p(), parent));
                            t.live()
                        },
                    );
                    return rt::nothing();
                }
            }
        }
        let size: usize =
            8usize.wrapping_mul(*get_0_tuple_ref::<usize, basic_string<i8>>(optional_2::<
                TupleStringBasicStringUsize,
                OptionalMoveBaseUsizeTuple,
            >::deref_mut(opt_size))); // Convert bytes to bits.
        let type_: *mut BitFieldStructType = TypeOracle::get_bit_field_struct_type(parent, decl);
        // Iterate through all of the declared fields, checking their validity and
        // registering them on the newly-constructed BitFieldStructType instance.
        let mut offset: i32 = 0;
        for field in rt::each(
            VectorBitFieldDeclaration::begin(&raw mut (*decl).fields).__i,
            VectorBitFieldDeclaration::end(&raw mut (*decl).fields).__i,
        ) {
            rt::local!(field_position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                field_position_scope,
                &raw mut (*(*field).name_and_type.type_).base.pos,
            );
            let _field_position_scope = rt::guard(field_position_scope);
            let field_type: *const Type = rt::ok!(Self::compute_type((*field).name_and_type.type_));
            if !rt::ok!(is_allowed_as_bit_field(field_type)) {
                {
                    report_error_i8_4::<31, *mut basic_string<i8>, *mut basic_string<i8>>(
                        rt::literal(b"Type not allowed as bitfield: \0"),
                        &raw mut (*(*field).name_and_type.name).value,
                    );
                    return rt::nothing();
                };
            }
            // Compute the maximum number of bits that could be used for a field of this
            // type. Booleans are a special case, not included in SizeOf, because their
            // runtime size is 32 bits but they should only occupy 1 bit as a bitfield.
            let field_type_size: usize = if ((**(field_type as *const *const TypeVtable)).is_subtype_of)(
                field_type,
                rt::ok!(TypeOracle::get_bool_type()),
            ) {
                1
            } else {
                rt::local!(opt_field_type_size, optional_2<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>);
                rt::ok!(size_of_(opt_field_type_size, field_type));
                let _opt_field_type_size = rt::guard(opt_field_type_size);
                if !OptionalStorageBaseUsizeTuple::has_value_2(
                    &raw const (*opt_field_type_size).base.base.base.base.base,
                ) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        {
                            report_error_i8_4::<23, *mut basic_string<i8>, basic_string<i8>>(
                                rt::literal(b"Size unknown for type \0"),
                                {
                                    rt::ok!(Type::to_string(t.p(), field_type));
                                    t.live()
                                },
                            );
                            return rt::nothing();
                        }
                    }
                }
                8usize.wrapping_mul(*get_0_tuple_ref::<usize, basic_string<i8>>(optional_2::<
                    TupleStringBasicStringUsize,
                    OptionalMoveBaseUsizeTuple,
                >::deref_mut(
                    opt_field_type_size
                )))
            };
            if (*field).num_bits < 1 || (*field).num_bits as usize > field_type_size {
                {
                    report_error_i8_4::<28, *mut basic_string<i8>, *mut basic_string<i8>>(
                        rt::literal(b"Invalid number of bits for \0"),
                        &raw mut (*(*field).name_and_type.name).value,
                    );
                    return rt::nothing();
                };
            }
            offset = optional::<i32>::value_or(&raw const (*field).offset, &raw mut offset);
            if offset < 0 || (offset as usize).wrapping_add((*field).num_bits as usize) > size {
                {
                    report_error_i8_4::<29, *mut basic_string<i8>, *mut basic_string<i8>>(
                        rt::literal(b"Bitfield outside storage in \0"),
                        &raw mut (*(*decl).base.name).value,
                    );
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t, BitField);
                BitFieldStructType::register_field(type_, {
                    let v = t.p();
                    (*v).pos = (*(*field).name_and_type.name).base.pos;
                    <basic_string<i8>>::construct_copy(
                        &raw mut (*v).name_and_type.name,
                        &raw const (*(*field).name_and_type.name).value,
                    );
                    (*v).name_and_type.type_ = field_type;
                    (*v).offset = offset;
                    (*v).num_bits = (*field).num_bits;
                    t.live()
                });
            }
            offset = offset.wrapping_add((*field).num_bits);
        }
        type_
    }

    pub unsafe fn compute_type_struct_declaration(
        decl: *mut StructDeclaration,
        specialized_from: *mut OptionalGenericType,
    ) -> *const StructType {
        let struct_type: *mut StructType = {
            rt::temp!(t, OptionalGenericType);
            rt::ok!(TypeOracle::get_struct_type(decl, {
                OptionalGenericType::construct_copy(t.p(), specialized_from);
                t.live()
            }))
        };
        rt::local!(struct_namespace_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5::<Namespace>(
            struct_namespace_scope,
            AggregateType::nspace(struct_type as *const AggregateType),
        );
        let _struct_namespace_scope = rt::guard(struct_namespace_scope);
        rt::local!(decl_position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
            decl_position_activator,
            &raw mut (*(decl as *mut AstNode)).pos,
        );
        let _decl_position_activator = rt::guard(decl_position_activator);
        let mut offset: ResidueClass = ResidueClass::new(0, ResidueClass::MAX_MODULUS_LOG2);
        for field in rt::each(
            VectorStructFieldExpression::begin(&raw mut (*decl).fields).__i,
            VectorStructFieldExpression::end(&raw mut (*decl).fields).__i,
        ) {
            rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                position_activator,
                &raw mut (*(*field).name_and_type.type_).base.pos,
            );
            let _position_activator = rt::guard(position_activator);
            let field_type: *const Type = rt::ok!(Self::compute_type((*field).name_and_type.type_));
            if ((**(field_type as *const *const TypeVtable)).is_constexpr)(field_type) {
                {
                    report_error_i8_3::<15, *mut basic_string<i8>, 27, Type>(
                        rt::literal(b"struct field \"\0"),
                        &raw mut (*(*field).name_and_type.name).value,
                        rt::literal(b"\" carries constexpr type \"\0"),
                        field_type,
                        rt::literal(b"\"\0"),
                    );
                    return rt::nothing();
                };
            }
            let mut f = rt::room!(Field);
            {
                f.pos = (*(*field).name_and_type.name).base.pos;
                f.aggregate = struct_type as *const AggregateType;
                f.index = optional::<ClassFieldIndexInfo>::from_nullopt_t(NULLOPT);
                <basic_string<i8>>::construct_copy(
                    &raw mut f.name_and_type.name,
                    &raw const (*(*field).name_and_type.name).value,
                );
                f.name_and_type.type_ = field_type;

                f.offset = ResidueClass::single_value(&raw const offset);
                f.custom_weak_marking = false;
                f.const_qualified = (*field).const_qualified;
                f.index_is_constant = false;
                f.synchronization = FieldSynchronization::None;
            }
            let _f = rt::guard(&raw mut f);
            rt::local!(optional_size, optional_2<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>);
            rt::ok!(size_of_(optional_size, f.name_and_type.type_));
            let _optional_size = rt::guard(optional_size);
            {
                rt::temp!(t, Field);
                AggregateType::register_field(struct_type as *mut AggregateType, {
                    Field::construct_copy(t.p(), &raw const f);
                    t.live()
                });
            }
            // Offsets are assigned based on an assumption of no space between members.
            // This might lead to invalid alignment in some cases, but most structs are
            // never actually packed in memory together (they just represent a batch of
            // CSA TNode values that should be passed around together). For any struct
            // that is used as a class field, we verify its offsets when setting up the
            // class type.
            if OptionalStorageBaseUsizeTuple::has_value_2(&raw const (*optional_size).base.base.base.base.base) {
                let mut field_size: usize = 0;
                tuple_2::<*mut usize, *const __ignore_type>::assign_usize(
                    &mut tie::<*mut usize, *const __ignore_type>(&raw mut field_size, IGNORE_STATIC.p()),
                    optional_2::<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>::deref_mut(optional_size),
                );
                ResidueClass::add_assign(
                    &raw mut offset,
                    &ResidueClass::new(field_size, ResidueClass::MAX_MODULUS_LOG2),
                );
            } else {
                // Structs may contain fields that aren't representable in packed form. If
                // so, the offset of subsequent fields are marked as invalid.
                offset = ResidueClass::unknown();
            }
        }
        struct_type
    }

    pub unsafe fn compute_type_class_declaration(
        decl: *mut ClassDeclaration,
        specialized_from: *mut OptionalGenericType,
    ) -> *const ClassType {
        // TODO(sigurds): Remove this hack by introducing a declarable for classes.
        let alias: *const TypeAlias = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, QualifiedName);
            rt::ok!(Declarations::lookup_type_alias({
                QualifiedName::construct(t_2.p(), {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*(*decl).base.name).value);
                    t.live()
                });
                t_2.live()
            }))
        };
        let flags = (*decl).flags;
        let is_shape = bitand_4::<ClassFlag, i32>(flags, ClassFlag::IsShape).to_i32() != 0;
        rt::local!(generates, basic_string<i8>);
        <basic_string<i8>>::construct_copy(generates, &raw const (*(*decl).base.name).value);
        let _generates = rt::guard(generates);
        let super_type: *const Type = rt::ok!(Self::compute_type((*decl).super_));
        if is_shape {
            if bitand_4::<ClassFlag, i32>(flags, ClassFlag::Extern).not_2() {
                {
                    report_error::<*const [i8; 56], *const [i8; 56]>(rt::literal(
                        b"Shapes must be extern, add \"extern\" to the declaration.\0",
                    ));
                    return rt::nothing();
                };
            }
            if bitand_4::<ClassFlag, i32>(flags, ClassFlag::UndefinedLayout).to_i32() != 0 {
                {
                    report_error::<*const [i8; 36], *const [i8; 36]>(rt::literal(
                        b"Shapes need to define their layout.\0",
                    ));
                    return rt::nothing();
                };
            }
            let super_class: *const ClassType = ClassType::dynamic_cast_2(super_type as *const TypeBase);
            if super_class.is_null()
                || !Type::is_subtype_of(super_class as *const Type, rt::ok!(TypeOracle::get_js_object_type()))
            {
                {
                    rt::temp!(t, MessageBuilder);
                    {
                        MessageBuilder::throw({
                            rt::ok!(error_5::<[i8; 37], Type>(
                                t.p(),
                                rt::literal(b"Shapes need to extend a subclass of \0"),
                                rt::ok!(TypeOracle::get_js_object_type())
                            ));
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            // Shapes use their super class in CSA code since they have incomplete
            // support for type-checks on the C++ side.
            <basic_string<i8>>::assign_str_str_2(generates, AggregateType::name(super_class as *const AggregateType));
        }
        if super_type != rt::ok!(TypeOracle::get_strong_tagged_type()) {
            let super_class: *const ClassType = ClassType::dynamic_cast_2(super_type as *const TypeBase);
            if super_class.is_null() {
                {
                    report_error_i8_5::<8, *mut basic_string<i8>, 63, *mut basic_string<i8>>(
                        rt::literal(b"class \"\0"),
                        &raw mut (*(*decl).base.name).value,
                        rt::literal(b"\" must extend either StrongTagged or an already declared class\0"),
                    );
                    return rt::nothing();
                };
            }
            if ClassType::has_undefined_layout(super_class)
                && bitand_4::<ClassFlag, i32>(flags, ClassFlag::UndefinedLayout).not_2()
            {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_i8_6::<8, *mut basic_string<i8>, 56, *mut basic_string<i8>>(
                                t.p(),
                                rt::literal(b"Class \"\0"),
                                &raw mut (*(*decl).base.name).value,
                                rt::literal(b"\" defines its layout but extends a class which does not\0"),
                            );
                            t.live()
                        },
                        (*(decl as *mut AstNode)).pos,
                    );
                }
            }
            if bitand_4::<ClassFlag, i32>(flags, ClassFlag::Export).to_i32() != 0
                && !(ClassType::should_export(super_class) || ClassType::is_extern(super_class))
            {
                {
                    rt::temp!(t, MessageBuilder);
                    error_i8_6::<21, *mut *mut Identifier, 49, *mut *mut Identifier>(
                        t.p(),
                        rt::literal(b"cannot export class \0"),
                        &raw mut (*decl).base.name,
                        rt::literal(b" because superclass is neither @export or extern\0"),
                    );
                    t.live();
                }
            }
        }
        if bitand_4::<ClassFlag, i32>(flags, ClassFlag::Export).to_i32() != 0
            && bitand_4::<ClassFlag, i32>(flags, ClassFlag::UndefinedLayout).to_i32() != 0
        {
            {
                rt::temp!(t, MessageBuilder);
                error_i8_6::<8, *mut basic_string<i8>, 41, *mut basic_string<i8>>(
                    t.p(),
                    rt::literal(b"Class \"\0"),
                    &raw mut (*(*decl).base.name).value,
                    rt::literal(b"\" requires a layout but doesn't have one\0"),
                );
                t.live();
            }
        }
        if bitand_4::<ClassFlag, i32>(flags, ClassFlag::Extern).to_i32() != 0 {
            if OptionalStringBasicString::to_bool(&raw const (*decl).generates) {
                rt::local!(explicit_generates, basic_string<i8>);
                {
                    rt::temp!(t, OptionalStringBasicString);
                    compute_generates_type(explicit_generates, {
                        OptionalStringBasicString::construct_copy(t.p(), &raw const (*decl).generates);
                        t.live()
                    });
                }
                let _explicit_generates = rt::guard(explicit_generates);
                if eq(explicit_generates, generates) {
                    {
                        rt::temp!(t, MessageBuilder);
                        lint::<42>(
                            t.p(),
                            rt::literal(b"Unnecessary 'generates' clause for class \0"),
                            &raw mut (*(*decl).base.name).value,
                        );
                        t.live();
                    }
                }
                <basic_string<i8>>::assign_str_str_2(generates, explicit_generates);
            }
            if bitand_4::<ClassFlag, i32>(flags, ClassFlag::Export).to_i32() != 0 {
                {
                    rt::temp!(t, MessageBuilder);
                    error::<*const [i8; 44], *const [i8; 44]>(
                        t.p(),
                        rt::literal(b"cannot export a class that is marked extern\0"),
                    );
                    t.live();
                }
            }
        } else {
            if OptionalStringBasicString::to_bool(&raw const (*decl).generates) {
                {
                    report_error::<*const [i8; 50], *const [i8; 50]>(rt::literal(
                        b"Only extern classes can specify a generated type.\0",
                    ));
                    return rt::nothing();
                };
            }
            if super_type != rt::ok!(TypeOracle::get_strong_tagged_type()) {
                if bitand_4::<ClassFlag, i32>(flags, ClassFlag::UndefinedLayout).to_i32() != 0 {
                    {
                        rt::temp!(t, MessageBuilder);
                        error::<*const [i8; 47], *const [i8; 47]>(
                            t.p(),
                            rt::literal(b"non-external classes must have defined layouts\0"),
                        );
                        t.live();
                    }
                }
            }
        }
        if bitand_4::<ClassFlag, i32>(flags, ClassFlag::Extern).not_2()
            && bitand_4::<ClassFlag, i32>(flags, ClassFlag::HasSameInstanceTypeAsParent).to_i32() != 0
        {
            {
                rt::temp!(t, MessageBuilder);
                error::<*const [i8; 66], *const [i8; 66]>(
                    t.p(),
                    rt::literal(b"non-extern Torque-defined classes must have unique instance types\0"),
                );
                t.live();
            }
        }
        if bitand_4::<ClassFlag, i32>(flags, ClassFlag::HasSameInstanceTypeAsParent).to_i32() != 0
            && !(bitand_4::<ClassFlag, i32>(flags, ClassFlag::DoNotGenerateCast).to_i32() != 0
                || bitand_4::<ClassFlag, i32>(flags, ClassFlag::IsShape).to_i32() != 0)
        {
            {
                rt::temp!(t, MessageBuilder);
                error::<*const [i8; 83], *const [i8; 83]>(
                    t.p(),
                    rt::literal(
                        b"classes that inherit their instance type must be annotated with @doNotGenerateCast\0",
                    ),
                );
                t.live();
            }
        }
        TypeOracle::get_class_type(super_type, &raw const (*(*decl).base.name).value, flags, generates, decl, alias)
    }

    pub unsafe fn compute_type(type_expression: *mut TypeExpression) -> *const Type {
        let basic: *mut BasicTypeExpression = BasicTypeExpression::dynamic_cast(type_expression as *mut AstNode);
        if !basic.is_null() {
            rt::local!(qualified_name, QualifiedName);
            {
                rt::temp!(t, VectorStringAllocator);
                rt::temp!(t_2, basic_string<i8>);
                QualifiedName::construct_with_namespace_qualification(
                    qualified_name,
                    {
                        VectorStringAllocator::construct_copy_3(t.p(), &raw const (*basic).namespace_qualification);
                        t.live()
                    },
                    {
                        <basic_string<i8>>::construct_copy(t_2.p(), &raw const (*(*basic).name).value);
                        t_2.live()
                    },
                );
            }
            let _qualified_name = rt::guard(qualified_name);
            let args = &raw mut (*basic).generic_arguments;
            let type_: *const Type;
            let pos: SourcePosition;
            if VectorTypeExpression::empty(args) {
                let alias: *const TypeAlias = rt::ok!(Declarations::lookup_type_alias(qualified_name));
                type_ = rt::ok!(TypeAlias::type_(alias));
                pos = TypeAlias::get_declaration_position(alias);
                if GlobalContext::collect_kythe_data() {
                    if Declarable::is_user_defined(alias as *const Declarable) {
                        KytheData::add_type_use((*(*basic).name).base.pos, alias as *const Declarable);
                    }
                }
            } else {
                let generic_type: *mut GenericType = rt::ok!(Declarations::lookup_unique_generic_type(qualified_name));
                {
                    rt::temp!(t, VectorTypePtrAllocator);
                    type_ = rt::ok!(TypeOracle::get_generic_type_instance(generic_type, {
                        rt::ok!(Self::compute_type_vector(t.p(), args));
                        t.live()
                    }));
                }
                pos = (*(*GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration>::declaration(
                    generic_type as *const GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration>,
                ))
                .name)
                    .base
                    .pos;
                if GlobalContext::collect_kythe_data() {
                    KytheData::add_type_use((*(*basic).name).base.pos, generic_type as *const Declarable);
                }
            }
            if GlobalContext::collect_language_server_data() {
                LanguageServerData::add_definition((*type_expression).base.pos, pos);
            }
            return type_;
        }
        let union_type: *mut UnionTypeExpression = UnionTypeExpression::dynamic_cast(type_expression as *mut AstNode);
        if !union_type.is_null() {
            return rt::ok!(TypeOracle::get_union_type_type(
                rt::ok!(Self::compute_type((*union_type).a)),
                rt::ok!(Self::compute_type((*union_type).b))
            ));
        }
        let function_type_exp: *mut FunctionTypeExpression =
            FunctionTypeExpression::dynamic_cast(type_expression as *mut AstNode);
        if !function_type_exp.is_null() {
            rt::scoped!(VectorTypePtrAllocator, argument_types = VectorTypePtrAllocator::new());
            for type_exp in rt::values(
                VectorTypeExpression::begin(&raw mut (*function_type_exp).parameters).__i,
                VectorTypeExpression::end(&raw mut (*function_type_exp).parameters).__i,
            ) {
                VectorTypePtrAllocator::push_back_move_move_5(
                    &raw mut argument_types,
                    rt::ok!(Self::compute_type(type_exp)),
                );
            }
            return rt::ok!(TypeOracle::get_builtin_pointer_type(
                &mut rt::scoped(VectorTypePtrAllocator::new_move(&raw mut argument_types)).0,
                rt::ok!(Self::compute_type((*function_type_exp).return_type))
            )) as *const Type;
        }
        let precomputed: *mut PrecomputedTypeExpression =
            PrecomputedTypeExpression::cast(type_expression as *mut AstNode);
        (*precomputed).type_
    }

    pub unsafe fn make_signature(ret: *mut Signature, declaration: *const CallableDeclaration) {
        rt::scoped!(VectorLabelDeclaration, definition_vector = VectorLabelDeclaration::new());
        for label in rt::each(
            VectorLabelAndTypes::begin_const(&raw const (*declaration).labels).__i,
            VectorLabelAndTypes::end_const(&raw const (*declaration).labels).__i,
        ) {
            let mut def = rt::room!(LabelDeclaration);
            def.name = (*label).name;
            rt::ok!(Self::compute_type_vector(&raw mut def.types, &raw const (*label).types));
            let _def = rt::guard(&raw mut def);
            VectorLabelDeclaration::push_back_8(&raw mut definition_vector, &raw const def);
        }
        rt::scoped!(OptionalStringBasicString, arguments_variable = OptionalStringBasicString::new());
        if (*declaration).parameters.has_varargs {
            OptionalStringBasicString::assign_v_3::<*const basic_string<i8>>(
                &raw mut arguments_variable,
                &raw const (*declaration).parameters.arguments_variable,
            );
        }
        {
            rt::temp!(t, VectorIdentifier_2);
            rt::temp!(t_2, OptionalStringBasicString);
            rt::temp!(t_3, ParameterTypes);
            rt::temp!(t_4, VectorLabelDeclaration);
            Signature::construct_with_n(
                ret,
                {
                    VectorIdentifier_2::construct_copy_2(t.p(), &raw const (*declaration).parameters.names);
                    t.live()
                },
                {
                    OptionalStringBasicString::construct_copy(t_2.p(), &raw const arguments_variable);
                    t_2.live()
                },
                {
                    let v = t_3.p();
                    rt::ok!(Self::compute_type_vector(&raw mut (*v).types, &raw const (*declaration).parameters.types));
                    (*v).var_args = (*declaration).parameters.has_varargs;
                    t_3.live()
                },
                (*declaration).parameters.implicit_count,
                rt::ok!(Self::compute_type((*declaration).return_type)),
                {
                    VectorLabelDeclaration::construct_copy_3(t_4.p(), &raw const definition_vector);
                    t_4.live()
                },
                (*declaration).transitioning,
            );
        }
        let _result = rt::guard(ret);
        core::mem::forget(_result);
    }

    pub unsafe fn visit_class_fields_and_methods(
        class_type: *mut ClassType,
        class_declaration: *const ClassDeclaration,
    ) {
        let super_class: *const ClassType = ClassType::get_super_class(class_type);
        let mut class_offset: ResidueClass = ResidueClass::new(0, ResidueClass::MAX_MODULUS_LOG2);
        let mut header_size: usize = 0;
        if !super_class.is_null() {
            class_offset = rt::ok!(ClassType::size(super_class));
            header_size = rt::ok!(ClassType::header_size(super_class));
        }
        for field_expression in rt::each(
            VectorClassFieldExpression::begin_const(&raw const (*class_declaration).fields).__i,
            VectorClassFieldExpression::end_const(&raw const (*class_declaration).fields).__i,
        ) {
            rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                position_activator,
                &raw mut (*(*field_expression).name_and_type.type_).base.pos,
            );
            let _position_activator = rt::guard(position_activator);
            let field_type: *const Type = rt::ok!(Self::compute_type((*field_expression).name_and_type.type_));
            if ClassType::is_shape(class_type) {
                if !((**(field_type as *const *const TypeVtable)).is_subtype_of)(
                    field_type,
                    rt::ok!(TypeOracle::get_object_type()),
                ) {
                    {
                        report_error_5::<[i8; 70], Type>(
                            rt::literal(b"in-object properties only support subtypes of Object, but found type \0"),
                            field_type,
                        );
                        return rt::nothing();
                    };
                }
                if (*field_expression).custom_weak_marking {
                    {
                        report_error::<*const [i8; 51], *const [i8; 51]>(rt::literal(
                            b"in-object properties cannot use @customWeakMarking\0",
                        ));
                        return rt::nothing();
                    };
                }
            }
            let mut array_length = (*field_expression).index;
            let mut index_is_constant = false;
            if optional::<ClassFieldIndexInfo>::to_bool_2(&raw const array_length) {
                if !IntegerLiteralExpression::dynamic_cast(
                    (*optional::<ClassFieldIndexInfo>::arrow_mut(&raw mut array_length)).expr as *mut AstNode,
                )
                .is_null()
                {
                    index_is_constant = true;
                } else {
                    let identifier: *mut IdentifierExpression = IdentifierExpression::dynamic_cast(
                        (*optional::<ClassFieldIndexInfo>::arrow_mut(&raw mut array_length)).expr as *mut AstNode,
                    );
                    if !identifier.is_null() {
                        rt::local!(qualified_name, QualifiedName);
                        {
                            rt::temp!(t, VectorStringAllocator);
                            rt::temp!(t_2, basic_string<i8>);
                            QualifiedName::construct_with_namespace_qualification(
                                qualified_name,
                                {
                                    VectorStringAllocator::construct_copy_3(
                                        t.p(),
                                        &raw const (*identifier).namespace_qualification,
                                    );
                                    t.live()
                                },
                                {
                                    <basic_string<i8>>::construct_copy(t_2.p(), &raw const (*(*identifier).name).value);
                                    t_2.live()
                                },
                            );
                        }
                        let _qualified_name = rt::guard(qualified_name);
                        let mut values = rt::room!(VectorValuePtrAllocator);
                        rt::ok!(Declarations::try_lookup_2::<Value>(&raw mut values, qualified_name));
                        let _values = rt::guard(&raw mut values);
                        if VectorValuePtrAllocator::size(&raw const values) == 1
                            && (Declarable::is_namespace_constant(
                                *VectorValuePtrAllocator::index(&raw mut values, 0) as *const Declarable
                            ) || Declarable::is_extern_constant(
                                *VectorValuePtrAllocator::index(&raw mut values, 0) as *const Declarable,
                            ))
                        {
                            index_is_constant = true;
                        }
                    }
                }
            }
            let field: *const Field = {
                rt::temp!(t, Field);
                ClassType::register_field(class_type, {
                    {
                        let v = t.p();
                        (*v).pos = (*(*field_expression).name_and_type.name).base.pos;
                        (*v).aggregate = class_type as *const AggregateType;
                        (*v).index = array_length;
                        <basic_string<i8>>::construct_copy(
                            &raw mut (*v).name_and_type.name,
                            &raw const (*(*field_expression).name_and_type.name).value,
                        );
                        (*v).name_and_type.type_ = field_type;

                        (*v).offset = ResidueClass::single_value(&raw const class_offset);
                        (*v).custom_weak_marking = (*field_expression).custom_weak_marking;
                        (*v).const_qualified = (*field_expression).const_qualified;
                        (*v).index_is_constant = index_is_constant;
                        (*v).synchronization = (*field_expression).synchronization;
                    }
                    t.live()
                })
            };
            let mut field_size: ResidueClass = {
                rt::temp!(t, TupleStringBasicStringUsize);
                ResidueClass::new(
                    *get_move::<usize, basic_string<i8>>({
                        rt::ok!(Field::get_field_size_information(t.p(), field));
                        t.live()
                    }),
                    ResidueClass::MAX_MODULUS_LOG2,
                )
            };
            if optional::<ClassFieldIndexInfo>::to_bool_2(&raw const (*field).index) {
                // Validate that a value at any index in a packed array is aligned
                // correctly, since it is possible to define a struct whose size is not a
                // multiple of its alignment.
                rt::ok!(Field::validate_alignment(
                    field,
                    add(&raw const class_offset, &mul(&raw const field_size, &ResidueClass::unknown()))
                ));
                let literal: *mut IntegerLiteralExpression = IntegerLiteralExpression::dynamic_cast(
                    (*optional::<ClassFieldIndexInfo>::arrow(&raw const (*field).index)).expr as *mut AstNode,
                );
                if !literal.is_null() {
                    let mut value: optional<usize> = (*literal).value.try_to_usize();
                    if value.to_bool() {
                        ResidueClass::mul_assign(
                            &raw mut field_size,
                            &ResidueClass::new(
                                *optional::<usize>::deref_mut(&raw mut value),
                                ResidueClass::MAX_MODULUS_LOG2,
                            ),
                        );
                    } else {
                        {
                            rt::temp!(t, MessageBuilder);
                            MessageBuilder::position(
                                {
                                    error::<*const [i8; 24], *const [i8; 24]>(
                                        t.p(),
                                        rt::literal(b"Not a valid field index\0"),
                                    );
                                    t.live()
                                },
                                (*field).pos,
                            );
                        }
                    }
                } else {
                    ResidueClass::mul_assign(&raw mut field_size, &ResidueClass::unknown());
                }
            }
            rt::ok!(Field::validate_alignment(field, class_offset));
            ResidueClass::add_assign(&raw mut class_offset, &raw const field_size);
            // In-object properties are not considered part of the header.
            if ResidueClass::single_value(&raw const class_offset).to_bool() && !ClassType::is_shape(class_type) {
                header_size = *optional::<usize>::deref_mut_3(&mut ResidueClass::single_value(&raw const class_offset));
            }
            if !optional::<ClassFieldIndexInfo>::to_bool_2(&raw const (*field).index)
                && !ResidueClass::single_value(&raw const class_offset).to_bool()
            {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error::<*const [i8; 51], *const [i8; 51]>(
                                t.p(),
                                rt::literal(b"Indexed fields have to be at the end of the object\0"),
                            );
                            t.live()
                        },
                        (*field).pos,
                    );
                }
            }
        }
        (*class_type).header_size = header_size;
        (*class_type).size = class_offset;
        rt::ok!(ClassType::generate_accessors(class_type));
        rt::ok!(declare_methods(class_type as *mut AggregateType, &raw const (*class_declaration).methods));
    }

    pub unsafe fn visit_struct_methods(struct_type: *mut StructType, struct_declaration: *const StructDeclaration) {
        rt::ok!(declare_methods(struct_type as *mut AggregateType, &raw const (*struct_declaration).methods));
    }

    /// Can return either StructType or BitFieldStructType, since they can both be
    /// used in struct expressions like `MyStruct{ a: 0, b: foo }`
    pub unsafe fn compute_type_for_struct_expression(
        type_expression: *mut TypeExpression,
        term_argument_types: *const VectorTypePtrAllocator,
    ) -> *const Type {
        let basic: *mut BasicTypeExpression = BasicTypeExpression::dynamic_cast(type_expression as *mut AstNode);
        if basic.is_null() {
            {
                report_error::<*const [i8; 51], *const [i8; 51]>(rt::literal(
                    b"expected basic type expression referring to struct\0",
                ));
                return rt::nothing();
            };
        }
        rt::local!(qualified_name, QualifiedName);
        {
            rt::temp!(t, VectorStringAllocator);
            rt::temp!(t_2, basic_string<i8>);
            QualifiedName::construct_with_namespace_qualification(
                qualified_name,
                {
                    VectorStringAllocator::construct_copy_3(t.p(), &raw const (*basic).namespace_qualification);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_copy(t_2.p(), &raw const (*(*basic).name).value);
                    t_2.live()
                },
            );
        }
        let _qualified_name = rt::guard(qualified_name);
        let mut maybe_generic_type: optional<*mut GenericType> =
            rt::ok!(Declarations::try_lookup_generic_type(qualified_name));
        let decl: *mut StructDeclaration = if maybe_generic_type.to_bool() {
            StructDeclaration::dynamic_cast(
                &raw mut (*GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration>::declaration(
                    *optional::<*mut GenericType>::deref_mut(&raw mut maybe_generic_type)
                        as *const GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration>,
                ))
                .base
                .base,
            )
        } else {
            std::ptr::null_mut::<StructDeclaration>()
        };
        // Compute types of non-generic structs as usual
        if !(maybe_generic_type.to_bool() && !decl.is_null()) {
            let type_: *const Type = rt::ok!(Self::compute_type(type_expression));
            if !TypeBase::is_struct_type(type_ as *const TypeBase)
                && !TypeBase::is_bit_field_struct_type(type_ as *const TypeBase)
            {
                {
                    report_error_5::<Type, [i8; 55]>(
                        type_,
                        rt::literal(b" is not a struct or bitfield struct, but used like one\0"),
                    );
                    return rt::nothing();
                };
            }
            return type_;
        }
        let generic_type = *optional::<*mut GenericType>::deref_mut(&raw mut maybe_generic_type);
        let mut explicit_type_arguments = rt::room!(VectorTypePtrAllocator);
        rt::ok!(Self::compute_type_vector(&raw mut explicit_type_arguments, &raw const (*basic).generic_arguments));
        let _explicit_type_arguments = rt::guard(&raw mut explicit_type_arguments);
        rt::scoped!(VectorTypeExpression, term_parameters = VectorTypeExpression::new());
        let fields = &raw mut (*decl).fields;
        VectorTypeExpression::reserve_4(&raw mut term_parameters, VectorStructFieldExpression::size(fields));
        for field in
            rt::each(VectorStructFieldExpression::begin(fields).__i, VectorStructFieldExpression::end(fields).__i)
        {
            VectorTypeExpression::push_back_4(&raw mut term_parameters, (*field).name_and_type.type_);
        }
        rt::local!(generic_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_6(
            generic_scope,
            Declarable::parent_scope(generic_type as *const Declarable),
        );
        let _generic_scope = rt::guard(generic_scope);
        rt::local!(inference, TypeArgumentInference);
        {
            rt::temp!(t, VectorTypePtrOptionalAllocator);
            rt::ok!(TypeArgumentInference::construct(
                inference,
                GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration>::generic_parameters(
                    generic_type as *const GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration>
                ),
                &raw const explicit_type_arguments,
                &raw const term_parameters,
                {
                    transform_vector(t.p(), term_argument_types);
                    t.live()
                }
            ));
        }
        let _inference = rt::guard(inference);
        if TypeArgumentInference::has_failed(inference) {
            {
                report_error_4::<43, *mut *mut Identifier, 18, *const basic_string<i8>, *const basic_string<i8>>(
                    rt::literal(b"failed to infer type arguments for struct \0"),
                    &raw mut (*basic).name,
                    rt::literal(b" initialization: \0"),
                    TypeArgumentInference::get_failure_reason(inference),
                );
                return rt::nothing();
            };
        }
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::add_definition(
                (*type_expression).base.pos,
                (*(*GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration>::declaration(
                    generic_type as *const GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration>,
                ))
                .name)
                    .base
                    .pos,
            );
        }
        {
            rt::temp!(t, VectorTypePtrAllocator);
            StructType::cast(rt::ok!(TypeOracle::get_generic_type_instance(generic_type, {
                TypeArgumentInference::get_result(t.p(), inference);
                t.live()
            })) as *const TypeBase) as *const Type
        }
    }
}
