// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/type-visitor.cc, src/torque/type-visitor.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{optional_i32, optional_string, optional_usize};
use crate::lib::__tuple::ignore::ignore_;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::tuple::tuple_usize_ref___ignore_type_ref;
use crate::src::base::logging::{FatalNoSecurityImpact, kUnimplementedCodeMessage};
use crate::src::torque::ast::{
    AbstractTypeDeclaration, AstNode, BasicTypeExpression, BitFieldStructDeclaration, CallableDeclaration,
    ClassDeclaration, FunctionTypeExpression, IdentifierExpression, IntegerLiteralExpression,
    MakeNode_Identifier_const_i8_ptr, PrecomputedTypeExpression, StructDeclaration, TorqueMacroDeclaration,
    TypeAliasDeclaration, TypeDeclaration, TypeExpression, UnionTypeExpression, ast_node_kind, kThisParameterName,
};
use crate::src::torque::constants::{GetNonConstexprName, class_flag, field_synchronization};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Type_ptr_ptr, __wrap_iter_const_Identifier_ptr_ptr, __wrap_iter_const_Type_ptr_ptr,
};
use crate::src::torque::copies::lib::__optional::optional::{
    MaybeSpecializationKey, __optional_storage_base_SpecializationKey_GenericType,
    __optional_storage_base_tuple_usize_string, optional_ClassFieldIndexInfo, optional_GenericType_ptr,
    optional_Statement_ptr, optional_TypeExpression_ptr, optional_const_Type_ptr, optional_tuple_usize_string,
};
use crate::src::torque::copies::lib::__vector::vector::{
    GenericParameters, LabelAndTypesVector, LabelDeclarationVector, vector_BitFieldDeclaration,
    vector_ClassFieldExpression, vector_Declaration_ptr, vector_Identifier_ptr, vector_StructFieldExpression,
    vector_TypeExpression_ptr, vector_Value_ptr, vector_const_Type_ptr, vector_optional_const_Type_ptr,
};
use crate::src::torque::copies::lib::tuple::{
    get_0_usize_string, get_0_usize_string_1102, tie_usize_const___ignore_type, tuple_usize_string,
};
use crate::src::torque::copies::src::base::contextual::{
    ContextualVariable_CurrentScope_Scope_ptr, ContextualVariable_CurrentScope_Scope_ptr_Scope,
    ContextualVariable_e4cb, ContextualVariable_e4cb_Scope,
};
use crate::src::torque::copies::src::base::flags::op_and_ClassFlags_ref_ClassFlag;
use crate::src::torque::declarable::{
    Callable, Declarable, GenericDeclarable_const_Type_ptr_f4d5, Method, QualifiedName, Scope, SpecializationRequester,
    TypeAlias,
};
use crate::src::torque::declarations::Declarations;
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::type_inference::TypeArgumentInference;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AbstractType, AggregateType, BitField, BitFieldStructType, ClassType, Field, IsAllowedAsBitField,
    IsAnyUnsignedInteger, LabelDeclaration, ParameterTypes, Signature, SizeOf, StructType, Type, TypeBase, Type_vtable,
};
use crate::src::torque::utils::{
    Error_i8_array_ref_3780, Error_i8_array_ref_c334, Error_i8_array_ref_ea4e, MessageBuilder,
    ReportError_Type_ref_i8_array_ref, ReportError_i8_array_ref_7f9b, ReportError_i8_array_ref_a0d5,
    ReportError_i8_array_ref_c272, ReportError_i8_array_ref_dd16, ReportError_i8_array_ref_ee7d, ResidueClass,
    TransformVector_204f, op_add, op_mul, torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_d8a9e,
    torque_Error_i8_array_ref_i8_array_ref_80_09a78, torque_Error_i8_array_ref_i8_array_ref_80_39baa,
    torque_Error_i8_array_ref_i8_array_ref_80_99ba4, torque_Error_i8_array_ref_i8_array_ref_80_a0b68,
    torque_Error_i8_array_ref_i8_array_ref_80_bcb87, torque_Error_i8_array_ref_i8_array_ref_80_eb001,
    torque_Lint_i8_array_ref_string_ref_i8_array_ref_string_ref_84_2ee3f,
    torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_44a79,
    torque_ReportError_i8_array_ref_i8_array_ref_95_15ea6, torque_ReportError_i8_array_ref_i8_array_ref_95_44917,
    torque_ReportError_i8_array_ref_i8_array_ref_95_7c001, torque_ReportError_i8_array_ref_i8_array_ref_95_83fca,
    torque_ReportError_i8_array_ref_i8_array_ref_95_b8671, torque_ReportError_i8_array_ref_i8_array_ref_95_c7aae,
    torque_ReportError_i8_array_ref_string_i8_array_ref_string_ref_95_57833,
    torque_ReportError_i8_array_ref_string_i8_array_ref_string_ref_95_6abc8,
    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_3c866,
    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_4c457,
    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_af42e,
};

impl TypeVisitor {
    pub unsafe fn ComputeType_TypeDeclaration_ptr(
        decl: *mut TypeDeclaration,
        specialized_from: *mut MaybeSpecializationKey,
        specialization_requester: *mut Scope,
    ) -> *const Type {
        let requester_position = *ContextualVariable_e4cb::Get();
        let mut scope = rt::room!(ContextualVariable_e4cb_Scope);
        ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
            &raw mut scope,
            &raw mut (*decl).base.base.pos,
        );
        let _scope = rt::guard(&raw mut scope);
        let mut current_scope = *ContextualVariable_CurrentScope_Scope_ptr::Get();
        if MaybeSpecializationKey::to_bool(specialized_from) {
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
                                MaybeSpecializationKey::ctor(t_3.p(), specialized_from);
                                t_3.live()
                            }));
                            t_2.live()
                        },
                    );
                    t_1.live()
                });
            }
        }
        let mut new_current_scope_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Scope_ptr_ref(
            &raw mut new_current_scope_scope,
            current_scope,
        );
        let _new_current_scope_scope = rt::guard(&raw mut new_current_scope_scope);
        if MaybeSpecializationKey::to_bool(specialized_from) {
            let params: *const GenericParameters = GenericDeclarable_const_Type_ptr_f4d5::generic_parameters(
                (*MaybeSpecializationKey::op_arrow(specialized_from)).generic
                    as *const GenericDeclarable_const_Type_ptr_f4d5,
            );
            let mut arg_types_iterator = vector_const_Type_ptr::begin(
                &raw mut (*MaybeSpecializationKey::op_arrow(specialized_from)).specialized_types,
            );
            for param in rt::values(GenericParameters::begin(params).__i_, GenericParameters::end_const(params).__i_) {
                let alias = rt::ok!(Declarations::DeclareType(param.name, *arg_types_iterator.op_deref()));
                Declarable::SetIsUserDefined(alias as *mut Declarable, false);
                __wrap_iter_Type_ptr_ptr::op_post_inc(&raw mut arg_types_iterator, 0);
            }
        }
        match (*decl).base.base.kind {
            ast_node_kind::kAbstractTypeDeclaration => {
                rt::temp!(t_4, MaybeSpecializationKey);
                rt::ok!(Self::ComputeType_AbstractTypeDeclaration_ptr(
                    AbstractTypeDeclaration::cast(&raw mut (*decl).base.base),
                    {
                        MaybeSpecializationKey::ctor(t_4.p(), specialized_from);
                        t_4.live()
                    }
                )) as *const Type
            }
            ast_node_kind::kTypeAliasDeclaration => {
                rt::temp!(t_5, MaybeSpecializationKey);
                rt::ok!(Self::ComputeType_TypeAliasDeclaration_ptr(
                    TypeAliasDeclaration::cast(&raw mut (*decl).base.base),
                    {
                        MaybeSpecializationKey::ctor(t_5.p(), specialized_from);
                        t_5.live()
                    }
                ))
            }
            ast_node_kind::kBitFieldStructDeclaration => {
                rt::temp!(t_6, MaybeSpecializationKey);
                rt::ok!(Self::ComputeType_BitFieldStructDeclaration_ptr(
                    BitFieldStructDeclaration::cast(&raw mut (*decl).base.base),
                    {
                        MaybeSpecializationKey::ctor(t_6.p(), specialized_from);
                        t_6.live()
                    }
                )) as *const Type
            }
            ast_node_kind::kClassDeclaration => {
                rt::temp!(t_7, MaybeSpecializationKey);
                rt::ok!(Self::ComputeType_ClassDeclaration_ptr(ClassDeclaration::cast(&raw mut (*decl).base.base), {
                    MaybeSpecializationKey::ctor(t_7.p(), specialized_from);
                    t_7.live()
                })) as *const Type
            }
            ast_node_kind::kStructDeclaration => {
                rt::temp!(t_8, MaybeSpecializationKey);
                rt::ok!(Self::ComputeType_StructDeclaration_ptr(StructDeclaration::cast(&raw mut (*decl).base.base), {
                    MaybeSpecializationKey::ctor(t_8.p(), specialized_from);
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
        let type_ = rt::ok!(Self::ComputeType((*decl).type_));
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

pub unsafe fn ComputeGeneratesType(ret: *mut string, opt_gen: *mut optional_string) {
    if !optional_string::__Cr_to_bool_const_cd2ea(opt_gen) {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    string::__Cr_ctor_string_ref_366d5(ret, optional_string::__Cr_op_deref_83742(opt_gen));
}

impl TypeVisitor {
    pub unsafe fn ComputeType_AbstractTypeDeclaration_ptr(
        decl: *mut AbstractTypeDeclaration,
        specialized_from: *mut MaybeSpecializationKey,
    ) -> *const AbstractType {
        let mut generates = rt::room!(string);
        {
            rt::temp!(t_1, optional_string);
            ComputeGeneratesType(&raw mut generates, {
                optional_string::__Cr_ctor_optional_string_ref_c1eb7(t_1.p(), &raw const (*decl).generates);
                t_1.live()
            });
        }
        let _generates = rt::guard(&raw mut generates);
        let mut parent_type: *const Type = std::ptr::null::<Type>();
        if (*decl).extends.to_bool() {
            parent_type = rt::ok!(Self::ComputeType(*optional_TypeExpression_ptr::op_deref(&raw mut (*decl).extends)));
            if TypeBase::IsUnionType(parent_type as *const TypeBase) {
                // UnionType::IsSupertypeOf requires that types can only extend from non-
                // union types in order to work correctly.
                {
                    ReportError_i8_array_ref_dd16(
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
                torque_ReportError_i8_array_ref_i8_array_ref_95_83fca(
                    c"cannot declare a transient type that is also constexpr".as_ptr() as *const [i8; 55],
                );
                return rt::nothing();
            };
        }
        let mut non_constexpr_version: *const Type = std::ptr::null::<Type>();
        if AbstractTypeDeclaration::IsConstexpr(decl) {
            let mut non_constexpr_name = rt::room!(QualifiedName);
            {
                rt::temp!(t_2, string);
                QualifiedName::ctor(&raw mut non_constexpr_name, {
                    GetNonConstexprName(t_2.p(), &raw const (*(*decl).base.name).value);
                    t_2.live()
                });
            }
            let _non_constexpr_name = rt::guard(&raw mut non_constexpr_name);
            let mut type_ = rt::ok!(Declarations::TryLookupType(&raw const non_constexpr_name));
            if type_.to_bool() {
                non_constexpr_version = *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut type_);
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
                    string::__Cr_ctor_string_ref_366d5(t_4.p(), &raw const generates);
                    t_4.live()
                },
                non_constexpr_version,
                {
                    MaybeSpecializationKey::ctor(t_5.p(), specialized_from);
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
        let mut pos_scope = rt::room!(ContextualVariable_e4cb_Scope);
        ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
            &raw mut pos_scope,
            &raw mut (*declaration).base.pos,
        );
        let _pos_scope = rt::guard(&raw mut pos_scope);
        let method = TorqueMacroDeclaration::DynamicCast(declaration as *mut AstNode);
        rt::large!(signature, Signature);
        rt::ok!(TypeVisitor::MakeSignature(signature, method as *const CallableDeclaration));
        let _signature = rt::guard(signature);
        vector_Identifier_ptr::insert(
            &raw mut (*signature).parameter_names,
            __wrap_iter_const_Identifier_ptr_ptr::new_Identifier_ptr_ptr_0(
                vector_Identifier_ptr::begin(&raw mut (*signature).parameter_names)
                    .op_add((*signature).implicit_count as isize),
            ),
            &mut MakeNode_Identifier_const_i8_ptr(*kThisParameterName.p()),
        );
        let body = *optional_Statement_ptr::__Cr_op_deref_e0d32(&raw mut (*method).body);
        let method_name: *const string = &raw const (*(*method).base.base.name).value;
        vector_const_Type_ptr::insert(
            &raw mut (*signature).parameter_types.types,
            __wrap_iter_const_Type_ptr_ptr::new_Type_ptr_ptr_0(
                vector_const_Type_ptr::begin(&raw mut (*signature).parameter_types.types)
                    .op_add((*signature).implicit_count as isize),
            ),
            &mut (container_type as *const Type),
        );
        let m: *mut Method = {
            rt::large_temp!(t_1, Signature);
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
        let mut position_scope = rt::room!(ContextualVariable_e4cb_Scope);
        ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
            &raw mut position_scope,
            &raw mut (*(decl as *mut AstNode)).pos,
        );
        let _position_scope = rt::guard(&raw mut position_scope);
        if __optional_storage_base_SpecializationKey_GenericType::has_value(
            &raw const (*specialized_from).base.base.base.base.base,
        ) {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_44917(
                    c"Bitfield struct specialization is not supported".as_ptr() as *const [i8; 48],
                );
                return rt::nothing();
            };
        }
        let parent = rt::ok!(Self::ComputeType((*decl).parent));
        if !rt::ok!(IsAnyUnsignedInteger(parent)) {
            {
                rt::temp!(t_1, string);
                {
                    torque_ReportError_i8_array_ref_string_i8_array_ref_string_ref_95_57833(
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
        let mut opt_size = rt::room!(optional_tuple_usize_string);
        rt::ok!(SizeOf(&raw mut opt_size, parent));
        let _opt_size = rt::guard(&raw mut opt_size);
        if !__optional_storage_base_tuple_usize_string::has_value(&raw const opt_size.base.base.base.base.base) {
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
        let size: usize = 8usize
            .wrapping_mul(*get_0_usize_string(optional_tuple_usize_string::__Cr_op_deref_e1566(&raw mut opt_size)));
        let type_ = TypeOracle::GetBitFieldStructType(parent, decl);
        // Iterate through all of the declared fields, checking their validity and
        // registering them on the newly-constructed BitFieldStructType instance.
        let mut offset: i32 = 0;
        let range_1: *mut vector_BitFieldDeclaration = &raw mut (*decl).fields;
        for field in
            rt::each(vector_BitFieldDeclaration::begin(range_1).__i_, vector_BitFieldDeclaration::end(range_1).__i_)
        {
            let mut field_position_scope = rt::room!(ContextualVariable_e4cb_Scope);
            ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
                &raw mut field_position_scope,
                &raw mut (*(*field).name_and_type.type_).base.pos,
            );
            let _field_position_scope = rt::guard(&raw mut field_position_scope);
            let field_type = rt::ok!(Self::ComputeType((*field).name_and_type.type_));
            if !rt::ok!(IsAllowedAsBitField(field_type)) {
                {
                    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_af42e(
                        c"Type not allowed as bitfield: ".as_ptr() as *const [i8; 31],
                        &raw mut (*(*field).name_and_type.name).value,
                    );
                    return rt::nothing();
                };
            }
            // Compute the maximum number of bits that could be used for a field of this
            // type. Booleans are a special case, not included in SizeOf, because their
            // runtime size is 32 bits but they should only occupy 1 bit as a bitfield.
            let mut field_type_size: usize = 0;
            if ((**(field_type as *const *const Type_vtable)).IsSubtypeOf)(
                field_type,
                rt::ok!(TypeOracle::GetBoolType()),
            ) {
                field_type_size = 1;
            } else {
                let mut opt_field_type_size = rt::room!(optional_tuple_usize_string);
                rt::ok!(SizeOf(&raw mut opt_field_type_size, field_type));
                let _opt_field_type_size = rt::guard(&raw mut opt_field_type_size);
                if !__optional_storage_base_tuple_usize_string::has_value(
                    &raw const opt_field_type_size.base.base.base.base.base,
                ) {
                    {
                        rt::temp!(t_3, string);
                        {
                            torque_ReportError_i8_array_ref_string_i8_array_ref_string_ref_95_6abc8(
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
                field_type_size = 8usize.wrapping_mul(*get_0_usize_string(
                    optional_tuple_usize_string::__Cr_op_deref_e1566(&raw mut opt_field_type_size),
                ));
            }
            if (*field).num_bits < 1 || (*field).num_bits as usize > field_type_size {
                {
                    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_4c457(
                        c"Invalid number of bits for ".as_ptr() as *const [i8; 28],
                        &raw mut (*(*field).name_and_type.name).value,
                    );
                    return rt::nothing();
                };
            }
            offset = optional_i32::__Cr_value_or_i32_ref_i32_ref_const_557_3ad14(
                &raw const (*field).offset,
                &raw mut offset,
            );
            if offset < 0 || (offset as usize).wrapping_add((*field).num_bits as usize) > size {
                {
                    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_3c866(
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
                MaybeSpecializationKey::ctor(t_1.p(), specialized_from);
                t_1.live()
            }))
        };
        let mut struct_namespace_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Namespace_ptr(
            &raw mut struct_namespace_scope,
            AggregateType::nspace(struct_type as *const AggregateType),
        );
        let _struct_namespace_scope = rt::guard(&raw mut struct_namespace_scope);
        let mut decl_position_activator = rt::room!(ContextualVariable_e4cb_Scope);
        ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
            &raw mut decl_position_activator,
            &raw mut (*(decl as *mut AstNode)).pos,
        );
        let _decl_position_activator = rt::guard(&raw mut decl_position_activator);
        let mut offset = ResidueClass::new(0, ResidueClass::kMaxModulusLog2);
        let range_1: *mut vector_StructFieldExpression = &raw mut (*decl).fields;
        for field in
            rt::each(vector_StructFieldExpression::begin(range_1).__i_, vector_StructFieldExpression::end(range_1).__i_)
        {
            let mut position_activator = rt::room!(ContextualVariable_e4cb_Scope);
            ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
                &raw mut position_activator,
                &raw mut (*(*field).name_and_type.type_).base.pos,
            );
            let _position_activator = rt::guard(&raw mut position_activator);
            let field_type = rt::ok!(Self::ComputeType((*field).name_and_type.type_));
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
                f.index = optional_ClassFieldIndexInfo::new_nullopt_t(nullopt);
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
            let mut optional_size = rt::room!(optional_tuple_usize_string);
            rt::ok!(SizeOf(&raw mut optional_size, f.name_and_type.type_));
            let _optional_size = rt::guard(&raw mut optional_size);
            {
                rt::temp!(t_2, Field);
                AggregateType::RegisterField(struct_type as *mut AggregateType, {
                    Field::torque_ctor_Field_ref_d44ae(t_2.p(), &raw const f);
                    t_2.live()
                })
            };
            // Offsets are assigned based on an assumption of no space between members.
            // This might lead to invalid alignment in some cases, but most structs are
            // never actually packed in memory together (they just represent a batch of
            // CSA TNode values that should be passed around together). For any struct
            // that is used as a class field, we verify its offsets when setting up the
            // class type.
            if __optional_storage_base_tuple_usize_string::has_value(&raw const optional_size.base.base.base.base.base)
            {
                let mut field_size: usize = 0;
                tuple_usize_ref___ignore_type_ref::op_assign_usize_string_0(
                    &mut tie_usize_const___ignore_type(&raw mut field_size, ignore_.p()),
                    optional_tuple_usize_string::__Cr_op_deref_e1566(&raw mut optional_size),
                );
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
        let is_shape: bool = op_and_ClassFlags_ref_ClassFlag(flags, class_flag::kIsShape).to_i32() != 0;
        let mut generates = rt::room!(string);
        string::__Cr_ctor_string_ref_366d5(&raw mut generates, &raw const (*(*decl).base.name).value);
        let _generates = rt::guard(&raw mut generates);
        let super_type = rt::ok!(Self::ComputeType((*decl).super_));
        if is_shape {
            if op_and_ClassFlags_ref_ClassFlag(flags, class_flag::kExtern).op_lnot() {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_7c001(
                        c"Shapes must be extern, add \"extern\" to the declaration.".as_ptr() as *const [i8; 56],
                    );
                    return rt::nothing();
                };
            }
            if op_and_ClassFlags_ref_ClassFlag(flags, class_flag::kUndefinedLayout).to_i32() != 0 {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_b8671(
                        c"Shapes need to define their layout.".as_ptr() as *const [i8; 36],
                    );
                    return rt::nothing();
                };
            }
            let super_class = ClassType::torque_DynamicCast_TypeBase_ptr_1698a(super_type as *const TypeBase);
            if super_class.is_null()
                || !Type::IsSubtypeOf(super_class as *const Type, rt::ok!(TypeOracle::GetJSObjectType()))
            {
                {
                    rt::temp!(t_3, MessageBuilder);
                    {
                        MessageBuilder::Throw({
                            rt::ok!(torque_Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80_d8a9e(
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
                &raw mut generates,
                AggregateType::name(super_class as *const AggregateType),
            );
        }
        if super_type != rt::ok!(TypeOracle::GetStrongTaggedType()) {
            let super_class = ClassType::torque_DynamicCast_TypeBase_ptr_1698a(super_type as *const TypeBase);
            if super_class.is_null() {
                {
                    ReportError_i8_array_ref_c272(
                        c"class \"".as_ptr() as *const [i8; 8],
                        &raw mut (*(*decl).base.name).value,
                        c"\" must extend either StrongTagged or an already declared class".as_ptr() as *const [i8; 63],
                    );
                    return rt::nothing();
                };
            }
            if ClassType::HasUndefinedLayout(super_class)
                && op_and_ClassFlags_ref_ClassFlag(flags, class_flag::kUndefinedLayout).op_lnot()
            {
                {
                    rt::temp!(t_4, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            Error_i8_array_ref_c334(
                                t_4.p(),
                                c"Class \"".as_ptr() as *const [i8; 8],
                                &raw mut (*(*decl).base.name).value,
                                c"\" defines its layout but extends a class which does not".as_ptr() as *const [i8; 56],
                            );
                            t_4.live()
                        },
                        (*(decl as *mut AstNode)).pos,
                    )
                };
            }
            if op_and_ClassFlags_ref_ClassFlag(flags, class_flag::kExport).to_i32() != 0
                && !(ClassType::ShouldExport(super_class) || ClassType::IsExtern(super_class))
            {
                {
                    rt::temp!(t_5, MessageBuilder);
                    Error_i8_array_ref_3780(
                        t_5.p(),
                        c"cannot export class ".as_ptr() as *const [i8; 21],
                        &raw mut (*decl).base.name,
                        c" because superclass is neither @export or extern".as_ptr() as *const [i8; 49],
                    );
                    t_5.live()
                };
            }
        }
        if op_and_ClassFlags_ref_ClassFlag(flags, class_flag::kExport).to_i32() != 0
            && op_and_ClassFlags_ref_ClassFlag(flags, class_flag::kUndefinedLayout).to_i32() != 0
        {
            {
                rt::temp!(t_6, MessageBuilder);
                Error_i8_array_ref_ea4e(
                    t_6.p(),
                    c"Class \"".as_ptr() as *const [i8; 8],
                    &raw mut (*(*decl).base.name).value,
                    c"\" requires a layout but doesn't have one".as_ptr() as *const [i8; 41],
                );
                t_6.live()
            };
        }
        if op_and_ClassFlags_ref_ClassFlag(flags, class_flag::kExtern).to_i32() != 0 {
            if optional_string::__Cr_to_bool_const_cd2ea(&raw const (*decl).generates) {
                let mut explicit_generates = rt::room!(string);
                {
                    rt::temp!(t_7, optional_string);
                    ComputeGeneratesType(&raw mut explicit_generates, {
                        optional_string::__Cr_ctor_optional_string_ref_c1eb7(t_7.p(), &raw const (*decl).generates);
                        t_7.live()
                    });
                }
                let _explicit_generates = rt::guard(&raw mut explicit_generates);
                if op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const explicit_generates, &raw const generates)
                {
                    {
                        rt::temp!(t_8, MessageBuilder);
                        torque_Lint_i8_array_ref_string_ref_i8_array_ref_string_ref_84_2ee3f(
                            t_8.p(),
                            c"Unnecessary 'generates' clause for class ".as_ptr() as *const [i8; 42],
                            &raw mut (*(*decl).base.name).value,
                        );
                        t_8.live()
                    };
                }
                string::__Cr_op_assign_string_ref_d0e05(&raw mut generates, &raw const explicit_generates);
            }
            if op_and_ClassFlags_ref_ClassFlag(flags, class_flag::kExport).to_i32() != 0 {
                {
                    rt::temp!(t_9, MessageBuilder);
                    torque_Error_i8_array_ref_i8_array_ref_80_bcb87(
                        t_9.p(),
                        c"cannot export a class that is marked extern".as_ptr() as *const [i8; 44],
                    );
                    t_9.live()
                };
            }
        } else {
            if optional_string::__Cr_to_bool_const_cd2ea(&raw const (*decl).generates) {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_15ea6(
                        c"Only extern classes can specify a generated type.".as_ptr() as *const [i8; 50],
                    );
                    return rt::nothing();
                };
            }
            if super_type != rt::ok!(TypeOracle::GetStrongTaggedType()) {
                if op_and_ClassFlags_ref_ClassFlag(flags, class_flag::kUndefinedLayout).to_i32() != 0 {
                    {
                        rt::temp!(t_10, MessageBuilder);
                        torque_Error_i8_array_ref_i8_array_ref_80_09a78(
                            t_10.p(),
                            c"non-external classes must have defined layouts".as_ptr() as *const [i8; 47],
                        );
                        t_10.live()
                    };
                }
            }
        }
        if op_and_ClassFlags_ref_ClassFlag(flags, class_flag::kExtern).op_lnot()
            && op_and_ClassFlags_ref_ClassFlag(flags, class_flag::kHasSameInstanceTypeAsParent).to_i32() != 0
        {
            {
                rt::temp!(t_11, MessageBuilder);
                torque_Error_i8_array_ref_i8_array_ref_80_39baa(
                    t_11.p(),
                    c"non-extern Torque-defined classes must have unique instance types".as_ptr() as *const [i8; 66],
                );
                t_11.live()
            };
        }
        if op_and_ClassFlags_ref_ClassFlag(flags, class_flag::kHasSameInstanceTypeAsParent).to_i32() != 0
            && !(op_and_ClassFlags_ref_ClassFlag(flags, class_flag::kDoNotGenerateCast).to_i32() != 0
                || op_and_ClassFlags_ref_ClassFlag(flags, class_flag::kIsShape).to_i32() != 0)
        {
            {
                rt::temp!(t_12, MessageBuilder);
                torque_Error_i8_array_ref_i8_array_ref_80_eb001(
                    t_12.p(),
                    c"classes that inherit their instance type must be annotated with @doNotGenerateCast".as_ptr()
                        as *const [i8; 83],
                );
                t_12.live()
            };
        }
        TypeOracle::GetClassType(
            super_type,
            &raw const (*(*decl).base.name).value,
            flags,
            &raw const generates,
            decl,
            alias,
        )
    }

    pub unsafe fn ComputeType(type_expression: *mut TypeExpression) -> *const Type {
        let basic = BasicTypeExpression::DynamicCast(type_expression as *mut AstNode);
        if !basic.is_null() {
            let mut qualified_name = rt::room!(QualifiedName);
            {
                rt::temp!(t_1, vector_string);
                rt::temp!(t_2, string);
                QualifiedName::ctor_vector_string(
                    &raw mut qualified_name,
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
            let _qualified_name = rt::guard(&raw mut qualified_name);
            let args: *mut vector_TypeExpression_ptr = &raw mut (*basic).generic_arguments;
            let mut type_ = std::ptr::null::<Type>();
            let mut pos = SourcePosition::Invalid();
            if vector_TypeExpression_ptr::empty(args) {
                let alias = rt::ok!(Declarations::LookupTypeAlias(&raw const qualified_name));
                type_ = rt::ok!(TypeAlias::type_(alias));
                pos = TypeAlias::GetDeclarationPosition(alias);
                if GlobalContext::collect_kythe_data() {
                    if Declarable::IsUserDefined(alias as *const Declarable) {
                        KytheData::AddTypeUse((*(*basic).name).base.pos, alias as *const Declarable);
                    }
                }
            } else {
                let generic_type = rt::ok!(Declarations::LookupUniqueGenericType(&raw const qualified_name));
                {
                    rt::temp!(t_3, vector_const_Type_ptr);
                    type_ = rt::ok!(TypeOracle::GetGenericTypeInstance(generic_type, {
                        rt::ok!(Self::ComputeTypeVector(t_3.p(), args));
                        t_3.live()
                    }));
                }
                pos = (*(*GenericDeclarable_const_Type_ptr_f4d5::declaration(
                    generic_type as *const GenericDeclarable_const_Type_ptr_f4d5,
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
        let union_type = UnionTypeExpression::DynamicCast(type_expression as *mut AstNode);
        if !union_type.is_null() {
            return rt::ok!(TypeOracle::GetUnionType_Type_ptr(
                rt::ok!(Self::ComputeType((*union_type).a)),
                rt::ok!(Self::ComputeType((*union_type).b))
            ));
        }
        let function_type_exp = FunctionTypeExpression::DynamicCast(type_expression as *mut AstNode);
        if !function_type_exp.is_null() {
            let mut argument_types = vector_const_Type_ptr::new();
            let _argument_types = rt::guard(&raw mut argument_types);
            let range_1: *mut vector_TypeExpression_ptr = &raw mut (*function_type_exp).parameters;
            for type_exp in
                rt::values(vector_TypeExpression_ptr::begin(range_1).__i_, vector_TypeExpression_ptr::end(range_1).__i_)
            {
                vector_const_Type_ptr::__Cr_push_back_Type_ptr_ref_9538b(
                    &raw mut argument_types,
                    &mut rt::ok!(Self::ComputeType(type_exp)),
                );
            }
            return rt::ok!(TypeOracle::GetBuiltinPointerType(
                &mut rt::scoped(vector_const_Type_ptr::new_vector_const_Type_ptr_ref(&raw mut argument_types)).0,
                rt::ok!(Self::ComputeType((*function_type_exp).return_type))
            )) as *const Type;
        }
        let precomputed = PrecomputedTypeExpression::cast(type_expression as *mut AstNode);
        (*precomputed).type_
    }

    pub unsafe fn MakeSignature(ret: *mut Signature, declaration: *const CallableDeclaration) {
        let mut definition_vector = LabelDeclarationVector::new();
        let _definition_vector = rt::guard(&raw mut definition_vector);
        let range_1: *const LabelAndTypesVector = &raw const (*declaration).labels;
        for label in rt::each(LabelAndTypesVector::begin(range_1).__i_, LabelAndTypesVector::end_const(range_1).__i_) {
            let mut def = rt::room!(LabelDeclaration);
            def.name = (*label).name;
            rt::ok!(Self::ComputeTypeVector(&raw mut def.types, &raw const (*label).types));
            let _def = rt::guard(&raw mut def);
            LabelDeclarationVector::push_back(&raw mut definition_vector, &raw const def);
        }
        let mut arguments_variable = optional_string::__Cr_new_590fe();
        let _arguments_variable = rt::guard(&raw mut arguments_variable);
        if (*declaration).parameters.has_varargs {
            optional_string::__Cr_op_assign_string_ref_0_string_ref_444_24273(
                &raw mut arguments_variable,
                &raw const (*declaration).parameters.arguments_variable,
            );
        }
        {
            rt::temp!(t_1, vector_Identifier_ptr);
            rt::temp!(t_2, optional_string);
            rt::temp!(t_3, ParameterTypes);
            rt::temp!(t_5, LabelDeclarationVector);
            Signature::ctor_vector_Identifier_ptr(
                ret,
                {
                    vector_Identifier_ptr::ctor(t_1.p(), &raw const (*declaration).parameters.names);
                    t_1.live()
                },
                {
                    optional_string::__Cr_ctor_optional_string_ref_c1eb7(t_2.p(), &raw const arguments_variable);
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
                    LabelDeclarationVector::ctor(t_5.p(), &raw const definition_vector);
                    t_5.live()
                },
                (*declaration).transitioning,
            );
        }
        let _result = rt::guard(ret);
        _result.forget();
    }

    pub unsafe fn VisitClassFieldsAndMethods(class_type: *mut ClassType, class_declaration: *const ClassDeclaration) {
        let super_class = ClassType::GetSuperClass(class_type);
        let mut class_offset = ResidueClass::new(0, ResidueClass::kMaxModulusLog2);
        let mut header_size: usize = 0;
        if !super_class.is_null() {
            class_offset = rt::ok!(ClassType::size(super_class));
            header_size = rt::ok!(ClassType::header_size(super_class));
        }
        let range_1: *const vector_ClassFieldExpression = &raw const (*class_declaration).fields;
        for field_expression in rt::each(
            vector_ClassFieldExpression::begin_const(range_1).__i_,
            vector_ClassFieldExpression::end_const(range_1).__i_,
        ) {
            let mut position_activator = rt::room!(ContextualVariable_e4cb_Scope);
            ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
                &raw mut position_activator,
                &raw mut (*(*field_expression).name_and_type.type_).base.pos,
            );
            let _position_activator = rt::guard(&raw mut position_activator);
            let field_type = rt::ok!(Self::ComputeType((*field_expression).name_and_type.type_));
            if ClassType::IsShape(class_type) {
                if !((**(field_type as *const *const Type_vtable)).IsSubtypeOf)(
                    field_type,
                    rt::ok!(TypeOracle::GetObjectType()),
                ) {
                    {
                        torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_44a79(
                            c"in-object properties only support subtypes of Object, but found type ".as_ptr()
                                as *const [i8; 70],
                            field_type,
                        );
                        return rt::nothing();
                    };
                }
                if (*field_expression).custom_weak_marking {
                    {
                        torque_ReportError_i8_array_ref_i8_array_ref_95_c7aae(
                            c"in-object properties cannot use @customWeakMarking".as_ptr() as *const [i8; 51],
                        );
                        return rt::nothing();
                    };
                }
            }
            let mut array_length = (*field_expression).index;
            let mut index_is_constant: bool = false;
            if optional_ClassFieldIndexInfo::to_bool(&raw const array_length) {
                if !IntegerLiteralExpression::DynamicCast(
                    (*optional_ClassFieldIndexInfo::op_arrow(&raw mut array_length)).expr as *mut AstNode,
                )
                .is_null()
                {
                    index_is_constant = true;
                } else {
                    let identifier = IdentifierExpression::DynamicCast(
                        (*optional_ClassFieldIndexInfo::op_arrow(&raw mut array_length)).expr as *mut AstNode,
                    );
                    if !identifier.is_null() {
                        let mut qualified_name = rt::room!(QualifiedName);
                        {
                            rt::temp!(t_1, vector_string);
                            rt::temp!(t_2, string);
                            QualifiedName::ctor_vector_string(
                                &raw mut qualified_name,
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
                        let _qualified_name = rt::guard(&raw mut qualified_name);
                        let mut values = rt::room!(vector_Value_ptr);
                        rt::ok!(Declarations::TryLookup_Value(&raw mut values, &raw const qualified_name));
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
            if optional_ClassFieldIndexInfo::to_bool(&raw const (*field).index) {
                // Validate that a value at any index in a packed array is aligned
                // correctly, since it is possible to define a struct whose size is not a
                // multiple of its alignment.
                rt::ok!(Field::ValidateAlignment(
                    field,
                    op_add(&raw const class_offset, &op_mul(&raw const field_size, &ResidueClass::Unknown()))
                ));
                let literal = IntegerLiteralExpression::DynamicCast(
                    (*optional_ClassFieldIndexInfo::op_arrow_const(&raw const (*field).index)).expr as *mut AstNode,
                );
                if !literal.is_null() {
                    let mut value: optional_usize = (*literal).value.TryTo_usize();
                    if value.__Cr_to_bool_const_6818e() {
                        ResidueClass::op_mul_assign(
                            &raw mut field_size,
                            &ResidueClass::new(
                                *optional_usize::__Cr_op_deref_9e926(&raw mut value),
                                ResidueClass::kMaxModulusLog2,
                            ),
                        );
                    } else {
                        {
                            rt::temp!(t_6, MessageBuilder);
                            MessageBuilder::Position(
                                {
                                    torque_Error_i8_array_ref_i8_array_ref_80_99ba4(
                                        t_6.p(),
                                        c"Not a valid field index".as_ptr() as *const [i8; 24],
                                    );
                                    t_6.live()
                                },
                                (*field).pos,
                            )
                        };
                    }
                } else {
                    ResidueClass::op_mul_assign(&raw mut field_size, &ResidueClass::Unknown());
                }
            }
            rt::ok!(Field::ValidateAlignment(field, class_offset));
            ResidueClass::op_add_assign(&raw mut class_offset, &raw const field_size);
            // In-object properties are not considered part of the header.
            if ResidueClass::SingleValue(&raw const class_offset).__Cr_to_bool_const_6818e()
                && !ClassType::IsShape(class_type)
            {
                header_size =
                    *optional_usize::__Cr_op_deref_7f3d7(&mut ResidueClass::SingleValue(&raw const class_offset));
            }
            if !optional_ClassFieldIndexInfo::to_bool(&raw const (*field).index)
                && !ResidueClass::SingleValue(&raw const class_offset).__Cr_to_bool_const_6818e()
            {
                {
                    rt::temp!(t_7, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            torque_Error_i8_array_ref_i8_array_ref_80_a0b68(
                                t_7.p(),
                                c"Indexed fields have to be at the end of the object".as_ptr() as *const [i8; 51],
                            );
                            t_7.live()
                        },
                        (*field).pos,
                    )
                };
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

    pub unsafe fn ComputeTypeForStructExpression(
        type_expression: *mut TypeExpression,
        term_argument_types: *const vector_const_Type_ptr,
    ) -> *const Type {
        let basic = BasicTypeExpression::DynamicCast(type_expression as *mut AstNode);
        if basic.is_null() {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_c7aae(
                    c"expected basic type expression referring to struct".as_ptr() as *const [i8; 51],
                );
                return rt::nothing();
            };
        }
        let mut qualified_name = rt::room!(QualifiedName);
        {
            rt::temp!(t_1, vector_string);
            rt::temp!(t_2, string);
            QualifiedName::ctor_vector_string(
                &raw mut qualified_name,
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
        let _qualified_name = rt::guard(&raw mut qualified_name);
        let mut maybe_generic_type = rt::ok!(Declarations::TryLookupGenericType(&raw const qualified_name));
        let decl: *mut StructDeclaration = if maybe_generic_type.to_bool() {
            StructDeclaration::DynamicCast(
                &raw mut (*GenericDeclarable_const_Type_ptr_f4d5::declaration(*optional_GenericType_ptr::op_deref(
                    &raw mut maybe_generic_type,
                )
                    as *const GenericDeclarable_const_Type_ptr_f4d5))
                .base
                .base,
            )
        } else {
            std::ptr::null_mut::<StructDeclaration>()
        };
        // Compute types of non-generic structs as usual
        if !(maybe_generic_type.to_bool() && !decl.is_null()) {
            let type_ = rt::ok!(Self::ComputeType(type_expression));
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
        let generic_type = *optional_GenericType_ptr::op_deref(&raw mut maybe_generic_type);
        let mut explicit_type_arguments = rt::room!(vector_const_Type_ptr);
        rt::ok!(Self::ComputeTypeVector(&raw mut explicit_type_arguments, &raw const (*basic).generic_arguments));
        let _explicit_type_arguments = rt::guard(&raw mut explicit_type_arguments);
        let mut term_parameters = vector_TypeExpression_ptr::new();
        let _term_parameters = rt::guard(&raw mut term_parameters);
        let fields: *mut vector_StructFieldExpression = &raw mut (*decl).fields;
        vector_TypeExpression_ptr::reserve(&raw mut term_parameters, vector_StructFieldExpression::size(fields));
        for field in
            rt::each(vector_StructFieldExpression::begin(fields).__i_, vector_StructFieldExpression::end(fields).__i_)
        {
            vector_TypeExpression_ptr::__Cr_push_back_TypeExpression_ptr_ref_92428(
                &raw mut term_parameters,
                &raw const (*field).name_and_type.type_,
            );
        }
        let mut generic_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Scope_ptr(
            &raw mut generic_scope,
            Declarable::ParentScope(generic_type as *const Declarable),
        );
        let _generic_scope = rt::guard(&raw mut generic_scope);
        let mut inference = rt::room!(TypeArgumentInference);
        {
            rt::temp!(t_3, vector_optional_const_Type_ptr);
            rt::ok!(TypeArgumentInference::ctor(
                &raw mut inference,
                GenericDeclarable_const_Type_ptr_f4d5::generic_parameters(
                    generic_type as *const GenericDeclarable_const_Type_ptr_f4d5
                ),
                &raw const explicit_type_arguments,
                &raw const term_parameters,
                {
                    TransformVector_204f(t_3.p(), term_argument_types);
                    t_3.live()
                }
            ));
        }
        let _inference = rt::guard(&raw mut inference);
        if TypeArgumentInference::HasFailed(&raw const inference) {
            {
                ReportError_i8_array_ref_7f9b(
                    c"failed to infer type arguments for struct ".as_ptr() as *const [i8; 43],
                    &raw mut (*basic).name,
                    c" initialization: ".as_ptr() as *const [i8; 18],
                    TypeArgumentInference::GetFailureReason(&raw mut inference),
                );
                return rt::nothing();
            };
        }
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::AddDefinition(
                (*type_expression).base.pos,
                (*(*GenericDeclarable_const_Type_ptr_f4d5::declaration(
                    generic_type as *const GenericDeclarable_const_Type_ptr_f4d5,
                ))
                .name)
                    .base
                    .pos,
            );
        }
        {
            rt::temp!(t_4, vector_const_Type_ptr);
            StructType::cast(rt::ok!(TypeOracle::GetGenericTypeInstance(generic_type, {
                TypeArgumentInference::GetResult(t_4.p(), &raw const inference);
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
            vector_const_Type_ptr::__Cr_push_back_Type_ptr_ref_9538b(ret, &mut rt::ok!(Self::ComputeType(t)));
        }
        _result.forget();
    }
}
