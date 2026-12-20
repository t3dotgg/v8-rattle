// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/type-visitor.cc, src/torque/type-visitor.h

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    MaybeSpecializationKey, __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_string_0,
    __optional_move_base_tuple_usize_string_0, __optional_storage_base_SpecializationKey_GenericType,
    __optional_storage_base_tuple_usize_string,
};
use crate::lib::__tuple::ignore::ignore_;
use crate::lib::__vector::vector::{
    GenericParameters, LabelAndTypesVector, LabelDeclarationVector, __Cr_vector_Identifier_ptr_91199,
    vector_BitFieldDeclaration, vector_ClassFieldExpression, vector_Declaration_ptr, vector_StructFieldExpression,
    vector_TypeExpression_ptr, vector_Value_ptr, vector_const_Type_ptr, vector_optional_const_Type_ptr, vector_string,
};
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::tuple::{tie_usize_ref___ignore_type_ref_1142, tuple_usize_ref___ignore_type_ref, tuple_usize_string};
use crate::src::base::contextual::{ContextualVariable, ContextualVariable_Scope};
use crate::src::base::flags::base_op_and_T_T_10d27;
use crate::src::base::logging::{FatalNoSecurityImpact, kUnimplementedCodeMessage};
use crate::src::torque::ast::{
    AbstractTypeDeclaration, AstNode, BasicTypeExpression, BitFieldStructDeclaration, CallableDeclaration,
    ClassDeclaration, ClassFieldIndexInfo, FunctionTypeExpression, GenericTypeDeclaration, Identifier,
    IdentifierExpression, IntegerLiteralExpression, MakeNode_Identifier_const_i8_ptr, PrecomputedTypeExpression,
    Statement, StructDeclaration, TorqueMacroDeclaration, TypeAliasDeclaration, TypeDeclaration, TypeExpression,
    UnionTypeExpression, ast_node_kind, kThisParameterName,
};
use crate::src::torque::constants::{GetNonConstexprName, class_flag, field_synchronization};
use crate::src::torque::copies::lib::tuple::{get_0_usize_string, get_0_usize_string_1102};
use crate::src::torque::declarable::{
    Callable, CurrentScope, Declarable, GenericDeclarable, GenericType, Method, Namespace, QualifiedName, Scope,
    SpecializationRequester, TypeAlias,
};
use crate::src::torque::declarations::Declarations;
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition};
use crate::src::torque::type_inference::TypeArgumentInference;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AbstractType, AggregateType, BitField, BitFieldStructType, ClassType, Field, IsAllowedAsBitField,
    IsAnyUnsignedInteger, LabelDeclaration, ParameterTypes, Signature, SizeOf, StructType, Type, TypeBase, Type_vtable,
};
use crate::src::torque::utils::{
    Error_i8_array_ref_80, Error_i8_array_ref_Identifier_ptr_ref_i8_array_ref_80, Error_i8_array_ref_Type_ref_80,
    Lint_i8_array_ref_string_ref_84, MessageBuilder, ReportError, ReportError_Type_ref_i8_array_ref,
    ReportError_i8_array_ref_7f9b, ReportError_i8_array_ref_Type_ref_95, ReportError_i8_array_ref_a0d5,
    ReportError_i8_array_ref_ee7d, ResidueClass, TransformVector_204f, op_add, op_mul,
    torque_Error_i8_array_ref_string_ref_i8_array_ref_80_a32d1, torque_ReportError_i8_array_ref_string_ref_95_9c839,
    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_95_18edb,
};

impl TypeVisitor {
    pub unsafe fn ComputeType_TypeDeclaration_ptr(
        decl: *mut TypeDeclaration,
        specialized_from: *mut MaybeSpecializationKey,
        specialization_requester: *mut Scope,
    ) -> *const Type {
        let requester_position = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Get_1eb56();
        rt::local!(scope, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
        ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
            scope,
            &raw mut (*decl).base.base.pos,
        );
        let _scope = rt::guard(scope);
        let mut current_scope = *ContextualVariable::<CurrentScope, *mut Scope>::base_Get_20bd7();
        if MaybeSpecializationKey::__Cr_to_bool_const_a5a8d(specialized_from) {
            current_scope = TypeOracle::CreateGenericTypeInstantiationNamespace() as *mut Scope;
            {
                rt::temp!(t_3, MaybeSpecializationKey);
                rt::temp!(t_2, string);
                rt::temp!(t_1, SpecializationRequester);
                Scope::SetSpecializationRequester(current_scope, {
                    SpecializationRequester::ctor_SourcePosition(
                        t_1.p(),
                        requester_position,
                        specialization_requester,
                        {
                            rt::ok!(Type::ComputeName(t_2.p(), &raw const (*(*decl).name).value, {
                                MaybeSpecializationKey::ctor_MaybeSpecializationKey_ref(t_3.p(), specialized_from);
                                t_3.live()
                            }));
                            t_2.live()
                        },
                    );
                    t_1.live()
                });
            }
        }
        rt::local!(new_current_scope_scope, ContextualVariable_Scope<CurrentScope, *mut Scope>);
        ContextualVariable_Scope::<CurrentScope, *mut Scope>::ctor_Scope_ptr_ref(
            new_current_scope_scope,
            current_scope,
        );
        let _new_current_scope_scope = rt::guard(new_current_scope_scope);
        if MaybeSpecializationKey::__Cr_to_bool_const_a5a8d(specialized_from) {
            let params: *const GenericParameters =
                GenericDeclarable::<*const Type, *mut GenericTypeDeclaration>::torque_generic_parameters_const_044e0(
                    (*MaybeSpecializationKey::__Cr_op_arrow_85e75(specialized_from)).generic
                        as *const GenericDeclarable<*const Type, *mut GenericTypeDeclaration>,
                );
            let mut arg_types_iterator: __wrap_iter<*mut *const Type> = vector_const_Type_ptr::begin(
                &raw mut (*MaybeSpecializationKey::__Cr_op_arrow_85e75(specialized_from)).specialized_types,
            );
            for param in
                rt::values(GenericParameters::begin_const(params).__i_, GenericParameters::end_const(params).__i_)
            {
                let alias: *mut TypeAlias =
                    rt::ok!(Declarations::DeclareType(param.name, *arg_types_iterator.op_deref()));
                Declarable::SetIsUserDefined(alias as *mut Declarable, false);
                __wrap_iter::<*mut *const Type>::__Cr_op_post_inc_i32_623ed(&raw mut arg_types_iterator, 0);
            }
        }
        match (*decl).base.base.kind {
            ast_node_kind::kAbstractTypeDeclaration => {
                rt::temp!(t_4, MaybeSpecializationKey);
                rt::ok!(Self::ComputeType_AbstractTypeDeclaration_ptr(
                    AbstractTypeDeclaration::cast(&raw mut (*decl).base.base),
                    {
                        MaybeSpecializationKey::ctor_MaybeSpecializationKey_ref(t_4.p(), specialized_from);
                        t_4.live()
                    }
                )) as *const Type
            }
            ast_node_kind::kTypeAliasDeclaration => {
                rt::temp!(t_5, MaybeSpecializationKey);
                rt::ok!(Self::ComputeType_TypeAliasDeclaration_ptr(
                    TypeAliasDeclaration::cast(&raw mut (*decl).base.base),
                    {
                        MaybeSpecializationKey::ctor_MaybeSpecializationKey_ref(t_5.p(), specialized_from);
                        t_5.live()
                    }
                ))
            }
            ast_node_kind::kBitFieldStructDeclaration => {
                rt::temp!(t_6, MaybeSpecializationKey);
                rt::ok!(Self::ComputeType_BitFieldStructDeclaration_ptr(
                    BitFieldStructDeclaration::cast(&raw mut (*decl).base.base),
                    {
                        MaybeSpecializationKey::ctor_MaybeSpecializationKey_ref(t_6.p(), specialized_from);
                        t_6.live()
                    }
                )) as *const Type
            }
            ast_node_kind::kClassDeclaration => {
                rt::temp!(t_7, MaybeSpecializationKey);
                rt::ok!(Self::ComputeType_ClassDeclaration_ptr(ClassDeclaration::cast(&raw mut (*decl).base.base), {
                    MaybeSpecializationKey::ctor_MaybeSpecializationKey_ref(t_7.p(), specialized_from);
                    t_7.live()
                })) as *const Type
            }
            ast_node_kind::kStructDeclaration => {
                rt::temp!(t_8, MaybeSpecializationKey);
                rt::ok!(Self::ComputeType_StructDeclaration_ptr(StructDeclaration::cast(&raw mut (*decl).base.base), {
                    MaybeSpecializationKey::ctor_MaybeSpecializationKey_ref(t_8.p(), specialized_from);
                    t_8.live()
                })) as *const Type
            }
            _ => FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!()),
        }
    }

    pub unsafe fn ComputeType_TypeAliasDeclaration_ptr(
        decl: *mut TypeAliasDeclaration,
        specialized_from: *mut MaybeSpecializationKey,
    ) -> *const Type {
        let type_: *const Type = rt::ok!(Self::ComputeType((*decl).type_));
        {
            rt::temp!(t_1, string);
            Type::AddAlias(type_, {
                string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*(*decl).base.name).value);
                t_1.live()
            });
        }
        type_
    }
}

pub unsafe fn ComputeGeneratesType(
    ret: *mut string,
    opt_gen: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
) {
    if !__Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_to_bool_const_a5a8d(opt_gen) {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    string::__Cr_ctor_string_ref_366d5(
        ret,
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_deref_6c06b(opt_gen),
    );
}

impl TypeVisitor {
    pub unsafe fn ComputeType_AbstractTypeDeclaration_ptr(
        decl: *mut AbstractTypeDeclaration,
        specialized_from: *mut MaybeSpecializationKey,
    ) -> *const AbstractType {
        rt::local!(generates, string);
        {
            rt::temp!(t_1, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            ComputeGeneratesType(generates, {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_c1eb7(
                    t_1.p(),
                    &raw const (*decl).generates,
                );
                t_1.live()
            });
        }
        let _generates = rt::guard(generates);
        let mut parent_type: *const Type = std::ptr::null::<Type>();
        if (*decl).extends.__Cr_to_bool_const_b2e93() {
            parent_type = rt::ok!(Self::ComputeType(*__Cr_optional_15d95::<*mut TypeExpression>::__Cr_op_deref_67575(
                &raw mut (*decl).extends
            )));
            if TypeBase::IsUnionType(parent_type as *const TypeBase) {
                // UnionType::IsSupertypeOf requires that types can only extend from non-
                // union types in order to work correctly.
                {
                    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_95_18edb::<7, 29>(
                        c"type \"".as_ptr() as *const [i8; 7],
                        &raw mut (*(*decl).base.name).value,
                        c"\" cannot extend a type union".as_ptr() as *const [i8; 29],
                    );
                    return rt::nothing();
                };
            }
        }
        if AbstractTypeDeclaration::IsConstexpr(decl) && AbstractTypeDeclaration::IsTransient(decl) {
            {
                ReportError::<55>(c"cannot declare a transient type that is also constexpr".as_ptr() as *const [i8; 55]);
                return rt::nothing();
            };
        }
        let mut non_constexpr_version: *const Type = std::ptr::null::<Type>();
        if AbstractTypeDeclaration::IsConstexpr(decl) {
            rt::local!(non_constexpr_name, QualifiedName);
            {
                rt::temp!(t_2, string);
                QualifiedName::ctor(non_constexpr_name, {
                    GetNonConstexprName(t_2.p(), &raw const (*(*decl).base.name).value);
                    t_2.live()
                });
            }
            let _non_constexpr_name = rt::guard(non_constexpr_name);
            let mut type_: __Cr_optional_15d95<*const Type> = rt::ok!(Declarations::TryLookupType(non_constexpr_name));
            if type_.__Cr_to_bool_const_b2e93() {
                non_constexpr_version = *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_67575(&raw mut type_);
            }
        }
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, MaybeSpecializationKey);
            TypeOracle::GetAbstractType(
                parent_type,
                {
                    string::__Cr_ctor_string_ref_366d5(t_3.p(), &raw const (*(*decl).base.name).value);
                    t_3.live()
                },
                (*decl).flags,
                {
                    string::__Cr_ctor_string_ref_366d5(t_4.p(), generates);
                    t_4.live()
                },
                non_constexpr_version,
                {
                    MaybeSpecializationKey::ctor_MaybeSpecializationKey_ref(t_5.p(), specialized_from);
                    t_5.live()
                },
            )
        }
    }
}

pub unsafe fn DeclareMethods(container_type: *mut AggregateType, methods: *const vector_Declaration_ptr) {
    for declaration in
        rt::values(vector_Declaration_ptr::begin_const(methods).__i_, vector_Declaration_ptr::end_const(methods).__i_)
    {
        rt::local!(pos_scope, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
        ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
            pos_scope,
            &raw mut (*declaration).base.pos,
        );
        let _pos_scope = rt::guard(pos_scope);
        let method: *mut TorqueMacroDeclaration = TorqueMacroDeclaration::DynamicCast(declaration as *mut AstNode);
        rt::local!(signature, Signature);
        rt::ok!(TypeVisitor::MakeSignature(signature, method as *const CallableDeclaration));
        let _signature = rt::guard(signature);
        __Cr_vector_Identifier_ptr_91199::__Cr_insert_T_T_5fe75(
            &raw mut (*signature).parameter_names,
            __wrap_iter::<*const *mut Identifier>::new_T_56(
                __Cr_vector_Identifier_ptr_91199::begin(&raw mut (*signature).parameter_names)
                    .__Cr_op_add_isize_const_972f5((*signature).implicit_count as isize),
            ),
            &mut MakeNode_Identifier_const_i8_ptr(*kThisParameterName.p()),
        );
        let body = *__Cr_optional_15d95::<*mut Statement>::__Cr_op_deref_67575(&raw mut (*method).body);
        let method_name = &raw const (*(*method).base.base.name).value;
        vector_const_Type_ptr::__Cr_insert_T_T_5fe75(
            &raw mut (*signature).parameter_types.types,
            __wrap_iter::<*const *const Type>::new_T_56(
                vector_const_Type_ptr::begin(&raw mut (*signature).parameter_types.types)
                    .__Cr_op_add_isize_const_972f5((*signature).implicit_count as isize),
            ),
            &mut (container_type as *const Type),
        );
        let m: *mut Method = {
            rt::temp!(t_1, Signature);
            rt::ok!(Declarations::CreateMethod(
                container_type,
                method_name,
                {
                    Signature::torque_ctor_Signature_ref_a3ed6(t_1.p(), signature);
                    t_1.live()
                },
                body
            ))
        };
        Declarable::SetPosition(m as *mut Declarable, &raw const (*(method as *mut AstNode)).pos);
        Declarable::SetIdentifierPosition(m as *mut Declarable, &raw const (*(*method).base.base.name).base.pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::AddFunctionDefinition(m as *mut Callable);
        }
    }
}

impl TypeVisitor {
    pub unsafe fn ComputeType_BitFieldStructDeclaration_ptr(
        decl: *mut BitFieldStructDeclaration,
        specialized_from: *mut MaybeSpecializationKey,
    ) -> *const BitFieldStructType {
        rt::local!(position_scope, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
        ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
            position_scope,
            &raw mut (*(decl as *mut AstNode)).pos,
        );
        let _position_scope = rt::guard(position_scope);
        if __optional_storage_base_SpecializationKey_GenericType::__Cr_has_value_const_c7ad7(
            &raw const (*specialized_from).base.base.base.base.base,
        ) {
            {
                ReportError::<48>(c"Bitfield struct specialization is not supported".as_ptr() as *const [i8; 48]);
                return rt::nothing();
            };
        }
        let parent: *const Type = rt::ok!(Self::ComputeType((*decl).parent));
        if !rt::ok!(IsAnyUnsignedInteger(parent)) {
            {
                rt::temp!(t_1, string);
                {
                    torque_ReportError_i8_array_ref_string_ref_95_9c839::<64>(
                        c"Bitfield struct must extend from an unsigned integer type, not ".as_ptr() as *const [i8; 64],
                        {
                            rt::ok!(Type::ToString(t_1.p(), parent));
                            t_1.live()
                        },
                    );
                    return rt::nothing();
                }
            }
        }
        rt::local!(opt_size, __Cr_optional_695cf<tuple_usize_string, __optional_move_base_tuple_usize_string_0>);
        rt::ok!(SizeOf(opt_size, parent));
        let _opt_size = rt::guard(opt_size);
        if !__optional_storage_base_tuple_usize_string::__Cr_has_value_const_c7ad7(
            &raw const (*opt_size).base.base.base.base.base,
        ) {
            {
                rt::temp!(t_2, string);
                {
                    ReportError_i8_array_ref_a0d5(
                        c"Cannot determine size of bitfield struct ".as_ptr() as *const [i8; 42],
                        &raw mut (*(*decl).base.name).value,
                        c" because of unsized parent type ".as_ptr() as *const [i8; 33],
                        {
                            rt::ok!(Type::ToString(t_2.p(), parent));
                            t_2.live()
                        },
                    );
                    return rt::nothing();
                }
            }
        }
        let size: usize = 8usize.wrapping_mul(*get_0_usize_string(__Cr_optional_695cf::<
            tuple_usize_string,
            __optional_move_base_tuple_usize_string_0,
        >::__Cr_op_deref_6c06b(opt_size))); // Convert bytes to bits.
        let type_: *mut BitFieldStructType = TypeOracle::GetBitFieldStructType(parent, decl);
        // Iterate through all of the declared fields, checking their validity and
        // registering them on the newly-constructed BitFieldStructType instance.
        let mut offset: i32 = 0;
        for field in rt::each(
            vector_BitFieldDeclaration::begin(&raw mut (*decl).fields).__i_,
            vector_BitFieldDeclaration::end(&raw mut (*decl).fields).__i_,
        ) {
            rt::local!(field_position_scope, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
            ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
                field_position_scope,
                &raw mut (*(*field).name_and_type.type_).base.pos,
            );
            let _field_position_scope = rt::guard(field_position_scope);
            let field_type: *const Type = rt::ok!(Self::ComputeType((*field).name_and_type.type_));
            if !rt::ok!(IsAllowedAsBitField(field_type)) {
                {
                    torque_ReportError_i8_array_ref_string_ref_95_9c839::<31>(
                        c"Type not allowed as bitfield: ".as_ptr() as *const [i8; 31],
                        &raw mut (*(*field).name_and_type.name).value,
                    );
                    return rt::nothing();
                };
            }
            // Compute the maximum number of bits that could be used for a field of this
            // type. Booleans are a special case, not included in SizeOf, because their
            // runtime size is 32 bits but they should only occupy 1 bit as a bitfield.
            let field_type_size: usize = if ((**(field_type as *const *const Type_vtable)).IsSubtypeOf)(
                field_type,
                rt::ok!(TypeOracle::GetBoolType()),
            ) {
                1
            } else {
                rt::local!(opt_field_type_size, __Cr_optional_695cf<tuple_usize_string, __optional_move_base_tuple_usize_string_0>);
                rt::ok!(SizeOf(opt_field_type_size, field_type));
                let _opt_field_type_size = rt::guard(opt_field_type_size);
                if !__optional_storage_base_tuple_usize_string::__Cr_has_value_const_c7ad7(
                    &raw const (*opt_field_type_size).base.base.base.base.base,
                ) {
                    {
                        rt::temp!(t_3, string);
                        {
                            torque_ReportError_i8_array_ref_string_ref_95_9c839::<23>(
                                c"Size unknown for type ".as_ptr() as *const [i8; 23],
                                {
                                    rt::ok!(Type::ToString(t_3.p(), field_type));
                                    t_3.live()
                                },
                            );
                            return rt::nothing();
                        }
                    }
                }
                8usize.wrapping_mul(*get_0_usize_string(__Cr_optional_695cf::<
                    tuple_usize_string,
                    __optional_move_base_tuple_usize_string_0,
                >::__Cr_op_deref_6c06b(opt_field_type_size)))
            };
            if (*field).num_bits < 1 || (*field).num_bits as usize > field_type_size {
                {
                    torque_ReportError_i8_array_ref_string_ref_95_9c839::<28>(
                        c"Invalid number of bits for ".as_ptr() as *const [i8; 28],
                        &raw mut (*(*field).name_and_type.name).value,
                    );
                    return rt::nothing();
                };
            }
            offset = __Cr_optional_15d95::<i32>::value_or_const(&raw const (*field).offset, &raw mut offset);
            if offset < 0 || (offset as usize).wrapping_add((*field).num_bits as usize) > size {
                {
                    torque_ReportError_i8_array_ref_string_ref_95_9c839::<29>(
                        c"Bitfield outside storage in ".as_ptr() as *const [i8; 29],
                        &raw mut (*(*decl).base.name).value,
                    );
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t_4, BitField);
                BitFieldStructType::RegisterField(type_, {
                    let v_5 = t_4.p();
                    (*v_5).pos = (*(*field).name_and_type.name).base.pos;
                    string::__Cr_ctor_string_ref_366d5(
                        &raw mut (*v_5).name_and_type.name,
                        &raw const (*(*field).name_and_type.name).value,
                    );
                    (*v_5).name_and_type.type_ = field_type;
                    (*v_5).offset = offset;
                    (*v_5).num_bits = (*field).num_bits;
                    t_4.live()
                });
            }
            offset = offset.wrapping_add((*field).num_bits);
        }
        type_
    }

    pub unsafe fn ComputeType_StructDeclaration_ptr(
        decl: *mut StructDeclaration,
        specialized_from: *mut MaybeSpecializationKey,
    ) -> *const StructType {
        let struct_type: *mut StructType = {
            rt::temp!(t_1, MaybeSpecializationKey);
            rt::ok!(TypeOracle::GetStructType(decl, {
                MaybeSpecializationKey::ctor_MaybeSpecializationKey_ref(t_1.p(), specialized_from);
                t_1.live()
            }))
        };
        rt::local!(struct_namespace_scope, ContextualVariable_Scope<CurrentScope, *mut Scope>);
        ContextualVariable_Scope::<CurrentScope, *mut Scope>::base_ctor_T_39_a03a3::<Namespace>(
            struct_namespace_scope,
            AggregateType::nspace(struct_type as *const AggregateType),
        );
        let _struct_namespace_scope = rt::guard(struct_namespace_scope);
        rt::local!(decl_position_activator, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
        ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
            decl_position_activator,
            &raw mut (*(decl as *mut AstNode)).pos,
        );
        let _decl_position_activator = rt::guard(decl_position_activator);
        let mut offset: ResidueClass = ResidueClass::new(0, ResidueClass::kMaxModulusLog2);
        for field in rt::each(
            vector_StructFieldExpression::begin(&raw mut (*decl).fields).__i_,
            vector_StructFieldExpression::end(&raw mut (*decl).fields).__i_,
        ) {
            rt::local!(position_activator, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
            ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
                position_activator,
                &raw mut (*(*field).name_and_type.type_).base.pos,
            );
            let _position_activator = rt::guard(position_activator);
            let field_type: *const Type = rt::ok!(Self::ComputeType((*field).name_and_type.type_));
            if ((**(field_type as *const *const Type_vtable)).IsConstexpr)(field_type) {
                {
                    ReportError_i8_array_ref_ee7d(
                        c"struct field \"".as_ptr() as *const [i8; 15],
                        &raw mut (*(*field).name_and_type.name).value,
                        c"\" carries constexpr type \"".as_ptr() as *const [i8; 27],
                        field_type,
                        c"\"".as_ptr() as *const [i8; 2],
                    );
                    return rt::nothing();
                };
            }
            let mut f = rt::room!(Field);
            {
                f.pos = (*(*field).name_and_type.name).base.pos;
                f.aggregate = struct_type as *const AggregateType;
                f.index = __Cr_optional_15d95::<ClassFieldIndexInfo>::__Cr_new_nullopt_t_7c9c5(nullopt);
                string::__Cr_ctor_string_ref_366d5(
                    &raw mut f.name_and_type.name,
                    &raw const (*(*field).name_and_type.name).value,
                );
                f.name_and_type.type_ = field_type;

                f.offset = ResidueClass::SingleValue(&raw const offset);
                f.custom_weak_marking = false;
                f.const_qualified = (*field).const_qualified;
                f.index_is_constant = false;
                f.synchronization = field_synchronization::kNone;
            }
            let _f = rt::guard(&raw mut f);
            rt::local!(optional_size, __Cr_optional_695cf<tuple_usize_string, __optional_move_base_tuple_usize_string_0>);
            rt::ok!(SizeOf(optional_size, f.name_and_type.type_));
            let _optional_size = rt::guard(optional_size);
            {
                rt::temp!(t_2, Field);
                AggregateType::RegisterField(struct_type as *mut AggregateType, {
                    Field::torque_ctor_Field_ref_d44ae(t_2.p(), &raw const f);
                    t_2.live()
                });
            }
            // Offsets are assigned based on an assumption of no space between members.
            // This might lead to invalid alignment in some cases, but most structs are
            // never actually packed in memory together (they just represent a batch of
            // CSA TNode values that should be passed around together). For any struct
            // that is used as a class field, we verify its offsets when setting up the
            // class type.
            if __optional_storage_base_tuple_usize_string::__Cr_has_value_const_c7ad7(
                &raw const (*optional_size).base.base.base.base.base,
            ) {
                let mut field_size: usize = 0;
                tuple_usize_ref___ignore_type_ref::op_assign_usize_string_0(&mut tie_usize_ref___ignore_type_ref_1142(&raw mut field_size, ignore_.p()), __Cr_optional_695cf::<tuple_usize_string, __optional_move_base_tuple_usize_string_0>::__Cr_op_deref_6c06b(optional_size));
                ResidueClass::op_add_assign(
                    &raw mut offset,
                    &ResidueClass::new(field_size, ResidueClass::kMaxModulusLog2),
                );
            } else {
                // Structs may contain fields that aren't representable in packed form. If
                // so, the offset of subsequent fields are marked as invalid.
                offset = ResidueClass::Unknown();
            }
        }
        struct_type
    }

    pub unsafe fn ComputeType_ClassDeclaration_ptr(
        decl: *mut ClassDeclaration,
        specialized_from: *mut MaybeSpecializationKey,
    ) -> *const ClassType {
        // TODO(sigurds): Remove this hack by introducing a declarable for classes.
        let alias: *const TypeAlias = {
            rt::temp!(t_2, string);
            rt::temp!(t_1, QualifiedName);
            rt::ok!(Declarations::LookupTypeAlias({
                QualifiedName::ctor(t_1.p(), {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*(*decl).base.name).value);
                    t_2.live()
                });
                t_1.live()
            }))
        };
        let flags = (*decl).flags;
        let is_shape = base_op_and_T_T_10d27(flags, class_flag::kIsShape).to_i32() != 0;
        rt::local!(generates, string);
        string::__Cr_ctor_string_ref_366d5(generates, &raw const (*(*decl).base.name).value);
        let _generates = rt::guard(generates);
        let super_type: *const Type = rt::ok!(Self::ComputeType((*decl).super_));
        if is_shape {
            if base_op_and_T_T_10d27(flags, class_flag::kExtern).base_op_lnot_const_daed5() {
                {
                    ReportError::<56>(
                        c"Shapes must be extern, add \"extern\" to the declaration.".as_ptr() as *const [i8; 56]
                    );
                    return rt::nothing();
                };
            }
            if base_op_and_T_T_10d27(flags, class_flag::kUndefinedLayout).to_i32() != 0 {
                {
                    ReportError::<36>(c"Shapes need to define their layout.".as_ptr() as *const [i8; 36]);
                    return rt::nothing();
                };
            }
            let super_class: *const ClassType =
                ClassType::torque_DynamicCast_TypeBase_ptr_1698a(super_type as *const TypeBase);
            if super_class.is_null()
                || !Type::IsSubtypeOf(super_class as *const Type, rt::ok!(TypeOracle::GetJSObjectType()))
            {
                {
                    rt::temp!(t_3, MessageBuilder);
                    {
                        MessageBuilder::Throw({
                            rt::ok!(Error_i8_array_ref_Type_ref_80::<37>(
                                t_3.p(),
                                c"Shapes need to extend a subclass of ".as_ptr() as *const [i8; 37],
                                rt::ok!(TypeOracle::GetJSObjectType())
                            ));
                            t_3.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            // Shapes use their super class in CSA code since they have incomplete
            // support for type-checks on the C++ side.
            string::__Cr_op_assign_string_ref_d0e05(
                generates,
                AggregateType::name(super_class as *const AggregateType),
            );
        }
        if super_type != rt::ok!(TypeOracle::GetStrongTaggedType()) {
            let super_class: *const ClassType =
                ClassType::torque_DynamicCast_TypeBase_ptr_1698a(super_type as *const TypeBase);
            if super_class.is_null() {
                {
                    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_95_18edb::<8, 63>(
                        c"class \"".as_ptr() as *const [i8; 8],
                        &raw mut (*(*decl).base.name).value,
                        c"\" must extend either StrongTagged or an already declared class".as_ptr() as *const [i8; 63],
                    );
                    return rt::nothing();
                };
            }
            if ClassType::HasUndefinedLayout(super_class)
                && base_op_and_T_T_10d27(flags, class_flag::kUndefinedLayout).base_op_lnot_const_daed5()
            {
                {
                    rt::temp!(t_4, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            torque_Error_i8_array_ref_string_ref_i8_array_ref_80_a32d1::<8, 56>(
                                t_4.p(),
                                c"Class \"".as_ptr() as *const [i8; 8],
                                &raw mut (*(*decl).base.name).value,
                                c"\" defines its layout but extends a class which does not".as_ptr() as *const [i8; 56],
                            );
                            t_4.live()
                        },
                        (*(decl as *mut AstNode)).pos,
                    );
                }
            }
            if base_op_and_T_T_10d27(flags, class_flag::kExport).to_i32() != 0
                && !(ClassType::ShouldExport(super_class) || ClassType::IsExtern(super_class))
            {
                {
                    rt::temp!(t_5, MessageBuilder);
                    Error_i8_array_ref_Identifier_ptr_ref_i8_array_ref_80::<21, 49>(
                        t_5.p(),
                        c"cannot export class ".as_ptr() as *const [i8; 21],
                        &raw mut (*decl).base.name,
                        c" because superclass is neither @export or extern".as_ptr() as *const [i8; 49],
                    );
                    t_5.live();
                }
            }
        }
        if base_op_and_T_T_10d27(flags, class_flag::kExport).to_i32() != 0
            && base_op_and_T_T_10d27(flags, class_flag::kUndefinedLayout).to_i32() != 0
        {
            {
                rt::temp!(t_6, MessageBuilder);
                torque_Error_i8_array_ref_string_ref_i8_array_ref_80_a32d1::<8, 41>(
                    t_6.p(),
                    c"Class \"".as_ptr() as *const [i8; 8],
                    &raw mut (*(*decl).base.name).value,
                    c"\" requires a layout but doesn't have one".as_ptr() as *const [i8; 41],
                );
                t_6.live();
            }
        }
        if base_op_and_T_T_10d27(flags, class_flag::kExtern).to_i32() != 0 {
            if __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_to_bool_const_a5a8d(
                &raw const (*decl).generates,
            ) {
                rt::local!(explicit_generates, string);
                {
                    rt::temp!(t_7, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                    ComputeGeneratesType(explicit_generates, {
                        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_c1eb7(t_7.p(), &raw const (*decl).generates);
                        t_7.live()
                    });
                }
                let _explicit_generates = rt::guard(explicit_generates);
                if op_eq_i8_char_traits_i8_allocator_i8_string_ref(explicit_generates, generates) {
                    {
                        rt::temp!(t_8, MessageBuilder);
                        Lint_i8_array_ref_string_ref_84::<42>(
                            t_8.p(),
                            c"Unnecessary 'generates' clause for class ".as_ptr() as *const [i8; 42],
                            &raw mut (*(*decl).base.name).value,
                        );
                        t_8.live();
                    }
                }
                string::__Cr_op_assign_string_ref_d0e05(generates, explicit_generates);
            }
            if base_op_and_T_T_10d27(flags, class_flag::kExport).to_i32() != 0 {
                {
                    rt::temp!(t_9, MessageBuilder);
                    Error_i8_array_ref_80::<44>(
                        t_9.p(),
                        c"cannot export a class that is marked extern".as_ptr() as *const [i8; 44],
                    );
                    t_9.live();
                }
            }
        } else {
            if __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_to_bool_const_a5a8d(
                &raw const (*decl).generates,
            ) {
                {
                    ReportError::<50>(c"Only extern classes can specify a generated type.".as_ptr() as *const [i8; 50]);
                    return rt::nothing();
                };
            }
            if super_type != rt::ok!(TypeOracle::GetStrongTaggedType()) {
                if base_op_and_T_T_10d27(flags, class_flag::kUndefinedLayout).to_i32() != 0 {
                    {
                        rt::temp!(t_10, MessageBuilder);
                        Error_i8_array_ref_80::<47>(
                            t_10.p(),
                            c"non-external classes must have defined layouts".as_ptr() as *const [i8; 47],
                        );
                        t_10.live();
                    }
                }
            }
        }
        if base_op_and_T_T_10d27(flags, class_flag::kExtern).base_op_lnot_const_daed5()
            && base_op_and_T_T_10d27(flags, class_flag::kHasSameInstanceTypeAsParent).to_i32() != 0
        {
            {
                rt::temp!(t_11, MessageBuilder);
                Error_i8_array_ref_80::<66>(
                    t_11.p(),
                    c"non-extern Torque-defined classes must have unique instance types".as_ptr() as *const [i8; 66],
                );
                t_11.live();
            }
        }
        if base_op_and_T_T_10d27(flags, class_flag::kHasSameInstanceTypeAsParent).to_i32() != 0
            && !(base_op_and_T_T_10d27(flags, class_flag::kDoNotGenerateCast).to_i32() != 0
                || base_op_and_T_T_10d27(flags, class_flag::kIsShape).to_i32() != 0)
        {
            {
                rt::temp!(t_12, MessageBuilder);
                Error_i8_array_ref_80::<83>(
                    t_12.p(),
                    c"classes that inherit their instance type must be annotated with @doNotGenerateCast".as_ptr()
                        as *const [i8; 83],
                );
                t_12.live();
            }
        }
        TypeOracle::GetClassType(super_type, &raw const (*(*decl).base.name).value, flags, generates, decl, alias)
    }

    pub unsafe fn ComputeType(type_expression: *mut TypeExpression) -> *const Type {
        let basic: *mut BasicTypeExpression = BasicTypeExpression::DynamicCast(type_expression as *mut AstNode);
        if !basic.is_null() {
            rt::local!(qualified_name, QualifiedName);
            {
                rt::temp!(t_1, vector_string);
                rt::temp!(t_2, string);
                QualifiedName::ctor_vector_string(
                    qualified_name,
                    {
                        vector_string::__Cr_ctor_vector_string_ref_d842b(
                            t_1.p(),
                            &raw const (*basic).namespace_qualification,
                        );
                        t_1.live()
                    },
                    {
                        string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*(*basic).name).value);
                        t_2.live()
                    },
                );
            }
            let _qualified_name = rt::guard(qualified_name);
            let args = &raw mut (*basic).generic_arguments;
            let type_: *const Type;
            let pos: SourcePosition;
            if vector_TypeExpression_ptr::empty(args) {
                let alias: *const TypeAlias = rt::ok!(Declarations::LookupTypeAlias(qualified_name));
                type_ = rt::ok!(TypeAlias::type_(alias));
                pos = TypeAlias::GetDeclarationPosition(alias);
                if GlobalContext::collect_kythe_data() {
                    if Declarable::IsUserDefined(alias as *const Declarable) {
                        KytheData::AddTypeUse((*(*basic).name).base.pos, alias as *const Declarable);
                    }
                }
            } else {
                let generic_type: *mut GenericType = rt::ok!(Declarations::LookupUniqueGenericType(qualified_name));
                {
                    rt::temp!(t_3, vector_const_Type_ptr);
                    type_ = rt::ok!(TypeOracle::GetGenericTypeInstance(generic_type, {
                        rt::ok!(Self::ComputeTypeVector(t_3.p(), args));
                        t_3.live()
                    }));
                }
                pos =
                    (*(*GenericDeclarable::<*const Type, *mut GenericTypeDeclaration>::torque_declaration_const_2ca88(
                        generic_type as *const GenericDeclarable<*const Type, *mut GenericTypeDeclaration>,
                    ))
                    .name)
                        .base
                        .pos;
                if GlobalContext::collect_kythe_data() {
                    KytheData::AddTypeUse((*(*basic).name).base.pos, generic_type as *const Declarable);
                }
            }
            if GlobalContext::collect_language_server_data() {
                LanguageServerData::AddDefinition((*type_expression).base.pos, pos);
            }
            return type_;
        }
        let union_type: *mut UnionTypeExpression = UnionTypeExpression::DynamicCast(type_expression as *mut AstNode);
        if !union_type.is_null() {
            return rt::ok!(TypeOracle::GetUnionType_Type_ptr(
                rt::ok!(Self::ComputeType((*union_type).a)),
                rt::ok!(Self::ComputeType((*union_type).b))
            ));
        }
        let function_type_exp: *mut FunctionTypeExpression =
            FunctionTypeExpression::DynamicCast(type_expression as *mut AstNode);
        if !function_type_exp.is_null() {
            let mut argument_types: vector_const_Type_ptr = vector_const_Type_ptr::new();
            let _argument_types = rt::guard(&raw mut argument_types);
            for type_exp in rt::values(
                vector_TypeExpression_ptr::begin(&raw mut (*function_type_exp).parameters).__i_,
                vector_TypeExpression_ptr::end(&raw mut (*function_type_exp).parameters).__i_,
            ) {
                vector_const_Type_ptr::__Cr_push_back_T_208ff(
                    &raw mut argument_types,
                    rt::ok!(Self::ComputeType(type_exp)),
                );
            }
            return rt::ok!(TypeOracle::GetBuiltinPointerType(
                &mut rt::scoped(vector_const_Type_ptr::__Cr_new_T_8c437(&raw mut argument_types)).0,
                rt::ok!(Self::ComputeType((*function_type_exp).return_type))
            )) as *const Type;
        }
        let precomputed: *mut PrecomputedTypeExpression =
            PrecomputedTypeExpression::cast(type_expression as *mut AstNode);
        (*precomputed).type_
    }

    pub unsafe fn MakeSignature(ret: *mut Signature, declaration: *const CallableDeclaration) {
        let mut definition_vector: LabelDeclarationVector = LabelDeclarationVector::new();
        let _definition_vector = rt::guard(&raw mut definition_vector);
        for label in rt::each(
            LabelAndTypesVector::begin_const(&raw const (*declaration).labels).__i_,
            LabelAndTypesVector::end_const(&raw const (*declaration).labels).__i_,
        ) {
            let mut def = rt::room!(LabelDeclaration);
            def.name = (*label).name;
            rt::ok!(Self::ComputeTypeVector(&raw mut def.types, &raw const (*label).types));
            let _def = rt::guard(&raw mut def);
            LabelDeclarationVector::push_back_LabelDeclaration_ref(&raw mut definition_vector, &raw const def);
        }
        let mut arguments_variable: __Cr_optional_695cf<string, __optional_move_base_string_0> =
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_5e35f();
        let _arguments_variable = rt::guard(&raw mut arguments_variable);
        if (*declaration).parameters.has_varargs {
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_assign_string_ref_0_string_ref_444_24273(&raw mut arguments_variable, &raw const (*declaration).parameters.arguments_variable);
        }
        {
            rt::temp!(t_1, __Cr_vector_Identifier_ptr_91199);
            rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            rt::temp!(t_3, ParameterTypes);
            rt::temp!(t_5, LabelDeclarationVector);
            Signature::ctor_vector_Identifier_ptr(
                ret,
                {
                    __Cr_vector_Identifier_ptr_91199::__Cr_ctor_T_7b1d7(
                        t_1.p(),
                        &raw const (*declaration).parameters.names,
                    );
                    t_1.live()
                },
                {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_c1eb7(
                        t_2.p(),
                        &raw const arguments_variable,
                    );
                    t_2.live()
                },
                {
                    let v_4 = t_3.p();
                    rt::ok!(Self::ComputeTypeVector(&raw mut (*v_4).types, &raw const (*declaration).parameters.types));
                    (*v_4).var_args = (*declaration).parameters.has_varargs;
                    t_3.live()
                },
                (*declaration).parameters.implicit_count,
                rt::ok!(Self::ComputeType((*declaration).return_type)),
                {
                    LabelDeclarationVector::ctor_LabelDeclarationVector_ref(t_5.p(), &raw const definition_vector);
                    t_5.live()
                },
                (*declaration).transitioning,
            );
        }
        let _result = rt::guard(ret);
        core::mem::forget(_result);
    }

    pub unsafe fn VisitClassFieldsAndMethods(class_type: *mut ClassType, class_declaration: *const ClassDeclaration) {
        let super_class: *const ClassType = ClassType::GetSuperClass(class_type);
        let mut class_offset: ResidueClass = ResidueClass::new(0, ResidueClass::kMaxModulusLog2);
        let mut header_size: usize = 0;
        if !super_class.is_null() {
            class_offset = rt::ok!(ClassType::size(super_class));
            header_size = rt::ok!(ClassType::header_size(super_class));
        }
        for field_expression in rt::each(
            vector_ClassFieldExpression::begin_const(&raw const (*class_declaration).fields).__i_,
            vector_ClassFieldExpression::end_const(&raw const (*class_declaration).fields).__i_,
        ) {
            rt::local!(position_activator, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
            ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
                position_activator,
                &raw mut (*(*field_expression).name_and_type.type_).base.pos,
            );
            let _position_activator = rt::guard(position_activator);
            let field_type: *const Type = rt::ok!(Self::ComputeType((*field_expression).name_and_type.type_));
            if ClassType::IsShape(class_type) {
                if !((**(field_type as *const *const Type_vtable)).IsSubtypeOf)(
                    field_type,
                    rt::ok!(TypeOracle::GetObjectType()),
                ) {
                    {
                        ReportError_i8_array_ref_Type_ref_95::<70>(
                            c"in-object properties only support subtypes of Object, but found type ".as_ptr()
                                as *const [i8; 70],
                            field_type,
                        );
                        return rt::nothing();
                    };
                }
                if (*field_expression).custom_weak_marking {
                    {
                        ReportError::<51>(
                            c"in-object properties cannot use @customWeakMarking".as_ptr() as *const [i8; 51]
                        );
                        return rt::nothing();
                    };
                }
            }
            let mut array_length = (*field_expression).index;
            let mut index_is_constant = false;
            if __Cr_optional_15d95::<ClassFieldIndexInfo>::__Cr_to_bool_const_7821f(&raw const array_length) {
                if !IntegerLiteralExpression::DynamicCast(
                    (*__Cr_optional_15d95::<ClassFieldIndexInfo>::__Cr_op_arrow_35013(&raw mut array_length)).expr
                        as *mut AstNode,
                )
                .is_null()
                {
                    index_is_constant = true;
                } else {
                    let identifier: *mut IdentifierExpression = IdentifierExpression::DynamicCast(
                        (*__Cr_optional_15d95::<ClassFieldIndexInfo>::__Cr_op_arrow_35013(&raw mut array_length)).expr
                            as *mut AstNode,
                    );
                    if !identifier.is_null() {
                        rt::local!(qualified_name, QualifiedName);
                        {
                            rt::temp!(t_1, vector_string);
                            rt::temp!(t_2, string);
                            QualifiedName::ctor_vector_string(
                                qualified_name,
                                {
                                    vector_string::__Cr_ctor_vector_string_ref_d842b(
                                        t_1.p(),
                                        &raw const (*identifier).namespace_qualification,
                                    );
                                    t_1.live()
                                },
                                {
                                    string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*(*identifier).name).value);
                                    t_2.live()
                                },
                            );
                        }
                        let _qualified_name = rt::guard(qualified_name);
                        let mut values = rt::room!(vector_Value_ptr);
                        rt::ok!(Declarations::TryLookup_Value(&raw mut values, qualified_name));
                        let _values = rt::guard(&raw mut values);
                        if vector_Value_ptr::size(&raw const values) == 1
                            && (Declarable::IsNamespaceConstant(
                                *vector_Value_ptr::op_index(&raw mut values, 0) as *const Declarable
                            ) || Declarable::IsExternConstant(
                                *vector_Value_ptr::op_index(&raw mut values, 0) as *const Declarable
                            ))
                        {
                            index_is_constant = true;
                        }
                    }
                }
            }
            let field: *const Field = {
                rt::temp!(t_3, Field);
                ClassType::RegisterField(class_type, {
                    {
                        let v_4 = t_3.p();
                        (*v_4).pos = (*(*field_expression).name_and_type.name).base.pos;
                        (*v_4).aggregate = class_type as *const AggregateType;
                        (*v_4).index = array_length;
                        string::__Cr_ctor_string_ref_366d5(
                            &raw mut (*v_4).name_and_type.name,
                            &raw const (*(*field_expression).name_and_type.name).value,
                        );
                        (*v_4).name_and_type.type_ = field_type;

                        (*v_4).offset = ResidueClass::SingleValue(&raw const class_offset);
                        (*v_4).custom_weak_marking = (*field_expression).custom_weak_marking;
                        (*v_4).const_qualified = (*field_expression).const_qualified;
                        (*v_4).index_is_constant = index_is_constant;
                        (*v_4).synchronization = (*field_expression).synchronization;
                    }
                    t_3.live()
                })
            };
            let mut field_size: ResidueClass = {
                rt::temp!(t_5, tuple_usize_string);
                ResidueClass::new(
                    *get_0_usize_string_1102({
                        rt::ok!(Field::GetFieldSizeInformation(t_5.p(), field));
                        t_5.live()
                    }),
                    ResidueClass::kMaxModulusLog2,
                )
            };
            if __Cr_optional_15d95::<ClassFieldIndexInfo>::__Cr_to_bool_const_7821f(&raw const (*field).index) {
                // Validate that a value at any index in a packed array is aligned
                // correctly, since it is possible to define a struct whose size is not a
                // multiple of its alignment.
                rt::ok!(Field::ValidateAlignment(
                    field,
                    op_add(&raw const class_offset, &op_mul(&raw const field_size, &ResidueClass::Unknown()))
                ));
                let literal: *mut IntegerLiteralExpression = IntegerLiteralExpression::DynamicCast(
                    (*__Cr_optional_15d95::<ClassFieldIndexInfo>::__Cr_op_arrow_const_ae4a1(&raw const (*field).index))
                        .expr as *mut AstNode,
                );
                if !literal.is_null() {
                    let mut value: __Cr_optional_15d95<usize> = (*literal).value.TryTo_usize();
                    if value.__Cr_to_bool_const_b2e93() {
                        ResidueClass::op_mul_assign(
                            &raw mut field_size,
                            &ResidueClass::new(
                                *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut value),
                                ResidueClass::kMaxModulusLog2,
                            ),
                        );
                    } else {
                        {
                            rt::temp!(t_6, MessageBuilder);
                            MessageBuilder::Position(
                                {
                                    Error_i8_array_ref_80::<24>(
                                        t_6.p(),
                                        c"Not a valid field index".as_ptr() as *const [i8; 24],
                                    );
                                    t_6.live()
                                },
                                (*field).pos,
                            );
                        }
                    }
                } else {
                    ResidueClass::op_mul_assign(&raw mut field_size, &ResidueClass::Unknown());
                }
            }
            rt::ok!(Field::ValidateAlignment(field, class_offset));
            ResidueClass::op_add_assign(&raw mut class_offset, &raw const field_size);
            // In-object properties are not considered part of the header.
            if ResidueClass::SingleValue(&raw const class_offset).__Cr_to_bool_const_b2e93()
                && !ClassType::IsShape(class_type)
            {
                header_size = *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&mut ResidueClass::SingleValue(
                    &raw const class_offset,
                ));
            }
            if !__Cr_optional_15d95::<ClassFieldIndexInfo>::__Cr_to_bool_const_7821f(&raw const (*field).index)
                && !ResidueClass::SingleValue(&raw const class_offset).__Cr_to_bool_const_b2e93()
            {
                {
                    rt::temp!(t_7, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            Error_i8_array_ref_80::<51>(
                                t_7.p(),
                                c"Indexed fields have to be at the end of the object".as_ptr() as *const [i8; 51],
                            );
                            t_7.live()
                        },
                        (*field).pos,
                    );
                }
            }
        }
        (*class_type).header_size_ = header_size;
        (*class_type).size_ = class_offset;
        rt::ok!(ClassType::GenerateAccessors(class_type));
        rt::ok!(DeclareMethods(class_type as *mut AggregateType, &raw const (*class_declaration).methods));
    }

    pub unsafe fn VisitStructMethods(struct_type: *mut StructType, struct_declaration: *const StructDeclaration) {
        rt::ok!(DeclareMethods(struct_type as *mut AggregateType, &raw const (*struct_declaration).methods));
    }

    /// Can return either StructType or BitFieldStructType, since they can both be
    /// used in struct expressions like `MyStruct{ a: 0, b: foo }`
    pub unsafe fn ComputeTypeForStructExpression(
        type_expression: *mut TypeExpression,
        term_argument_types: *const vector_const_Type_ptr,
    ) -> *const Type {
        let basic: *mut BasicTypeExpression = BasicTypeExpression::DynamicCast(type_expression as *mut AstNode);
        if basic.is_null() {
            {
                ReportError::<51>(c"expected basic type expression referring to struct".as_ptr() as *const [i8; 51]);
                return rt::nothing();
            };
        }
        rt::local!(qualified_name, QualifiedName);
        {
            rt::temp!(t_1, vector_string);
            rt::temp!(t_2, string);
            QualifiedName::ctor_vector_string(
                qualified_name,
                {
                    vector_string::__Cr_ctor_vector_string_ref_d842b(
                        t_1.p(),
                        &raw const (*basic).namespace_qualification,
                    );
                    t_1.live()
                },
                {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*(*basic).name).value);
                    t_2.live()
                },
            );
        }
        let _qualified_name = rt::guard(qualified_name);
        let mut maybe_generic_type: __Cr_optional_15d95<*mut GenericType> =
            rt::ok!(Declarations::TryLookupGenericType(qualified_name));
        let decl: *mut StructDeclaration = if maybe_generic_type.__Cr_to_bool_const_b2e93() {
            StructDeclaration::DynamicCast(&raw mut (*GenericDeclarable::<*const Type, *mut GenericTypeDeclaration>::torque_declaration_const_2ca88(*__Cr_optional_15d95::<*mut GenericType>::__Cr_op_deref_67575(&raw mut maybe_generic_type) as *const GenericDeclarable<*const Type, *mut GenericTypeDeclaration>)).base.base)
        } else {
            std::ptr::null_mut::<StructDeclaration>()
        };
        // Compute types of non-generic structs as usual
        if !(maybe_generic_type.__Cr_to_bool_const_b2e93() && !decl.is_null()) {
            let type_: *const Type = rt::ok!(Self::ComputeType(type_expression));
            if !TypeBase::IsStructType(type_ as *const TypeBase)
                && !TypeBase::IsBitFieldStructType(type_ as *const TypeBase)
            {
                {
                    ReportError_Type_ref_i8_array_ref(
                        type_,
                        c" is not a struct or bitfield struct, but used like one".as_ptr() as *const [i8; 55],
                    );
                    return rt::nothing();
                };
            }
            return type_;
        }
        let generic_type = *__Cr_optional_15d95::<*mut GenericType>::__Cr_op_deref_67575(&raw mut maybe_generic_type);
        let mut explicit_type_arguments = rt::room!(vector_const_Type_ptr);
        rt::ok!(Self::ComputeTypeVector(&raw mut explicit_type_arguments, &raw const (*basic).generic_arguments));
        let _explicit_type_arguments = rt::guard(&raw mut explicit_type_arguments);
        let mut term_parameters: vector_TypeExpression_ptr = vector_TypeExpression_ptr::new();
        let _term_parameters = rt::guard(&raw mut term_parameters);
        let fields = &raw mut (*decl).fields;
        vector_TypeExpression_ptr::__Cr_reserve_usize_8c2bb(
            &raw mut term_parameters,
            vector_StructFieldExpression::size(fields),
        );
        for field in
            rt::each(vector_StructFieldExpression::begin(fields).__i_, vector_StructFieldExpression::end(fields).__i_)
        {
            vector_TypeExpression_ptr::__Cr_push_back_T_dbd19(&raw mut term_parameters, (*field).name_and_type.type_);
        }
        rt::local!(generic_scope, ContextualVariable_Scope<CurrentScope, *mut Scope>);
        ContextualVariable_Scope::<CurrentScope, *mut Scope>::ctor_Scope_ptr_ref(
            generic_scope,
            Declarable::ParentScope(generic_type as *const Declarable),
        );
        let _generic_scope = rt::guard(generic_scope);
        rt::local!(inference, TypeArgumentInference);
        {
            rt::temp!(t_3, vector_optional_const_Type_ptr);
            rt::ok!(TypeArgumentInference::ctor(
                inference,
                GenericDeclarable::<*const Type, *mut GenericTypeDeclaration>::torque_generic_parameters_const_044e0(
                    generic_type as *const GenericDeclarable<*const Type, *mut GenericTypeDeclaration>
                ),
                &raw const explicit_type_arguments,
                &raw const term_parameters,
                {
                    TransformVector_204f(t_3.p(), term_argument_types);
                    t_3.live()
                }
            ));
        }
        let _inference = rt::guard(inference);
        if TypeArgumentInference::HasFailed(inference) {
            {
                ReportError_i8_array_ref_7f9b(
                    c"failed to infer type arguments for struct ".as_ptr() as *const [i8; 43],
                    &raw mut (*basic).name,
                    c" initialization: ".as_ptr() as *const [i8; 18],
                    TypeArgumentInference::GetFailureReason(inference),
                );
                return rt::nothing();
            };
        }
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::AddDefinition(
                (*type_expression).base.pos,
                (*(*GenericDeclarable::<*const Type, *mut GenericTypeDeclaration>::torque_declaration_const_2ca88(
                    generic_type as *const GenericDeclarable<*const Type, *mut GenericTypeDeclaration>,
                ))
                .name)
                    .base
                    .pos,
            );
        }
        {
            rt::temp!(t_4, vector_const_Type_ptr);
            StructType::cast(rt::ok!(TypeOracle::GetGenericTypeInstance(generic_type, {
                TypeArgumentInference::GetResult(t_4.p(), inference);
                t_4.live()
            })) as *const TypeBase) as *const Type
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeVisitor {
    pub _empty: u8,
}

impl TypeVisitor {
    #[inline]
    pub unsafe fn ComputeTypeVector(ret: *mut vector_const_Type_ptr, v: *const vector_TypeExpression_ptr) {
        *ret = vector_const_Type_ptr::new();
        let _result = rt::guard(ret);
        for t in
            rt::values(vector_TypeExpression_ptr::begin_const(v).__i_, vector_TypeExpression_ptr::end_const(v).__i_)
        {
            vector_const_Type_ptr::__Cr_push_back_T_208ff(ret, rt::ok!(Self::ComputeType(t)));
        }
        core::mem::forget(_result);
    }
}
