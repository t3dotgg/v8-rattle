// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/type-oracle.cc, src/torque/type-oracle.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::string::string;
use crate::src::torque::ast::{BitFieldStructDeclaration, ClassDeclaration, StructDeclaration};
use crate::src::torque::constants::{
    ARGUMENTS_TYPE_STRING, BOOL_TYPE_STRING, BUILTIN_POINTER_TYPE_STRING, CONSTEXPR_BOOL_TYPE_STRING,
    CONSTEXPR_INSTANCE_TYPE_TYPE_STRING, CONSTEXPR_STRING_TYPE_STRING, CONST_FLOAT64_TYPE_STRING,
    CONST_INT31_TYPE_STRING, CONST_INT32_TYPE_STRING, CONST_REFERENCE_TYPE_STRING, CONST_SLICE_TYPE_STRING,
    CONST_STRING_TYPE_STRING, CONTEXT_TYPE_STRING, CPPHEAPPTR_TYPE_STRING, EXTERNALPTR_TYPE_STRING,
    FLOAT64_OR_UNDEFINED_OR_HOLE_TYPE_STRING, FLOAT64_TYPE_STRING, GENERIC_TYPE_INSTANTIATION_NAMESPACE_STRING,
    HEAP_OBJECT_TYPE_STRING, INT16_TYPE_STRING, INT32_TYPE_STRING, INT64_TYPE_STRING, INT8_TYPE_STRING,
    INTEGER_LITERAL_TYPE_STRING, INTPTR_TYPE_STRING, JSANY_TYPE_STRING, JSOBJECT_TYPE_STRING, JS_FUNCTION_TYPE_STRING,
    LAZY_TYPE_STRING, MUTABLE_REFERENCE_TYPE_STRING, MUTABLE_SLICE_TYPE_STRING, NATIVE_CONTEXT_TYPE_STRING,
    NEVER_TYPE_STRING, NO_CONTEXT_TYPE_STRING, NUMBER_TYPE_STRING, OBJECT_TYPE_STRING, PROTECTEDPTR_TYPE_STRING,
    RAWPTR_TYPE_STRING, SMI_TAGGED_TYPE_STRING, SMI_TYPE_STRING, STRING_TYPE_STRING, STRONG_TAGGED_TYPE_STRING,
    TAGGED_TYPE_STRING, TAGGED_ZERO_PATTERN_TYPE_STRING, TORQUE_INTERNAL_NAMESPACE_STRING, TRUSTEDPTR_TYPE_STRING,
    UINT16_TYPE_STRING, UINT31_TYPE_STRING, UINT32_TYPE_STRING, UINT64_TYPE_STRING, UINT8_TYPE_STRING,
    UINTPTR_TYPE_STRING, UNINITIALIZED_HEAP_OBJECT_TYPE_STRING, VOID_TYPE_STRING, WEAK_TYPE_STRING,
};
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    make_unique_Namespace_i8_ptr_ref_0, unique_ptr_AbstractType, unique_ptr_AggregateType,
    unique_ptr_BitFieldStructType, unique_ptr_ClassType, unique_ptr_StructType, unique_ptr_TopType, unique_ptr_Type,
};
use crate::src::torque::copies::lib::__optional::optional::{
    MaybeSpecializationKey, optional_const_Callable_ptr, optional_const_Type_ptr,
};
use crate::src::torque::copies::lib::__vector::comparison::op_eq_const_Type_ptr_2185;
use crate::src::torque::copies::lib::__vector::vector::{
    GenericParameters, vector_GenericCallable_ptr, vector_const_BuiltinPointerType_ptr, vector_const_ClassType_ptr,
    vector_const_Type_ptr, vector_unique_ptr_AggregateType, vector_unique_ptr_BitFieldStructType,
    vector_unique_ptr_Namespace, vector_unique_ptr_Type,
};
use crate::src::torque::copies::lib::initializer_list::initializer_list_const_Type_ptr;
use crate::src::torque::copies::src::base::contextual::{
    ContextualVariable_CurrentScope_Scope_ptr, ContextualVariable_CurrentScope_Scope_ptr_Scope,
    ContextualVariable_TypeOracle_TypeOracle,
};
use crate::src::torque::copies::src::base::flags::{AbstractTypeFlags, ClassFlags};
use crate::src::torque::declarable::{
    Callable, CurrentNamespace, Declarable, GenericDeclarable_Callable_ptr_6e9c, GenericDeclarable_const_Type_ptr_f4d5,
    GenericType, Namespace, QualifiedName, TypeAlias,
};
use crate::src::torque::declarations::{Declarations, kFromConstexprMacroName};
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::types::{
    AbstractType, AggregateType, AggregateType_vtable, BitFieldStructType, BuiltinPointerType, ClassType, Signature,
    SpecializationKey_GenericType, StructType, TopType, Type, TypeBase, Type_vtable, UnionType,
};
use crate::src::torque::utils::{Deduplicator_BuiltinPointerType, Deduplicator_UnionType, ReportError_i8_array_ref_ccb7};

impl TypeOracle {
    // static
    pub unsafe fn GetAggregateTypes() -> *const vector_unique_ptr_AggregateType {
        &raw const (*ContextualVariable_TypeOracle_TypeOracle::Get()).aggregate_types_
    }

    // static
    pub unsafe fn GetBitFieldStructTypes() -> *const vector_unique_ptr_BitFieldStructType {
        &raw const (*ContextualVariable_TypeOracle_TypeOracle::Get()).bit_field_struct_types_
    }

    // static
    pub unsafe fn FinalizeAggregateTypes() {
        let mut current: usize = 0;
        while current
            != vector_unique_ptr_AggregateType::size(
                &raw const (*ContextualVariable_TypeOracle_TypeOracle::Get()).aggregate_types_,
            )
        {
            let p: *mut unique_ptr_AggregateType = vector_unique_ptr_AggregateType::op_index(
                &raw mut (*ContextualVariable_TypeOracle_TypeOracle::Get()).aggregate_types_,
                current,
            );
            current = current.wrapping_add(1);
            let this_1 = (*p).op_arrow() as *const AggregateType;
            rt::ok!(((**(this_1 as *const *const AggregateType_vtable)).Finalize)(this_1));
        }
    }

    // static
    pub unsafe fn GetGenericTypeInstance(
        generic_type: *mut GenericType,
        arg_types: *mut vector_const_Type_ptr,
    ) -> *const Type {
        let params: *const GenericParameters = GenericDeclarable_const_Type_ptr_f4d5::generic_parameters(
            generic_type as *const GenericDeclarable_const_Type_ptr_f4d5,
        );
        if GenericParameters::size(params) != vector_const_Type_ptr::size(arg_types) {
            {
                ReportError_i8_array_ref_ccb7(
                    c"Generic struct takes ".as_ptr() as *const [i8; 22],
                    &mut GenericParameters::size(params),
                    c" parameters, but ".as_ptr() as *const [i8; 18],
                    &mut vector_const_Type_ptr::size(arg_types),
                    c" were given".as_ptr() as *const [i8; 12],
                );
                return rt::nothing();
            };
        }
        let mut specialization = GenericDeclarable_const_Type_ptr_f4d5::GetSpecialization(
            generic_type as *const GenericDeclarable_const_Type_ptr_f4d5,
            arg_types,
        );
        if specialization.to_bool() {
            *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut specialization)
        } else {
            let mut type_: *const Type = std::ptr::null::<Type>();
            // AddSpecialization can raise an error, which should be reported in the
            // scope of the code requesting the specialization, not the generic type's
            // parent scope, hence the following block.
            {
                let requester_scope = *ContextualVariable_CurrentScope_Scope_ptr::Get();
                let mut generic_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
                ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Scope_ptr(
                    &raw mut generic_scope,
                    Declarable::ParentScope(generic_type as *const Declarable),
                );
                let _generic_scope = rt::guard(&raw mut generic_scope);
                {
                    rt::temp!(t_1, SpecializationKey_GenericType);
                    rt::temp!(t_3, MaybeSpecializationKey);
                    type_ = rt::ok!(TypeVisitor::ComputeType_TypeDeclaration_ptr(
                        GenericDeclarable_const_Type_ptr_f4d5::declaration(
                            generic_type as *const GenericDeclarable_const_Type_ptr_f4d5
                        ),
                        {
                            *t_3.p() = MaybeSpecializationKey::new_SpecializationKey_GenericType_0({
                                let v_2 = t_1.p();
                                (*v_2).generic = generic_type;
                                vector_const_Type_ptr::ctor_vector_const_Type_ptr_ref(
                                    &raw mut (*v_2).specialized_types,
                                    arg_types,
                                );
                                t_1.live()
                            });
                            t_3.live()
                        },
                        requester_scope
                    ));
                }
            }
            rt::ok!(GenericDeclarable_const_Type_ptr_f4d5::AddSpecialization(
                generic_type as *mut GenericDeclarable_const_Type_ptr_f4d5,
                arg_types,
                type_
            ));
            type_
        }
    }

    // static
    pub unsafe fn CreateGenericTypeInstantiationNamespace() -> *mut Namespace {
        vector_unique_ptr_Namespace::push_back(
            &raw mut (*ContextualVariable_TypeOracle_TypeOracle::Get()).generic_type_instantiation_namespaces_,
            &mut rt::scoped(make_unique_Namespace_i8_ptr_ref_0(*GENERIC_TYPE_INSTANTIATION_NAMESPACE_STRING.p())).0,
        );
        (*vector_unique_ptr_Namespace::back(
            &raw mut (*ContextualVariable_TypeOracle_TypeOracle::Get()).generic_type_instantiation_namespaces_,
        ))
        .get()
    }

    // static
    pub unsafe fn GetClasses(ret: *mut vector_const_ClassType_ptr) {
        *ret = vector_const_ClassType_ptr::new();
        let _result = rt::guard(ret);
        let range_1: *mut vector_unique_ptr_AggregateType =
            &raw mut (*ContextualVariable_TypeOracle_TypeOracle::Get()).aggregate_types_;
        for t in rt::each(
            vector_unique_ptr_AggregateType::begin(range_1).__i_,
            vector_unique_ptr_AggregateType::end(range_1).__i_,
        ) {
            let class_type = ClassType::torque_DynamicCast_TypeBase_ptr_7b8b7((*t).get() as *mut TypeBase);
            if !class_type.is_null() {
                vector_const_ClassType_ptr::push_back(ret, &raw const class_type as *const *const ClassType);
            }
        }
        _result.forget();
    }

    pub unsafe fn MatchReferenceGeneric(reference_type: *const Type, is_const: *mut bool) -> optional_const_Type_ptr {
        let type_ = Type::MatchUnaryGeneric(reference_type, rt::ok!(Self::GetMutableReferenceGeneric()));
        if type_.to_bool() {
            if !is_const.is_null() {
                *is_const = false;
            }
            return type_;
        }
        let type_ = Type::MatchUnaryGeneric(reference_type, rt::ok!(Self::GetConstReferenceGeneric()));
        if type_.to_bool() {
            if !is_const.is_null() {
                *is_const = true;
            }
            return type_;
        }
        optional_const_Type_ptr::new_nullopt_t(nullopt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeOracle {
    pub function_pointer_types_: Deduplicator_BuiltinPointerType,
    pub all_builtin_pointer_types_: vector_const_BuiltinPointerType_ptr,
    pub union_types_: Deduplicator_UnionType,
    pub nominal_types_: vector_unique_ptr_Type,
    pub aggregate_types_: vector_unique_ptr_AggregateType,
    pub bit_field_struct_types_: vector_unique_ptr_BitFieldStructType,
    pub top_types_: vector_unique_ptr_Type,
    pub generic_type_instantiation_namespaces_: vector_unique_ptr_Namespace,
    pub next_type_id_: usize,
}

impl rt::Destroy for TypeOracle {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeOracle) { TypeOracle::dtor(this) }
}

impl TypeOracle {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).function_pointer_types_ = Deduplicator_BuiltinPointerType::new();
        (*this).all_builtin_pointer_types_ = vector_const_BuiltinPointerType_ptr::new();
        (*this).union_types_ = Deduplicator_UnionType::new();
        (*this).nominal_types_ = vector_unique_ptr_Type::new();
        (*this).aggregate_types_ = vector_unique_ptr_AggregateType::new();
        (*this).bit_field_struct_types_ = vector_unique_ptr_BitFieldStructType::new();
        (*this).top_types_ = vector_unique_ptr_Type::new();
        (*this).generic_type_instantiation_namespaces_ = vector_unique_ptr_Namespace::new();
        (*this).next_type_id_ = 0;
    }

    #[inline]
    pub unsafe fn ctor_TypeOracle_ref(this: *mut Self, p1: *mut Self) {
        Deduplicator_BuiltinPointerType::ctor(
            &raw mut (*this).function_pointer_types_,
            &raw mut (*p1).function_pointer_types_,
        );
        (*this).all_builtin_pointer_types_ =
            vector_const_BuiltinPointerType_ptr::new_vector_const_BuiltinPointerType_ptr_ref(
                &raw mut (*p1).all_builtin_pointer_types_,
            );
        Deduplicator_UnionType::ctor(&raw mut (*this).union_types_, &raw mut (*p1).union_types_);
        (*this).nominal_types_ = vector_unique_ptr_Type::new_vector_unique_ptr_Type_ref(&raw mut (*p1).nominal_types_);
        (*this).aggregate_types_ =
            vector_unique_ptr_AggregateType::new_vector_unique_ptr_AggregateType_ref(&raw mut (*p1).aggregate_types_);
        (*this).bit_field_struct_types_ =
            vector_unique_ptr_BitFieldStructType::new_vector_unique_ptr_BitFieldStructType_ref(
                &raw mut (*p1).bit_field_struct_types_,
            );
        (*this).top_types_ = vector_unique_ptr_Type::new_vector_unique_ptr_Type_ref(&raw mut (*p1).top_types_);
        (*this).generic_type_instantiation_namespaces_ =
            vector_unique_ptr_Namespace::new_vector_unique_ptr_Namespace_ref(
                &raw mut (*p1).generic_type_instantiation_namespaces_,
            );
        (*this).next_type_id_ = (*p1).next_type_id_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_Namespace::dtor(&raw mut (*this).generic_type_instantiation_namespaces_);
        vector_unique_ptr_Type::dtor(&raw mut (*this).top_types_);
        vector_unique_ptr_BitFieldStructType::dtor(&raw mut (*this).bit_field_struct_types_);
        vector_unique_ptr_AggregateType::dtor(&raw mut (*this).aggregate_types_);
        vector_unique_ptr_Type::dtor(&raw mut (*this).nominal_types_);
        Deduplicator_UnionType::dtor(&raw mut (*this).union_types_);
        vector_const_BuiltinPointerType_ptr::dtor(&raw mut (*this).all_builtin_pointer_types_);
        Deduplicator_BuiltinPointerType::dtor(&raw mut (*this).function_pointer_types_);
    }

    #[inline]
    pub unsafe fn GetAbstractType(
        parent: *const Type,
        name: *mut string,
        flags: AbstractTypeFlags,
        generated: *mut string,
        non_constexpr_version: *const Type,
        specialized_from: *mut MaybeSpecializationKey,
    ) -> *const AbstractType {
        let mut ptr: unique_ptr_AbstractType = {
            rt::temp!(t_2, MaybeSpecializationKey);
            unique_ptr_AbstractType::new_default_delete_AbstractType_0({
                let p_1 = rt::operator_new(size_of::<AbstractType>()) as *mut AbstractType;
                AbstractType::ctor(p_1, parent, flags, name, generated, non_constexpr_version, {
                    MaybeSpecializationKey::ctor(t_2.p(), specialized_from);
                    t_2.live()
                });
                p_1
            })
        };
        let _ptr = rt::guard(&raw mut ptr);
        let result = ptr.get() as *const AbstractType;
        if !non_constexpr_version.is_null() {
            ((**(non_constexpr_version as *const *const Type_vtable)).SetConstexprVersion)(
                non_constexpr_version,
                result as *const Type,
            );
        }
        vector_unique_ptr_Type::push_back(
            &raw mut (*ContextualVariable_TypeOracle_TypeOracle::Get()).nominal_types_,
            &mut rt::scoped(unique_ptr_Type::new_AbstractType_1c2e(&raw mut ptr)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn GetStructType(
        decl: *const StructDeclaration,
        specialized_from: *mut MaybeSpecializationKey,
    ) -> *mut StructType {
        let mut ptr: unique_ptr_StructType = {
            rt::temp!(t_2, MaybeSpecializationKey);
            unique_ptr_StructType::new_default_delete_StructType_0({
                let p_1 = rt::operator_new(size_of::<StructType>()) as *mut StructType;
                let _part = rt::on_throw(|| rt::operator_delete(p_1 as *mut rt::c_void));
                rt::ok!(StructType::ctor(p_1, CurrentNamespace(), decl, {
                    MaybeSpecializationKey::ctor(t_2.p(), specialized_from);
                    t_2.live()
                }));
                p_1
            })
        };
        let _ptr = rt::guard(&raw mut ptr);
        let result: *mut StructType = ptr.get();
        vector_unique_ptr_AggregateType::push_back(
            &raw mut (*ContextualVariable_TypeOracle_TypeOracle::Get()).aggregate_types_,
            &mut rt::scoped(unique_ptr_AggregateType::new_StructType_a80f(&raw mut ptr)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn GetBitFieldStructType(
        parent: *const Type,
        decl: *const BitFieldStructDeclaration,
    ) -> *mut BitFieldStructType {
        let mut ptr = unique_ptr_BitFieldStructType::new_ec00({
            let p_1 = rt::operator_new(size_of::<BitFieldStructType>()) as *mut BitFieldStructType;
            BitFieldStructType::ctor(p_1, CurrentNamespace(), parent, decl);
            p_1
        });
        let _ptr = rt::guard(&raw mut ptr);
        let result: *mut BitFieldStructType = ptr.get();
        vector_unique_ptr_BitFieldStructType::push_back(
            &raw mut (*ContextualVariable_TypeOracle_TypeOracle::Get()).bit_field_struct_types_,
            &raw mut ptr,
        );
        result
    }

    #[inline]
    pub unsafe fn GetClassType(
        parent: *const Type,
        name: *const string,
        flags: ClassFlags,
        generates: *const string,
        decl: *mut ClassDeclaration,
        alias: *const TypeAlias,
    ) -> *mut ClassType {
        let mut type_ = unique_ptr_ClassType::new_default_delete_ClassType_0({
            let p_1 = rt::operator_new(size_of::<ClassType>()) as *mut ClassType;
            ClassType::ctor(p_1, parent, CurrentNamespace(), name, flags, generates, decl, alias);
            p_1
        });
        let _type = rt::guard(&raw mut type_);
        let result: *mut ClassType = type_.get();
        vector_unique_ptr_AggregateType::push_back(
            &raw mut (*ContextualVariable_TypeOracle_TypeOracle::Get()).aggregate_types_,
            &mut rt::scoped(unique_ptr_AggregateType::new_ClassType_c76e(&raw mut type_)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn GetBuiltinPointerType(
        argument_types: *mut vector_const_Type_ptr,
        return_type: *const Type,
    ) -> *const BuiltinPointerType {
        let self_: *mut Self = ContextualVariable_TypeOracle_TypeOracle::Get();
        let builtin_type: *const Type = {
            rt::temp!(t_1, string);
            rt::ok!(Self::GetBuiltinType(self_, {
                string::ctor_0(t_1.p(), *BUILTIN_POINTER_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
                t_1.live()
            }))
        };
        let result: *const BuiltinPointerType = {
            rt::temp!(t_3, vector_const_Type_ptr);
            rt::large_temp!(t_2, BuiltinPointerType);
            Deduplicator_BuiltinPointerType::Add(&raw mut (*self_).function_pointer_types_, {
                BuiltinPointerType::ctor_Type_ptr(
                    t_2.p(),
                    builtin_type,
                    {
                        *t_3.p() = vector_const_Type_ptr::new_vector_const_Type_ptr_ref(argument_types);
                        t_3.live()
                    },
                    return_type,
                    vector_const_BuiltinPointerType_ptr::size(&raw const (*self_).all_builtin_pointer_types_),
                );
                t_2.live()
            })
        };
        if BuiltinPointerType::function_pointer_type_id(result)
            == vector_const_BuiltinPointerType_ptr::size(&raw const (*self_).all_builtin_pointer_types_)
        {
            vector_const_BuiltinPointerType_ptr::push_back(
                &raw mut (*self_).all_builtin_pointer_types_,
                &raw const result,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn GetReferenceGeneric(is_const: bool) -> *mut GenericType {
        rt::temp!(t_3, [string; 1]);
        rt::temp!(t_2, vector_string);
        rt::temp!(t_5, string);
        rt::temp!(t_1, QualifiedName);
        rt::ok!(Declarations::LookupUniqueGenericType({
            QualifiedName::ctor_vector_string(
                t_1.p(),
                {
                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                        t_2.p(),
                        initializer_list_string {
                            __begin_: {
                                let a_4 = t_3.p() as *mut string;
                                string::ctor_0(a_4, *TORQUE_INTERNAL_NAMESPACE_STRING.p(), rt::zeroed!(allocator_i8));
                                t_3.live()
                            } as *const string,
                            __size_: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    string::ctor_0(
                        t_5.p(),
                        if is_const { *CONST_REFERENCE_TYPE_STRING.p() } else { *MUTABLE_REFERENCE_TYPE_STRING.p() },
                        rt::zeroed!(allocator_i8),
                    );
                    t_5.live()
                },
            );
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetConstReferenceGeneric() -> *mut GenericType { rt::ok!(Self::GetReferenceGeneric(true)) }

    #[inline]
    pub unsafe fn GetMutableReferenceGeneric() -> *mut GenericType { rt::ok!(Self::GetReferenceGeneric(false)) }

    #[inline]
    pub unsafe fn GetMutableSliceGeneric() -> *mut GenericType {
        rt::temp!(t_2, string);
        rt::temp!(t_1, QualifiedName);
        rt::ok!(Declarations::LookupUniqueGenericType({
            QualifiedName::ctor(t_1.p(), {
                string::ctor_0(t_2.p(), *MUTABLE_SLICE_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
                t_2.live()
            });
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetConstSliceGeneric() -> *mut GenericType {
        rt::temp!(t_2, string);
        rt::temp!(t_1, QualifiedName);
        rt::ok!(Declarations::LookupUniqueGenericType({
            QualifiedName::ctor(t_1.p(), {
                string::ctor_0(t_2.p(), *CONST_SLICE_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
                t_2.live()
            });
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetWeakGeneric() -> *mut GenericType {
        rt::temp!(t_1, string);
        Declarations::LookupGlobalUniqueGenericType({
            string::ctor_0(t_1.p(), *WEAK_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        })
    }

    #[inline]
    pub unsafe fn GetSmiTaggedGeneric() -> *mut GenericType {
        rt::temp!(t_1, string);
        rt::ok!(Declarations::LookupGlobalUniqueGenericType({
            string::ctor_0(t_1.p(), *SMI_TAGGED_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetLazyGeneric() -> *mut GenericType {
        rt::temp!(t_1, string);
        rt::ok!(Declarations::LookupGlobalUniqueGenericType({
            string::ctor_0(t_1.p(), *LAZY_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetReferenceType(referenced_type: *const Type, is_const: bool) -> *const Type {
        let mut t_2 = rt::room!([*const Type; 1]);
        rt::temp!(t_1, vector_const_Type_ptr);
        rt::ok!(Self::GetGenericTypeInstance(rt::ok!(Self::GetReferenceGeneric(is_const)), {
            vector_const_Type_ptr::ctor_initializer_list_const_Type_ptr(
                t_1.p(),
                initializer_list_const_Type_ptr {
                    __begin_: {
                        t_2 = [referenced_type];
                        &raw const t_2
                    } as *const *const Type,
                    __size_: 1,
                },
            );
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetMutableReferenceType(referenced_type: *const Type) -> *const Type {
        rt::ok!(Self::GetReferenceType(referenced_type, false))
    }

    #[inline]
    pub unsafe fn GetMutableSliceType(referenced_type: *const Type) -> *const Type {
        let mut t_2 = rt::room!([*const Type; 1]);
        rt::temp!(t_1, vector_const_Type_ptr);
        rt::ok!(Self::GetGenericTypeInstance(rt::ok!(Self::GetMutableSliceGeneric()), {
            vector_const_Type_ptr::ctor_initializer_list_const_Type_ptr(
                t_1.p(),
                initializer_list_const_Type_ptr {
                    __begin_: {
                        t_2 = [referenced_type];
                        &raw const t_2
                    } as *const *const Type,
                    __size_: 1,
                },
            );
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetConstSliceType(referenced_type: *const Type) -> *const Type {
        let mut t_2 = rt::room!([*const Type; 1]);
        rt::temp!(t_1, vector_const_Type_ptr);
        rt::ok!(Self::GetGenericTypeInstance(rt::ok!(Self::GetConstSliceGeneric()), {
            vector_const_Type_ptr::ctor_initializer_list_const_Type_ptr(
                t_1.p(),
                initializer_list_const_Type_ptr {
                    __begin_: {
                        t_2 = [referenced_type];
                        &raw const t_2
                    } as *const *const Type,
                    __size_: 1,
                },
            );
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn AllBuiltinPointerTypes() -> *const vector_const_BuiltinPointerType_ptr {
        &raw const (*ContextualVariable_TypeOracle_TypeOracle::Get()).all_builtin_pointer_types_
    }

    #[inline]
    pub unsafe fn GetUnionType(type_: *mut UnionType) -> *const Type {
        let mut single = UnionType::GetSingleMember(type_);
        if single.to_bool() {
            return *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut single);
        }
        {
            rt::temp!(t_1, UnionType);
            Deduplicator_UnionType::Add(&raw mut (*ContextualVariable_TypeOracle_TypeOracle::Get()).union_types_, {
                UnionType::torque_ctor_UnionType_ref_f2be1(t_1.p(), type_);
                t_1.live()
            }) as *const Type
        }
    }

    #[inline]
    pub unsafe fn GetUnionType_Type_ptr(a: *const Type, b: *const Type) -> *const Type {
        if ((**(a as *const *const Type_vtable)).IsSubtypeOf)(a, b) {
            return b;
        }
        if ((**(b as *const *const Type_vtable)).IsSubtypeOf)(b, a) {
            return a;
        }
        let mut result = rt::room!(UnionType);
        UnionType::FromType(&raw mut result, a);
        let _result = rt::guard(&raw mut result);
        rt::ok!(UnionType::Extend(&raw mut result, b));
        {
            rt::temp!(t_1, UnionType);
            Self::GetUnionType({
                UnionType::torque_ctor_UnionType_ref_f2be1(t_1.p(), &raw mut result);
                t_1.live()
            })
        }
    }

    #[inline]
    pub unsafe fn GetTopType(reason: *mut string, source_type: *const Type) -> *const TopType {
        let mut type_: unique_ptr_TopType = {
            rt::temp!(t_2, string);
            unique_ptr_TopType::new_default_delete_TopType_0({
                let p_1 = rt::operator_new(size_of::<TopType>()) as *mut TopType;
                TopType::ctor(
                    p_1,
                    {
                        string::__Cr_ctor_string_ref_c350e(t_2.p(), reason);
                        t_2.live()
                    },
                    source_type,
                );
                p_1
            })
        };
        let _type = rt::guard(&raw mut type_);
        let result: *mut TopType = type_.get();
        vector_unique_ptr_Type::push_back(
            &raw mut (*ContextualVariable_TypeOracle_TypeOracle::Get()).top_types_,
            &mut rt::scoped(unique_ptr_Type::new_TopType_0c08(&raw mut type_)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn GetArgumentsType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *ARGUMENTS_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetBoolType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *BOOL_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetConstexprBoolType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *CONSTEXPR_BOOL_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetConstexprStringType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *CONSTEXPR_STRING_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetConstexprInstanceTypeType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *CONSTEXPR_INSTANCE_TYPE_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetVoidType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *VOID_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetRawPtrType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *RAWPTR_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetExternalPointerType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *EXTERNALPTR_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetCppHeapPointerType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *CPPHEAPPTR_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetTrustedPointerType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *TRUSTEDPTR_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetProtectedPointerType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *PROTECTEDPTR_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetObjectType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *OBJECT_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetHeapObjectType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *HEAP_OBJECT_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetTaggedZeroPatternType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *TAGGED_ZERO_PATTERN_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetJSAnyType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *JSANY_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetJSObjectType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *JSOBJECT_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetTaggedType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *TAGGED_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetStrongTaggedType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *STRONG_TAGGED_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetUninitializedHeapObjectType() -> *const Type {
        rt::temp!(t_3, [string; 1]);
        rt::temp!(t_2, vector_string);
        rt::temp!(t_5, string);
        rt::temp!(t_1, QualifiedName);
        rt::ok!(Self::GetBuiltinType_QualifiedName_ref(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            QualifiedName::ctor_vector_string(
                t_1.p(),
                {
                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                        t_2.p(),
                        initializer_list_string {
                            __begin_: {
                                let a_4 = t_3.p() as *mut string;
                                string::ctor_0(a_4, *TORQUE_INTERNAL_NAMESPACE_STRING.p(), rt::zeroed!(allocator_i8));
                                t_3.live()
                            } as *const string,
                            __size_: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    string::ctor_0(t_5.p(), *UNINITIALIZED_HEAP_OBJECT_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
                    t_5.live()
                },
            );
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetSmiType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *SMI_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetConstStringType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *CONST_STRING_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetStringType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *STRING_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetNumberType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *NUMBER_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetIntPtrType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *INTPTR_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetUIntPtrType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *UINTPTR_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetInt64Type() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *INT64_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetUint64Type() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *UINT64_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetInt32Type() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *INT32_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetUint32Type() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *UINT32_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetUint31Type() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *UINT31_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetInt16Type() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *INT16_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetUint16Type() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *UINT16_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetInt8Type() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *INT8_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetUint8Type() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *UINT8_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetFloat64Type() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *FLOAT64_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetFloat64OrUndefinedOrHoleType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *FLOAT64_OR_UNDEFINED_OR_HOLE_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetConstFloat64Type() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *CONST_FLOAT64_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetIntegerLiteralType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *INTEGER_LITERAL_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetNeverType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *NEVER_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetConstInt31Type() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *CONST_INT31_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetConstInt32Type() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *CONST_INT32_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetContextType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *CONTEXT_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetNoContextType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *NO_CONTEXT_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetNativeContextType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *NATIVE_CONTEXT_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn GetJSFunctionType() -> *const Type {
        rt::temp!(t_1, string);
        rt::ok!(Self::GetBuiltinType(ContextualVariable_TypeOracle_TypeOracle::Get(), {
            string::ctor_0(t_1.p(), *JS_FUNCTION_TYPE_STRING.p(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }

    #[inline]
    pub unsafe fn ImplicitlyConvertableFrom(to: *const Type, mut from: *const Type) -> optional_const_Type_ptr {
        while !from.is_null() {
            {
                let mut range_1 = rt::room!(vector_GenericCallable_ptr);
                {
                    rt::temp!(t_1, string);
                    rt::ok!(Declarations::LookupGeneric(&raw mut range_1, {
                        string::ctor_0(t_1.p(), *kFromConstexprMacroName.p(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    }));
                }
                let ___range4 = rt::guard(&raw mut range_1);
                for from_constexpr in rt::values(
                    vector_GenericCallable_ptr::begin(&raw mut range_1).__i_,
                    vector_GenericCallable_ptr::end(&raw mut range_1).__i_,
                ) {
                    {
                        let mut specialization = rt::room!(optional_const_Callable_ptr);
                        {
                            let mut t_3 = rt::room!([*const Type; 2]);
                            rt::temp!(t_2, vector_const_Type_ptr);
                            optional_const_Callable_ptr::ctor_Callable_ptr_0(
                                &raw mut specialization,
                                &mut GenericDeclarable_Callable_ptr_6e9c::GetSpecialization(
                                    from_constexpr as *const GenericDeclarable_Callable_ptr_6e9c,
                                    {
                                        vector_const_Type_ptr::ctor_initializer_list_const_Type_ptr(
                                            t_2.p(),
                                            initializer_list_const_Type_ptr {
                                                __begin_: {
                                                    t_3 = [to, from];
                                                    &raw const t_3
                                                }
                                                    as *const *const Type,
                                                __size_: 2,
                                            },
                                        );
                                        t_2.live()
                                    },
                                ),
                            );
                        }
                        if specialization.to_bool() {
                            if {
                                rt::temp!(t_4, vector_const_Type_ptr);
                                let mut t_6 = rt::room!([*const Type; 1]);
                                rt::temp!(t_5, vector_const_Type_ptr);
                                op_eq_const_Type_ptr_2185(
                                    {
                                        Signature::GetExplicitTypes(
                                            t_4.p(),
                                            Callable::signature(*optional_const_Callable_ptr::op_deref(
                                                &raw mut specialization,
                                            )),
                                        );
                                        t_4.live()
                                    },
                                    {
                                        vector_const_Type_ptr::ctor_initializer_list_const_Type_ptr(
                                            t_5.p(),
                                            initializer_list_const_Type_ptr {
                                                __begin_: {
                                                    t_6 = [from];
                                                    &raw const t_6
                                                }
                                                    as *const *const Type,
                                                __size_: 1,
                                            },
                                        );
                                        t_5.live()
                                    },
                                )
                            } {
                                return optional_const_Type_ptr::new_const_Type_ptr_0(from);
                            }
                        }
                    }
                }
            }
            from = Type::parent(from);
        }
        optional_const_Type_ptr::new_nullopt_t(nullopt)
    }

    #[inline]
    pub unsafe fn FreshTypeId() -> usize {
        let p_1 = &raw mut (*ContextualVariable_TypeOracle_TypeOracle::Get()).next_type_id_;
        let v_2 = *p_1;
        *p_1 = v_2.wrapping_add(1);
        v_2
    }

    #[inline]
    pub unsafe fn GetBuiltinType_QualifiedName_ref(this: *mut Self, name: *const QualifiedName) -> *const Type {
        rt::ok!(Declarations::LookupGlobalType(name))
    }

    #[inline]
    pub unsafe fn GetBuiltinType(this: *mut Self, name: *const string) -> *const Type {
        rt::temp!(t_2, string);
        rt::temp!(t_1, QualifiedName);
        rt::ok!(Self::GetBuiltinType_QualifiedName_ref(this, {
            QualifiedName::ctor(t_1.p(), {
                string::__Cr_ctor_string_ref_366d5(t_2.p(), name);
                t_2.live()
            });
            t_1.live()
        }))
    }
}
