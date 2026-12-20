// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/type-oracle.cc, src/torque/type-oracle.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrAbstractType, UniquePtrAggregateType, UniquePtrBitFieldStructType, UniquePtrClassType,
    UniquePtrStructType, UniquePtrTopType, UniquePtrType, allocator,
};
use crate::lib::optional::{NULLOPT, OptionalGenericType, optional};
use crate::lib::string::basic_string;
use crate::lib::vector::{
    VectorAggregateTypeUniquePtrAllocator, VectorBitFieldStructType, VectorBuiltinPointerType, VectorClassType,
    VectorGenericCallablePtrAllocator, VectorGenericParameter, VectorNamespaceUniquePtrAllocator,
    VectorStringAllocator, VectorTypePtrAllocator, VectorTypeUniquePtrAllocator,
};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::Flags;
use crate::src::torque::ast::{
    BitFieldStructDeclaration, ClassDeclaration, GenericCallableDeclaration, GenericTypeDeclaration, StructDeclaration,
};
use crate::src::torque::constants::{
    ARGUMENTS_TYPE_STRING, AbstractTypeFlag, BOOL_TYPE_STRING, BUILTIN_POINTER_TYPE_STRING, CONSTEXPR_BOOL_TYPE_STRING,
    CONSTEXPR_INSTANCE_TYPE_TYPE_STRING, CONSTEXPR_STRING_TYPE_STRING, CONST_FLOAT64_TYPE_STRING,
    CONST_INT31_TYPE_STRING, CONST_INT32_TYPE_STRING, CONST_REFERENCE_TYPE_STRING, CONST_SLICE_TYPE_STRING,
    CONST_STRING_TYPE_STRING, CONTEXT_TYPE_STRING, CPPHEAPPTR_TYPE_STRING, ClassFlag, EXTERNALPTR_TYPE_STRING,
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
    Callable, CurrentScope, Declarable, GenericDeclarableVtable, GenericType, Namespace, QualifiedName, Scope,
    TypeAlias, current_namespace,
};
use crate::src::torque::declarations::{Declarations, FROM_CONSTEXPR_MACRO_NAME};
use crate::src::torque::ls::globals::Construct;
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::types::{
    AbstractType, AggregateType, AggregateTypeVtable, BitFieldStructType, BuiltinPointerType, ClassType, Signature,
    SpecializationKey, StructType, TopType, Type, TypeBase, TypeVtable, UnionType,
};
use crate::src::torque::utils::{Deduplicator, report_error_i8_2};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeOracle {
    pub function_pointer_types: Deduplicator<BuiltinPointerType>,
    pub all_builtin_pointer_types: VectorBuiltinPointerType,
    pub union_types: Deduplicator<UnionType>,
    pub nominal_types: VectorTypeUniquePtrAllocator,
    pub aggregate_types: VectorAggregateTypeUniquePtrAllocator,
    pub bit_field_struct_types: VectorBitFieldStructType,
    pub top_types: VectorTypeUniquePtrAllocator,
    pub generic_type_instantiation_namespaces: VectorNamespaceUniquePtrAllocator,
    pub next_type_id: usize,
}

impl TypeOracle {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).function_pointer_types = Deduplicator::<BuiltinPointerType>::new();
        (*this).all_builtin_pointer_types = VectorBuiltinPointerType::new();
        (*this).union_types = Deduplicator::<UnionType>::new();
        (*this).nominal_types = VectorTypeUniquePtrAllocator::new();
        (*this).aggregate_types = VectorAggregateTypeUniquePtrAllocator::new();
        (*this).bit_field_struct_types = VectorBitFieldStructType::new();
        (*this).top_types = VectorTypeUniquePtrAllocator::new();
        (*this).generic_type_instantiation_namespaces = VectorNamespaceUniquePtrAllocator::new();
        (*this).next_type_id = 0;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        Deduplicator::<BuiltinPointerType>::construct_move(
            &raw mut (*this).function_pointer_types,
            &raw mut (*p1).function_pointer_types,
        );
        (*this).all_builtin_pointer_types =
            VectorBuiltinPointerType::new_move(&raw mut (*p1).all_builtin_pointer_types);
        Deduplicator::<UnionType>::construct_move(&raw mut (*this).union_types, &raw mut (*p1).union_types);
        (*this).nominal_types = VectorTypeUniquePtrAllocator::new_move(&raw mut (*p1).nominal_types);
        (*this).aggregate_types = VectorAggregateTypeUniquePtrAllocator::new_move(&raw mut (*p1).aggregate_types);
        (*this).bit_field_struct_types = VectorBitFieldStructType::new_move(&raw mut (*p1).bit_field_struct_types);
        (*this).top_types = VectorTypeUniquePtrAllocator::new_move(&raw mut (*p1).top_types);
        (*this).generic_type_instantiation_namespaces =
            VectorNamespaceUniquePtrAllocator::new_move(&raw mut (*p1).generic_type_instantiation_namespaces);
        (*this).next_type_id = (*p1).next_type_id;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorNamespaceUniquePtrAllocator::destroy_8(&raw mut (*this).generic_type_instantiation_namespaces);
        VectorTypeUniquePtrAllocator::destroy_8(&raw mut (*this).top_types);
        VectorBitFieldStructType::destroy_8(&raw mut (*this).bit_field_struct_types);
        VectorAggregateTypeUniquePtrAllocator::destroy_8(&raw mut (*this).aggregate_types);
        VectorTypeUniquePtrAllocator::destroy_8(&raw mut (*this).nominal_types);
        Deduplicator::<UnionType>::destroy(&raw mut (*this).union_types);
        VectorBuiltinPointerType::destroy_3(&raw mut (*this).all_builtin_pointer_types);
        Deduplicator::<BuiltinPointerType>::destroy(&raw mut (*this).function_pointer_types);
    }
}

impl Construct for TypeOracle {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { TypeOracle::construct(this) }
}

impl ConstructCopy<*mut TypeOracle, 0, (), (), (), (), (), (), (), (), (), (), 0> for TypeOracle {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { TypeOracle::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for TypeOracle {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TypeOracle::destroy(this) }
}

impl TypeOracle {
    #[inline]
    pub unsafe fn get_abstract_type(
        parent: *const Type,
        name: *mut basic_string<i8>,
        flags: Flags<AbstractTypeFlag, i32>,
        generated: *mut basic_string<i8>,
        non_constexpr_version: *const Type,
        specialized_from: *mut OptionalGenericType,
    ) -> *const AbstractType {
        rt::scoped!(
            UniquePtrAbstractType,
            ptr = {
                rt::temp!(t, OptionalGenericType);
                UniquePtrAbstractType::with_p({
                    let p = rt::operator_new(size_of::<AbstractType>()) as *mut AbstractType;

                    AbstractType::construct(p, parent, flags, name, generated, non_constexpr_version, {
                        OptionalGenericType::construct_copy(t.p(), specialized_from);
                        t.live()
                    });
                    p
                })
            }
        );
        let result = ptr.get() as *const AbstractType;
        if !non_constexpr_version.is_null() {
            ((**(non_constexpr_version as *const *const TypeVtable)).set_constexpr_version)(
                non_constexpr_version,
                result as *const Type,
            );
        }
        VectorTypeUniquePtrAllocator::push_back_move_move_9(
            &raw mut (*ContextualVariable::<Self, Self>::get()).nominal_types,
            &mut rt::scoped(UniquePtrType::from_unique_ptr::<UniquePtrAbstractType, AbstractType>(&raw mut ptr)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn get_struct_type(
        decl: *const StructDeclaration,
        specialized_from: *mut OptionalGenericType,
    ) -> *mut StructType {
        rt::scoped!(
            UniquePtrStructType,
            ptr = {
                rt::temp!(t, OptionalGenericType);
                UniquePtrStructType::with_p({
                    let p = rt::operator_new(size_of::<StructType>()) as *mut StructType;
                    let _part = rt::on_throw(|| rt::operator_delete(p as *mut rt::c_void));
                    rt::ok!(StructType::construct(p, current_namespace(), decl, {
                        OptionalGenericType::construct_copy(t.p(), specialized_from);
                        t.live()
                    }));
                    p
                })
            }
        );
        let result: *mut StructType = ptr.get();
        VectorAggregateTypeUniquePtrAllocator::push_back_move_move_9(
            &raw mut (*ContextualVariable::<Self, Self>::get()).aggregate_types,
            &mut rt::scoped(UniquePtrAggregateType::from_unique_ptr::<UniquePtrStructType, StructType>(&raw mut ptr)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn get_bit_field_struct_type(
        parent: *const Type,
        decl: *const BitFieldStructDeclaration,
    ) -> *mut BitFieldStructType {
        rt::scoped!(
            UniquePtrBitFieldStructType,
            ptr = UniquePtrBitFieldStructType::with_p({
                let p = rt::operator_new(size_of::<BitFieldStructType>()) as *mut BitFieldStructType;

                BitFieldStructType::construct(p, current_namespace(), parent, decl);
                p
            })
        );
        let result: *mut BitFieldStructType = ptr.get();
        VectorBitFieldStructType::push_back_move_move_9(
            &raw mut (*ContextualVariable::<Self, Self>::get()).bit_field_struct_types,
            &raw mut ptr,
        );
        result
    }

    #[inline]
    pub unsafe fn get_class_type(
        parent: *const Type,
        name: *const basic_string<i8>,
        flags: Flags<ClassFlag, i32>,
        generates: *const basic_string<i8>,
        decl: *mut ClassDeclaration,
        alias: *const TypeAlias,
    ) -> *mut ClassType {
        rt::scoped!(
            UniquePtrClassType,
            type_ = UniquePtrClassType::with_p({
                let p = rt::operator_new(size_of::<ClassType>()) as *mut ClassType;

                ClassType::construct(p, parent, current_namespace(), name, flags, generates, decl, alias);
                p
            })
        );
        let result: *mut ClassType = type_.get();
        VectorAggregateTypeUniquePtrAllocator::push_back_move_move_9(
            &raw mut (*ContextualVariable::<Self, Self>::get()).aggregate_types,
            &mut rt::scoped(UniquePtrAggregateType::from_unique_ptr::<UniquePtrClassType, ClassType>(&raw mut type_)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn get_builtin_pointer_type(
        argument_types: *mut VectorTypePtrAllocator,
        return_type: *const Type,
    ) -> *const BuiltinPointerType {
        let self_: *mut Self = ContextualVariable::<Self, Self>::get();
        let builtin_type: *const Type = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(Self::get_builtin_type_string(self_, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    *BUILTIN_POINTER_TYPE_STRING.p(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            }))
        };
        let result: *const BuiltinPointerType = {
            rt::temp!(t, VectorTypePtrAllocator);
            rt::temp!(t_2, BuiltinPointerType);
            Deduplicator::<BuiltinPointerType>::add(&raw mut (*self_).function_pointer_types, {
                BuiltinPointerType::construct(
                    t_2.p(),
                    builtin_type,
                    {
                        *t.p() = VectorTypePtrAllocator::new_move(argument_types);
                        t.live()
                    },
                    return_type,
                    VectorBuiltinPointerType::size(&raw const (*self_).all_builtin_pointer_types),
                );
                t_2.live()
            })
        };
        if BuiltinPointerType::function_pointer_type_id(result)
            == VectorBuiltinPointerType::size(&raw const (*self_).all_builtin_pointer_types)
        {
            VectorBuiltinPointerType::push_back_4(&raw mut (*self_).all_builtin_pointer_types, result);
        }
        result
    }

    #[inline]
    pub unsafe fn get_reference_generic(is_const: bool) -> *mut GenericType {
        rt::temp!(t, [basic_string<i8>; 1]);
        rt::temp!(t_2, VectorStringAllocator);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, QualifiedName);
        rt::ok!(Declarations::lookup_unique_generic_type({
            QualifiedName::construct_with_namespace_qualification(
                t_4.p(),
                {
                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(
                        t_3.p(),
                        if is_const { *CONST_REFERENCE_TYPE_STRING.p() } else { *MUTABLE_REFERENCE_TYPE_STRING.p() },
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                },
            );
            t_4.live()
        }))
    }

    #[inline]
    pub unsafe fn get_const_reference_generic() -> *mut GenericType { rt::ok!(Self::get_reference_generic(true)) }

    #[inline]
    pub unsafe fn get_mutable_reference_generic() -> *mut GenericType { rt::ok!(Self::get_reference_generic(false)) }

    #[inline]
    pub unsafe fn get_mutable_slice_generic() -> *mut GenericType {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, QualifiedName);
        rt::ok!(Declarations::lookup_unique_generic_type({
            QualifiedName::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t.p(), *MUTABLE_SLICE_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            t_2.live()
        }))
    }

    #[inline]
    pub unsafe fn get_const_slice_generic() -> *mut GenericType {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, QualifiedName);
        rt::ok!(Declarations::lookup_unique_generic_type({
            QualifiedName::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t.p(), *CONST_SLICE_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            t_2.live()
        }))
    }

    #[inline]
    pub unsafe fn get_weak_generic() -> *mut GenericType {
        rt::temp!(t, basic_string<i8>);
        Declarations::lookup_global_unique_generic_type({
            <basic_string<i8>>::construct_with_s(t.p(), *WEAK_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    }

    #[inline]
    pub unsafe fn get_smi_tagged_generic() -> *mut GenericType {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Declarations::lookup_global_unique_generic_type({
            <basic_string<i8>>::construct_with_s(t.p(), *SMI_TAGGED_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_lazy_generic() -> *mut GenericType {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Declarations::lookup_global_unique_generic_type({
            <basic_string<i8>>::construct_with_s(t.p(), *LAZY_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_reference_type(referenced_type: *const Type, is_const: bool) -> *const Type {
        let mut t = rt::room!([*const Type; 1]);
        rt::temp!(t_2, VectorTypePtrAllocator);
        rt::ok!(Self::get_generic_type_instance(rt::ok!(Self::get_reference_generic(is_const)), {
            VectorTypePtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                t_2.p(),
                initializer_list::<*const Type> {
                    __begin: {
                        t = [referenced_type];
                        &raw const t
                    } as *const *const Type,
                    __size: 1,
                },
            );
            t_2.live()
        }))
    }

    #[inline]
    pub unsafe fn get_mutable_reference_type(referenced_type: *const Type) -> *const Type {
        rt::ok!(Self::get_reference_type(referenced_type, false))
    }

    #[inline]
    pub unsafe fn get_mutable_slice_type(referenced_type: *const Type) -> *const Type {
        let mut t = rt::room!([*const Type; 1]);
        rt::temp!(t_2, VectorTypePtrAllocator);
        rt::ok!(Self::get_generic_type_instance(rt::ok!(Self::get_mutable_slice_generic()), {
            VectorTypePtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                t_2.p(),
                initializer_list::<*const Type> {
                    __begin: {
                        t = [referenced_type];
                        &raw const t
                    } as *const *const Type,
                    __size: 1,
                },
            );
            t_2.live()
        }))
    }

    #[inline]
    pub unsafe fn get_const_slice_type(referenced_type: *const Type) -> *const Type {
        let mut t = rt::room!([*const Type; 1]);
        rt::temp!(t_2, VectorTypePtrAllocator);
        rt::ok!(Self::get_generic_type_instance(rt::ok!(Self::get_const_slice_generic()), {
            VectorTypePtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                t_2.p(),
                initializer_list::<*const Type> {
                    __begin: {
                        t = [referenced_type];
                        &raw const t
                    } as *const *const Type,
                    __size: 1,
                },
            );
            t_2.live()
        }))
    }

    #[inline]
    pub unsafe fn all_builtin_pointer_types() -> *const VectorBuiltinPointerType {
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
        if ((**(a as *const *const TypeVtable)).is_subtype_of)(a, b) {
            return b;
        }
        if ((**(b as *const *const TypeVtable)).is_subtype_of)(b, a) {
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
    pub unsafe fn get_top_type(reason: *mut basic_string<i8>, source_type: *const Type) -> *const TopType {
        rt::scoped!(
            UniquePtrTopType,
            type_ = {
                rt::temp!(t, basic_string<i8>);
                UniquePtrTopType::with_p({
                    let p = rt::operator_new(size_of::<TopType>()) as *mut TopType;

                    TopType::construct(
                        p,
                        {
                            <basic_string<i8>>::construct_move(t.p(), reason);
                            t.live()
                        },
                        source_type,
                    );
                    p
                })
            }
        );
        let result: *mut TopType = type_.get();
        VectorTypeUniquePtrAllocator::push_back_move_move_9(
            &raw mut (*ContextualVariable::<Self, Self>::get()).top_types,
            &mut rt::scoped(UniquePtrType::from_unique_ptr::<UniquePtrTopType, TopType>(&raw mut type_)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn get_arguments_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *ARGUMENTS_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_bool_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *BOOL_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_constexpr_bool_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *CONSTEXPR_BOOL_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_constexpr_string_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *CONSTEXPR_STRING_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_constexpr_instance_type_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(
                t.p(),
                *CONSTEXPR_INSTANCE_TYPE_TYPE_STRING.p(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_void_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *VOID_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_raw_ptr_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *RAWPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_external_pointer_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *EXTERNALPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_cpp_heap_pointer_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *CPPHEAPPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_trusted_pointer_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *TRUSTEDPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_protected_pointer_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *PROTECTEDPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_object_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *OBJECT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_heap_object_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *HEAP_OBJECT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_tagged_zero_pattern_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(
                t.p(),
                *TAGGED_ZERO_PATTERN_TYPE_STRING.p(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_js_any_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *JSANY_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_js_object_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *JSOBJECT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_tagged_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *TAGGED_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_strong_tagged_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *STRONG_TAGGED_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_uninitialized_heap_object_type() -> *const Type {
        rt::temp!(t, [basic_string<i8>; 1]);
        rt::temp!(t_2, VectorStringAllocator);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, QualifiedName);
        rt::ok!(Self::get_builtin_type(ContextualVariable::<Self, Self>::get(), {
            QualifiedName::construct_with_namespace_qualification(
                t_4.p(),
                {
                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(
                        t_3.p(),
                        *UNINITIALIZED_HEAP_OBJECT_TYPE_STRING.p(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                },
            );
            t_4.live()
        }))
    }

    #[inline]
    pub unsafe fn get_smi_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *SMI_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_const_string_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *CONST_STRING_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_string_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *STRING_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_number_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *NUMBER_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_int_ptr_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *INTPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_uint_ptr_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *UINTPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_int64_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *INT64_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_uint64_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *UINT64_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_int32_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *INT32_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_uint32_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *UINT32_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_uint31_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *UINT31_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_int16_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *INT16_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_uint16_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *UINT16_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_int8_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *INT8_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_uint8_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *UINT8_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_float64_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *FLOAT64_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_float64_or_undefined_or_hole_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(
                t.p(),
                *FLOAT64_OR_UNDEFINED_OR_HOLE_TYPE_STRING.p(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_const_float64_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *CONST_FLOAT64_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_integer_literal_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *INTEGER_LITERAL_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_never_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *NEVER_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_const_int31_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *CONST_INT31_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_const_int32_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *CONST_INT32_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_context_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *CONTEXT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_no_context_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *NO_CONTEXT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_native_context_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *NATIVE_CONTEXT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn get_js_function_type() -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::ok!(Self::get_builtin_type_string(ContextualVariable::<Self, Self>::get(), {
            <basic_string<i8>>::construct_with_s(t.p(), *JS_FUNCTION_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }

    #[inline]
    pub unsafe fn implicitly_convertable_from(to: *const Type, mut from: *const Type) -> optional<*const Type> {
        while !from.is_null() {
            {
                rt::local!(range, VectorGenericCallablePtrAllocator);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::ok!(Declarations::lookup_generic(range, {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            *FROM_CONSTEXPR_MACRO_NAME.p(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    }));
                }
                let _range = rt::guard(range);
                for from_constexpr in rt::values(
                    VectorGenericCallablePtrAllocator::begin(range).__i,
                    VectorGenericCallablePtrAllocator::end(range).__i,
                ) {
                    {
                        rt::local!(specialization, optional<*const Callable>);
                        {
                            let mut t = rt::room!([*const Type; 2]);
                            rt::temp!(t_2, VectorTypePtrAllocator);
                            optional::<*const Callable>::construct_from_optional_move(specialization, &mut GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::get_specialization(from_constexpr as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>, {
                                VectorTypePtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_2.p(), initializer_list::<*const Type> { __begin: {
                                    t = [to, from];
                                    &raw const t
                                } as *const *const Type, __size: 2 });
                                t_2.live()
                            }));
                        }
                        if (*specialization).to_bool() {
                            if {
                                rt::temp!(t, VectorTypePtrAllocator);
                                let mut t_2 = rt::room!([*const Type; 1]);
                                rt::temp!(t_3, VectorTypePtrAllocator);
                                eq(
                                    {
                                        Signature::get_explicit_types(
                                            t.p(),
                                            Callable::signature(*optional::<*const Callable>::deref_mut(
                                                specialization,
                                            )),
                                        );
                                        t.live()
                                    },
                                    {
                                        VectorTypePtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*const Type> {
                                                __begin: {
                                                    t_2 = [from];
                                                    &raw const t_2
                                                }
                                                    as *const *const Type,
                                                __size: 1,
                                            },
                                        );
                                        t_3.live()
                                    },
                                )
                            } {
                                return optional::from_v(from);
                            }
                        }
                    }
                }
            }
            from = Type::parent(from);
        }
        optional::from_nullopt_t_nullopt_t_2(NULLOPT)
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
    pub unsafe fn get_builtin_type_string(this: *mut Self, name: *const basic_string<i8>) -> *const Type {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, QualifiedName);
        rt::ok!(Self::get_builtin_type(this, {
            QualifiedName::construct(t_2.p(), {
                <basic_string<i8>>::construct_copy(t.p(), name);
                t.live()
            });
            t_2.live()
        }))
    }
}

impl rt::Destroy for TypeOracle {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeOracle) { TypeOracle::destroy(this) }
}

impl TypeOracle {
    pub unsafe fn get_aggregate_types() -> *const VectorAggregateTypeUniquePtrAllocator {
        &raw const (*ContextualVariable::<Self, Self>::get()).aggregate_types
    }

    pub unsafe fn get_bit_field_struct_types() -> *const VectorBitFieldStructType {
        &raw const (*ContextualVariable::<Self, Self>::get()).bit_field_struct_types
    }

    pub unsafe fn finalize_aggregate_types() {
        let mut current: usize = 0;
        while current
            != VectorAggregateTypeUniquePtrAllocator::size(
                &raw const (*ContextualVariable::<Self, Self>::get()).aggregate_types,
            )
        {
            let p: *mut UniquePtrAggregateType = VectorAggregateTypeUniquePtrAllocator::index(
                &raw mut (*ContextualVariable::<Self, Self>::get()).aggregate_types,
                current,
            );
            current = current.wrapping_add(1);
            let object = (*p).arrow() as *const AggregateType;
            rt::ok!(((**(object as *const *const AggregateTypeVtable)).finalize)(object));
        }
    }

    pub unsafe fn get_generic_type_instance(
        generic_type: *mut GenericType,
        arg_types: *mut VectorTypePtrAllocator,
    ) -> *const Type {
        let params: *const VectorGenericParameter =
            GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration>::generic_parameters(
                generic_type as *const GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration>,
            );
        if VectorGenericParameter::size(params) != VectorTypePtrAllocator::size(arg_types) {
            {
                report_error_i8_2::<22, *mut usize, 18, *mut usize, 12, usize, usize>(
                    rt::literal(b"Generic struct takes \0"),
                    &mut VectorGenericParameter::size(params),
                    rt::literal(b" parameters, but \0"),
                    &mut VectorTypePtrAllocator::size(arg_types),
                    rt::literal(b" were given\0"),
                );
                return rt::nothing();
            };
        }
        let mut specialization: optional<*const Type> =
            GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration>::get_specialization(
                generic_type as *const GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration>,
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
                ContextualVariableScope::<CurrentScope, *mut Scope>::construct_6(
                    generic_scope,
                    Declarable::parent_scope(generic_type as *const Declarable),
                );
                let _generic_scope = rt::guard(generic_scope);
                {
                    rt::temp!(t, SpecializationKey<GenericType>);
                    rt::temp!(t_2, OptionalGenericType);
                    rt::ok!(TypeVisitor::compute_type_type_declaration(
                        GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration>::declaration(
                            generic_type as *const GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration>
                        ),
                        {
                            *t_2.p() = OptionalGenericType::from_v({
                                let v = t.p();
                                (*v).generic = generic_type;
                                VectorTypePtrAllocator::construct_copy_2(&raw mut (*v).specialized_types, arg_types);
                                t.live()
                            });
                            t_2.live()
                        },
                        requester_scope
                    ))
                }
            };
            rt::ok!(GenericDeclarableVtable::<*const Type, *mut GenericTypeDeclaration>::add_specialization(
                generic_type as *mut GenericDeclarableVtable<*const Type, *mut GenericTypeDeclaration>,
                arg_types,
                type_
            ));
            type_
        }
    }

    pub unsafe fn create_generic_type_instantiation_namespace() -> *mut Namespace {
        VectorNamespaceUniquePtrAllocator::push_back_move_move_9(
            &raw mut (*ContextualVariable::<Self, Self>::get()).generic_type_instantiation_namespaces,
            &mut rt::scoped(make_unique_namespace(*GENERIC_TYPE_INSTANTIATION_NAMESPACE_STRING.p())).0,
        );
        (*VectorNamespaceUniquePtrAllocator::back(
            &raw mut (*ContextualVariable::<Self, Self>::get()).generic_type_instantiation_namespaces,
        ))
        .get()
    }

    /// By construction, this list of all classes is topologically sorted w.r.t.
    /// inheritance.
    pub unsafe fn get_classes(ret: *mut VectorClassType) {
        *ret = VectorClassType::new();
        let _result = rt::guard(ret);
        let range = &raw mut (*ContextualVariable::<Self, Self>::get()).aggregate_types;
        for t in rt::each(
            VectorAggregateTypeUniquePtrAllocator::begin(range).__i,
            VectorAggregateTypeUniquePtrAllocator::end(range).__i,
        ) {
            let class_type: *mut ClassType = ClassType::dynamic_cast((*t).get() as *mut TypeBase);
            if !class_type.is_null() {
                VectorClassType::push_back_4(ret, class_type);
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
        optional::from_nullopt_t_nullopt_t_2(NULLOPT)
    }
}
