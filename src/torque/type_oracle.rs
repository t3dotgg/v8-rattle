// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/type-oracle.cc, src/torque/type-oracle.h

use crate::include::v8_maybe::Destroy;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{MaybeSpecializationKey, NULLOPT, optional};
use crate::lib::string::string;
use crate::lib::vector::{
    GenericParameters, TypeVector, VectorAggregateType, VectorBitFieldStructType, VectorNamespace, VectorTypeUniquePtr,
    vector,
};
use crate::src::base::contextual::{Construct_2, ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::{AbstractTypeFlags, ClassFlags};
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::torque::ast::{
    BitFieldStructDeclaration, ClassDeclaration, GenericCallableDeclaration, GenericTypeDeclaration, StructDeclaration,
};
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
use crate::src::torque::copies::lib::memory::make_unique_namespace;
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::declarable::{
    Callable, CurrentScope, Declarable, GenericCallable, GenericDeclarable, GenericType, Namespace, QualifiedName,
    Scope, TypeAlias, current_namespace,
};
use crate::src::torque::declarations::{Declarations, FROM_CONSTEXPR_MACRO_NAME};
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::types::{
    AbstractType, AggregateType, BitFieldStructType, BuiltinPointerType, ClassType, Signature, SpecializationKey,
    StructType, TopType, Type, TypeBase, UnionType,
};
use crate::src::torque::utils::{Deduplicator, report_error_i8_2};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeOracle {
    pub function_pointer_types: Deduplicator<BuiltinPointerType>,
    pub all_builtin_pointer_types: vector<*const BuiltinPointerType, allocator<*const BuiltinPointerType>>,
    pub union_types: Deduplicator<UnionType>,
    pub nominal_types: VectorTypeUniquePtr,
    pub aggregate_types: VectorAggregateType,
    pub bit_field_struct_types: VectorBitFieldStructType,
    pub top_types: VectorTypeUniquePtr,
    pub generic_type_instantiation_namespaces: VectorNamespace,
    pub next_type_id: usize,
}

impl TypeOracle {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).function_pointer_types = Deduplicator::<BuiltinPointerType>::new();
        (*this).all_builtin_pointer_types =
            vector::<*const BuiltinPointerType, allocator<*const BuiltinPointerType>>::new();
        (*this).union_types = Deduplicator::<UnionType>::new();
        (*this).nominal_types = VectorTypeUniquePtr::new();
        (*this).aggregate_types = VectorAggregateType::new();
        (*this).bit_field_struct_types = VectorBitFieldStructType::new();
        (*this).top_types = VectorTypeUniquePtr::new();
        (*this).generic_type_instantiation_namespaces = VectorNamespace::new();
        (*this).next_type_id = 0;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        Deduplicator::<BuiltinPointerType>::construct_move(
            &raw mut (*this).function_pointer_types,
            &raw mut (*other).function_pointer_types,
        );
        (*this).all_builtin_pointer_types =
            vector::<*const BuiltinPointerType, allocator<*const BuiltinPointerType>>::new_move(
                &raw mut (*other).all_builtin_pointer_types,
            );
        Deduplicator::<UnionType>::construct_move(&raw mut (*this).union_types, &raw mut (*other).union_types);
        (*this).nominal_types = VectorTypeUniquePtr::new_move(&raw mut (*other).nominal_types);
        (*this).aggregate_types = VectorAggregateType::new_move(&raw mut (*other).aggregate_types);
        (*this).bit_field_struct_types = VectorBitFieldStructType::new_move(&raw mut (*other).bit_field_struct_types);
        (*this).top_types = VectorTypeUniquePtr::new_move(&raw mut (*other).top_types);
        (*this).generic_type_instantiation_namespaces =
            VectorNamespace::new_move(&raw mut (*other).generic_type_instantiation_namespaces);
        (*this).next_type_id = (*other).next_type_id;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorNamespace::destroy_4(&raw mut (*this).generic_type_instantiation_namespaces);
        VectorTypeUniquePtr::destroy_4(&raw mut (*this).top_types);
        VectorBitFieldStructType::destroy_4(&raw mut (*this).bit_field_struct_types);
        VectorAggregateType::destroy_4(&raw mut (*this).aggregate_types);
        VectorTypeUniquePtr::destroy_4(&raw mut (*this).nominal_types);
        Deduplicator::<UnionType>::destroy(&raw mut (*this).union_types);
        vector::<*const BuiltinPointerType, allocator<*const BuiltinPointerType>>::destroy_3(
            &raw mut (*this).all_builtin_pointer_types,
        );
        Deduplicator::<BuiltinPointerType>::destroy(&raw mut (*this).function_pointer_types);
    }
}

rt::forward!(TypeOracle as Construct_2: construct(this: *mut Self) = Self::construct);
rt::forward!(TypeOracle as ConstructMove<*mut TypeOracle, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(TypeOracle as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl TypeOracle {
    #[inline]
    pub unsafe fn get_abstract_type(
        parent: *const Type,
        name: *mut string,
        flags: AbstractTypeFlags,
        generated: *mut string,
        non_constexpr_version: *const Type,
        specialized_from: *mut MaybeSpecializationKey,
    ) -> *const AbstractType {
        rt::scoped!(unique_ptr<AbstractType, default_delete<AbstractType>>, ptr = {
            rt::temp!(t, MaybeSpecializationKey);
            unique_ptr::<AbstractType, default_delete<AbstractType>>::with_p({
                let p = rt::operator_new(size_of::<AbstractType>()) as *mut AbstractType;

                AbstractType::construct(p, parent, flags, name, generated, non_constexpr_version, {
                    MaybeSpecializationKey::construct_copy(t.p(), specialized_from);
                    t.live()
                });
                p
            })
        });
        let result = ptr.get() as *const AbstractType;
        if !non_constexpr_version.is_null() {
            Type::dyn_set_constexpr_version(non_constexpr_version, result as *const Type);
        }
        VectorTypeUniquePtr::push_back_move_5(
            &raw mut (*ContextualVariable::<Self, Self>::get()).nominal_types,
            &mut rt::scoped(unique_ptr::<Type, default_delete<Type>>::from_unique_ptr::<
                unique_ptr<AbstractType, default_delete<AbstractType>>,
                AbstractType,
            >(&raw mut ptr))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn get_struct_type(
        decl: *const StructDeclaration,
        specialized_from: *mut MaybeSpecializationKey,
    ) -> *mut StructType {
        rt::scoped!(unique_ptr<StructType, default_delete<StructType>>, ptr = {
            rt::temp!(t, MaybeSpecializationKey);
            unique_ptr::<StructType, default_delete<StructType>>::with_p({
                let p = rt::operator_new(size_of::<StructType>()) as *mut StructType;
                let _part = rt::on_throw(|| rt::operator_delete(p as *mut rt::c_void));
                rt::ok!(StructType::construct(p, current_namespace(), decl, {
                    MaybeSpecializationKey::construct_copy(t.p(), specialized_from);
                    t.live()
                }));
                p
            })
        });
        let result: *mut StructType = ptr.get();
        VectorAggregateType::push_back_move_5(
            &raw mut (*ContextualVariable::<Self, Self>::get()).aggregate_types,
            &mut rt::scoped(unique_ptr::<AggregateType, default_delete<AggregateType>>::from_unique_ptr::<
                unique_ptr<StructType, default_delete<StructType>>,
                StructType,
            >(&raw mut ptr))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn get_bit_field_struct_type(
        parent: *const Type,
        decl: *const BitFieldStructDeclaration,
    ) -> *mut BitFieldStructType {
        rt::scoped!(unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>, ptr = unique_ptr::<BitFieldStructType, default_delete<BitFieldStructType>>::with_p({
            let p = rt::operator_new(size_of::<BitFieldStructType>()) as *mut BitFieldStructType;

            BitFieldStructType::construct(p, current_namespace(), parent, decl);
            p
        }));
        let result: *mut BitFieldStructType = ptr.get();
        VectorBitFieldStructType::push_back_move_5(
            &raw mut (*ContextualVariable::<Self, Self>::get()).bit_field_struct_types,
            &raw mut ptr,
        );
        result
    }

    #[inline]
    pub unsafe fn get_class_type(
        parent: *const Type,
        name: *const string,
        flags: ClassFlags,
        generates: *const string,
        decl: *mut ClassDeclaration,
        alias: *const TypeAlias,
    ) -> *mut ClassType {
        rt::scoped!(unique_ptr<ClassType, default_delete<ClassType>>, type_ = unique_ptr::<ClassType, default_delete<ClassType>>::with_p({
            let p = rt::operator_new(size_of::<ClassType>()) as *mut ClassType;

            ClassType::construct(p, parent, current_namespace(), name, flags, generates, decl, alias);
            p
        }));
        let result: *mut ClassType = type_.get();
        VectorAggregateType::push_back_move_5(
            &raw mut (*ContextualVariable::<Self, Self>::get()).aggregate_types,
            &mut rt::scoped(unique_ptr::<AggregateType, default_delete<AggregateType>>::from_unique_ptr::<
                unique_ptr<ClassType, default_delete<ClassType>>,
                ClassType,
            >(&raw mut type_))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn get_builtin_pointer_type(
        argument_types: *mut TypeVector,
        return_type: *const Type,
    ) -> *const BuiltinPointerType {
        let self_: *mut Self = ContextualVariable::<Self, Self>::get();
        let builtin_type: *const Type = rt::ok!(Self::get_builtin_type_string(
            self_,
            &rt::scoped(string::with_s(*BUILTIN_POINTER_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ));
        let result: *const BuiltinPointerType = {
            rt::temp!(t, TypeVector);
            rt::temp!(t_2, BuiltinPointerType);
            Deduplicator::<BuiltinPointerType>::add(&raw mut (*self_).function_pointer_types, {
                BuiltinPointerType::construct(
                    t_2.p(),
                    builtin_type,
                    {
                        *t.p() = TypeVector::new_move(argument_types);
                        t.live()
                    },
                    return_type,
                    vector::<*const BuiltinPointerType, allocator<*const BuiltinPointerType>>::size(
                        &raw const (*self_).all_builtin_pointer_types,
                    ),
                );
                t_2.live()
            })
        };
        if BuiltinPointerType::function_pointer_type_id(result)
            == vector::<*const BuiltinPointerType, allocator<*const BuiltinPointerType>>::size(
                &raw const (*self_).all_builtin_pointer_types,
            )
        {
            vector::<*const BuiltinPointerType, allocator<*const BuiltinPointerType>>::push_back_copy_5(
                &raw mut (*self_).all_builtin_pointer_types,
                result,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn get_reference_generic(is_const: bool) -> *mut GenericType {
        rt::ok!(Declarations::lookup_unique_generic_type(
            &rt::scoped(QualifiedName::with_namespace_qualification(
                &mut rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(
                    initializer_list::<string>::of(
                        &rt::scoped([string::with_s(
                            *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                            rt::zeroed!(allocator<i8>)
                        )])
                        .0
                    )
                ))
                .0,
                &mut rt::scoped(string::with_s(
                    if is_const { *CONST_REFERENCE_TYPE_STRING.p() } else { *MUTABLE_REFERENCE_TYPE_STRING.p() },
                    rt::zeroed!(allocator<i8>)
                ))
                .0
            ))
            .0
        ))
    }

    #[inline]
    pub unsafe fn get_const_reference_generic() -> *mut GenericType { rt::ok!(Self::get_reference_generic(true)) }

    #[inline]
    pub unsafe fn get_mutable_reference_generic() -> *mut GenericType { rt::ok!(Self::get_reference_generic(false)) }

    #[inline]
    pub unsafe fn get_mutable_slice_generic() -> *mut GenericType {
        rt::ok!(Declarations::lookup_unique_generic_type(
            &rt::scoped(QualifiedName::new(
                &mut rt::scoped(string::with_s(*MUTABLE_SLICE_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
            ))
            .0
        ))
    }

    #[inline]
    pub unsafe fn get_const_slice_generic() -> *mut GenericType {
        rt::ok!(Declarations::lookup_unique_generic_type(
            &rt::scoped(QualifiedName::new(
                &mut rt::scoped(string::with_s(*CONST_SLICE_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
            ))
            .0
        ))
    }

    #[inline]
    pub unsafe fn get_weak_generic() -> *mut GenericType {
        Declarations::lookup_global_unique_generic_type(
            &rt::scoped(string::with_s(*WEAK_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0,
        )
    }

    #[inline]
    pub unsafe fn get_smi_tagged_generic() -> *mut GenericType {
        rt::ok!(Declarations::lookup_global_unique_generic_type(
            &rt::scoped(string::with_s(*SMI_TAGGED_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_lazy_generic() -> *mut GenericType {
        rt::ok!(Declarations::lookup_global_unique_generic_type(
            &rt::scoped(string::with_s(*LAZY_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_reference_type(referenced_type: *const Type, is_const: bool) -> *const Type {
        rt::ok!(Self::get_generic_type_instance(
            rt::ok!(Self::get_reference_generic(is_const)),
            &mut rt::scoped(TypeVector::from_initializer_list_ptr(initializer_list::of(&[referenced_type]))).0
        ))
    }

    #[inline]
    pub unsafe fn get_mutable_reference_type(referenced_type: *const Type) -> *const Type {
        rt::ok!(Self::get_reference_type(referenced_type, false))
    }

    #[inline]
    pub unsafe fn get_mutable_slice_type(referenced_type: *const Type) -> *const Type {
        rt::ok!(Self::get_generic_type_instance(
            rt::ok!(Self::get_mutable_slice_generic()),
            &mut rt::scoped(TypeVector::from_initializer_list_ptr(initializer_list::of(&[referenced_type]))).0
        ))
    }

    #[inline]
    pub unsafe fn get_const_slice_type(referenced_type: *const Type) -> *const Type {
        rt::ok!(Self::get_generic_type_instance(
            rt::ok!(Self::get_const_slice_generic()),
            &mut rt::scoped(TypeVector::from_initializer_list_ptr(initializer_list::of(&[referenced_type]))).0
        ))
    }

    #[inline]
    pub unsafe fn all_builtin_pointer_types()
    -> *const vector<*const BuiltinPointerType, allocator<*const BuiltinPointerType>> {
        &raw const (*ContextualVariable::<Self, Self>::get()).all_builtin_pointer_types
    }

    #[inline]
    pub unsafe fn get_union_type(type_: *mut UnionType) -> *const Type {
        let mut single: optional<*const Type> = UnionType::get_single_member(type_);
        if single.to_bool() {
            return *optional::<*const Type>::deref_mut(&raw mut single);
        }
        {
            rt::temp!(t, UnionType);
            Deduplicator::<UnionType>::add(&raw mut (*ContextualVariable::<Self, Self>::get()).union_types, {
                UnionType::construct_move(t.p(), type_);
                t.live()
            }) as *const Type
        }
    }

    #[inline]
    pub unsafe fn get_union_type_type(a: *const Type, b: *const Type) -> *const Type {
        if Type::dyn_is_subtype_of(a, b) {
            return b;
        }
        if Type::dyn_is_subtype_of(b, a) {
            return a;
        }
        let mut result = rt::room!(UnionType);
        UnionType::from_type(&raw mut result, a);
        let _result = rt::guard(&raw mut result);
        rt::ok!(UnionType::extend(&raw mut result, b));
        {
            rt::temp!(t, UnionType);
            Self::get_union_type({
                UnionType::construct_move(t.p(), &raw mut result);
                t.live()
            })
        }
    }

    #[inline]
    pub unsafe fn get_top_type(reason: *mut string, source_type: *const Type) -> *const TopType {
        rt::scoped!(unique_ptr<TopType, default_delete<TopType>>, type_ = {
            rt::temp!(t, string);
            unique_ptr::<TopType, default_delete<TopType>>::with_p({
                let p = rt::operator_new(size_of::<TopType>()) as *mut TopType;

                TopType::construct(p, {
                    *t.p() = string::new_move(reason);
                    t.live()
                }, source_type);
                p
            })
        });
        let result: *mut TopType = type_.get();
        VectorTypeUniquePtr::push_back_move_5(
            &raw mut (*ContextualVariable::<Self, Self>::get()).top_types,
            &mut rt::scoped(unique_ptr::<Type, default_delete<Type>>::from_unique_ptr::<
                unique_ptr<TopType, default_delete<TopType>>,
                TopType,
            >(&raw mut type_))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn get_arguments_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*ARGUMENTS_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_bool_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*BOOL_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_constexpr_bool_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*CONSTEXPR_BOOL_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_constexpr_string_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*CONSTEXPR_STRING_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_constexpr_instance_type_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*CONSTEXPR_INSTANCE_TYPE_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_void_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*VOID_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_raw_ptr_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*RAWPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_external_pointer_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*EXTERNALPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_cpp_heap_pointer_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*CPPHEAPPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_trusted_pointer_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*TRUSTEDPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_protected_pointer_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*PROTECTEDPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_object_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*OBJECT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_heap_object_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*HEAP_OBJECT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_tagged_zero_pattern_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*TAGGED_ZERO_PATTERN_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_js_any_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*JSANY_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_js_object_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*JSOBJECT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_tagged_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*TAGGED_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_strong_tagged_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*STRONG_TAGGED_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_uninitialized_heap_object_type() -> *const Type {
        rt::ok!(Self::get_builtin_type(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(QualifiedName::with_namespace_qualification(
                &mut rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(
                    initializer_list::<string>::of(
                        &rt::scoped([string::with_s(
                            *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                            rt::zeroed!(allocator<i8>)
                        )])
                        .0
                    )
                ))
                .0,
                &mut rt::scoped(string::with_s(*UNINITIALIZED_HEAP_OBJECT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>)))
                    .0
            ))
            .0
        ))
    }

    #[inline]
    pub unsafe fn get_smi_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*SMI_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_const_string_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*CONST_STRING_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_string_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*STRING_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_number_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*NUMBER_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_int_ptr_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*INTPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_uint_ptr_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*UINTPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_int64_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*INT64_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_uint64_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*UINT64_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_int32_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*INT32_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_uint32_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*UINT32_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_uint31_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*UINT31_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_int16_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*INT16_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_uint16_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*UINT16_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_int8_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*INT8_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_uint8_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*UINT8_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_float64_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*FLOAT64_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_float64_or_undefined_or_hole_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*FLOAT64_OR_UNDEFINED_OR_HOLE_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_const_float64_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*CONST_FLOAT64_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_integer_literal_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*INTEGER_LITERAL_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_never_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*NEVER_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_const_int31_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*CONST_INT31_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_const_int32_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*CONST_INT32_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_context_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*CONTEXT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_no_context_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*NO_CONTEXT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_native_context_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*NATIVE_CONTEXT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn get_js_function_type() -> *const Type {
        rt::ok!(Self::get_builtin_type_string(
            ContextualVariable::<Self, Self>::get(),
            &rt::scoped(string::with_s(*JS_FUNCTION_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        ))
    }

    #[inline]
    pub unsafe fn implicitly_convertable_from(to: *const Type, mut from: *const Type) -> optional<*const Type> {
        while !from.is_null() {
            {
                rt::local!(range, vector<*mut GenericCallable, allocator<*mut GenericCallable>>);
                rt::ok!(Declarations::lookup_generic(
                    range,
                    &rt::scoped(string::with_s(*FROM_CONSTEXPR_MACRO_NAME.p(), rt::zeroed!(allocator<i8>))).0
                ));
                let _range = rt::guard(range);
                for from_constexpr in rt::values(
                    vector::<*mut GenericCallable, allocator<*mut GenericCallable>>::begin_mut(range).__i,
                    vector::<*mut GenericCallable, allocator<*mut GenericCallable>>::end_mut(range).__i,
                ) {
                    let mut specialization: optional<*const Callable> =
                        optional::<*const Callable>::from_optional(&mut GenericDeclarable::<
                            *mut Callable,
                            *mut GenericCallableDeclaration,
                        >::get_specialization(
                            from_constexpr as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
                            &rt::scoped(TypeVector::from_initializer_list_ptr(initializer_list::of(&[to, from]))).0,
                        ));
                    if specialization.to_bool() {
                        if {
                            rt::temp!(t, TypeVector);
                            rt::temp!(t_2, TypeVector);
                            eq(
                                {
                                    Signature::get_explicit_types(
                                        t.p(),
                                        Callable::signature(*optional::<*const Callable>::deref_mut(
                                            &raw mut specialization,
                                        )),
                                    );
                                    t.live()
                                },
                                {
                                    *t_2.p() = TypeVector::from_initializer_list_ptr(initializer_list::of(&[from]));
                                    t_2.live()
                                },
                            )
                        } {
                            return optional::from_v(from);
                        }
                    }
                }
            }
            from = Type::parent(from);
        }
        optional::<*const Type>::from_nullopt_t_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn fresh_type_id() -> usize {
        let p = &raw mut (*ContextualVariable::<Self, Self>::get()).next_type_id;
        let v = *p;
        *p = v.wrapping_add(1);
        v
    }

    #[inline]
    pub unsafe fn get_builtin_type(this: *mut Self, name: *const QualifiedName) -> *const Type {
        rt::ok!(Declarations::lookup_global_type(name))
    }

    #[inline]
    pub unsafe fn get_builtin_type_string(this: *mut Self, name: *const string) -> *const Type {
        rt::ok!(Self::get_builtin_type(
            this,
            &rt::scoped(QualifiedName::new(&mut rt::scoped(string::new_copy(name)).0)).0
        ))
    }
}

impl rt::Destroy for TypeOracle {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeOracle) { TypeOracle::destroy(this) }
}

impl TypeOracle {
    pub unsafe fn get_aggregate_types() -> *const VectorAggregateType {
        &raw const (*ContextualVariable::<Self, Self>::get()).aggregate_types
    }

    pub unsafe fn get_bit_field_struct_types() -> *const VectorBitFieldStructType {
        &raw const (*ContextualVariable::<Self, Self>::get()).bit_field_struct_types
    }

    pub unsafe fn finalize_aggregate_types() {
        let mut current: usize = 0;
        while current
            != VectorAggregateType::size(&raw const (*ContextualVariable::<Self, Self>::get()).aggregate_types)
        {
            let p: *mut unique_ptr<AggregateType, default_delete<AggregateType>> = VectorAggregateType::index_mut(
                &raw mut (*ContextualVariable::<Self, Self>::get()).aggregate_types,
                current,
            );
            current = current.wrapping_add(1);
            rt::ok!(AggregateType::finalize((*p).arrow()));
        }
    }

    pub unsafe fn get_generic_type_instance(generic_type: *mut GenericType, arg_types: *mut TypeVector) -> *const Type {
        let params: *const GenericParameters =
            GenericDeclarable::<*const Type, *mut GenericTypeDeclaration>::generic_parameters(
                generic_type as *const GenericDeclarable<*const Type, *mut GenericTypeDeclaration>,
            );
        if GenericParameters::size(params) != TypeVector::size(arg_types) {
            {
                report_error_i8_2::<22, *mut usize, 18, *mut usize, 12, usize, usize>(
                    rt::literal(b"Generic struct takes \0"),
                    &mut GenericParameters::size(params),
                    rt::literal(b" parameters, but \0"),
                    &mut TypeVector::size(arg_types),
                    rt::literal(b" were given\0"),
                );
                return rt::nothing();
            };
        }
        let mut specialization: optional<*const Type> =
            GenericDeclarable::<*const Type, *mut GenericTypeDeclaration>::get_specialization(
                generic_type as *const GenericDeclarable<*const Type, *mut GenericTypeDeclaration>,
                arg_types,
            );
        if specialization.to_bool() {
            *optional::<*const Type>::deref_mut(&raw mut specialization)
        } else {
            // add_specialization can raise an error, which should be reported in the
            // scope of the code requesting the specialization, not the generic type's
            // parent scope, hence the following block.
            let type_: *const Type = {
                let requester_scope = *ContextualVariable::<CurrentScope, *mut Scope>::get();
                rt::local!(generic_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
                ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5(
                    generic_scope,
                    Declarable::parent_scope(generic_type as *const Declarable),
                );
                let _generic_scope = rt::guard(generic_scope);
                rt::ok!(TypeVisitor::compute_type_type_declaration(
                    GenericDeclarable::<*const Type, *mut GenericTypeDeclaration>::declaration(
                        generic_type as *const GenericDeclarable<*const Type, *mut GenericTypeDeclaration>
                    ),
                    &mut rt::scoped(MaybeSpecializationKey::from_v(
                        &mut rt::scoped(SpecializationKey::<GenericType> {
                            generic: generic_type,
                            specialized_types: TypeVector::new_copy_2(arg_types)
                        })
                        .0
                    ))
                    .0,
                    requester_scope
                ))
            };
            rt::ok!(GenericDeclarable::<*const Type, *mut GenericTypeDeclaration>::add_specialization(
                generic_type as *mut GenericDeclarable<*const Type, *mut GenericTypeDeclaration>,
                arg_types,
                type_
            ));
            type_
        }
    }

    pub unsafe fn create_generic_type_instantiation_namespace() -> *mut Namespace {
        VectorNamespace::push_back_move_5(
            &raw mut (*ContextualVariable::<Self, Self>::get()).generic_type_instantiation_namespaces,
            &mut rt::scoped(make_unique_namespace(*GENERIC_TYPE_INSTANTIATION_NAMESPACE_STRING.p())).0,
        );
        (*VectorNamespace::back_mut(
            &raw mut (*ContextualVariable::<Self, Self>::get()).generic_type_instantiation_namespaces,
        ))
        .get()
    }

    /// By construction, this list of all classes is topologically sorted w.r.t.
    /// inheritance.
    pub unsafe fn get_classes(ret: *mut vector<*const ClassType, allocator<*const ClassType>>) {
        *ret = vector::<*const ClassType, allocator<*const ClassType>>::new();
        let _result = rt::guard(ret);
        let range = &raw mut (*ContextualVariable::<Self, Self>::get()).aggregate_types;
        for t in rt::each(VectorAggregateType::begin_mut(range).__i, VectorAggregateType::end_mut(range).__i) {
            let class_type: *mut ClassType = ClassType::dynamic_cast_mut((*t).get() as *mut TypeBase);
            if !class_type.is_null() {
                vector::<*const ClassType, allocator<*const ClassType>>::push_back_copy_5(ret, class_type);
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn match_reference_generic(reference_type: *const Type, is_const: *mut bool) -> optional<*const Type> {
        let type_: optional<*const Type> =
            Type::match_unary_generic(reference_type, rt::ok!(Self::get_mutable_reference_generic()));
        if type_.to_bool() {
            if !is_const.is_null() {
                *is_const = false;
            }
            return type_;
        }
        let type_: optional<*const Type> =
            Type::match_unary_generic(reference_type, rt::ok!(Self::get_const_reference_generic()));
        if type_.to_bool() {
            if !is_const.is_null() {
                *is_const = true;
            }
            return type_;
        }
        optional::<*const Type>::from_nullopt_t_nullopt_t(NULLOPT)
    }
}
