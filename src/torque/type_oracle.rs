// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/type-oracle.cc, src/torque/type-oracle.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{MaybeSpecializationKey, NULLOPT, optional_2};
use crate::lib::string::string;
use crate::lib::vector::{
    GenericParameters, TypeVector, VectorAggregateType, VectorBitFieldStructType, VectorNamespace, VectorTypeUniquePtr,
    vector,
};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::{AbstractTypeFlags, ClassFlags};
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
use crate::src::torque::copies::lib::memory::make_unique_namespace_str;
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::declarable::{
    Callable, CurrentScope, GenericCallable, GenericType, Namespace, QualifiedName, Scope, TypeAlias, current_namespace,
};
use crate::src::torque::declarations::{Declarations, FROM_CONSTEXPR_MACRO_NAME};
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::types::{
    AbstractType, AggregateType, BitFieldStructType, BuiltinPointerType, ClassType, SpecializationKey, StructType,
    TopType, Type, UnionType,
};
use crate::src::torque::utils::{Deduplicator, report_error_i8};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeOracle {
    pub function_pointer_types: Deduplicator<BuiltinPointerType>,
    pub all_builtin_pointer_types: vector<Ptr<BuiltinPointerType>, allocator<Ptr<BuiltinPointerType>>>,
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
    pub unsafe fn construct(&self) {
        self.m().function_pointer_types = Deduplicator::<BuiltinPointerType>::new();
        self.m().all_builtin_pointer_types =
            vector::<Ptr<BuiltinPointerType>, allocator<Ptr<BuiltinPointerType>>>::new();
        self.m().union_types = Deduplicator::<UnionType>::new();
        self.m().nominal_types = VectorTypeUniquePtr::new();
        self.m().aggregate_types = VectorAggregateType::new();
        self.m().bit_field_struct_types = VectorBitFieldStructType::new();
        self.m().top_types = VectorTypeUniquePtr::new();
        self.m().generic_type_instantiation_namespaces = VectorNamespace::new();
        self.m().next_type_id = 0;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.function_pointer_types.construct_move(other.function_pointer_types.p());
        self.m().all_builtin_pointer_types = vector::new_move(other.all_builtin_pointer_types.p());
        self.union_types.construct_move(other.union_types.p());
        self.m().nominal_types = VectorTypeUniquePtr::new_move(other.nominal_types.p());
        self.m().aggregate_types = VectorAggregateType::new_move(other.aggregate_types.p());
        self.m().bit_field_struct_types = VectorBitFieldStructType::new_move(other.bit_field_struct_types.p());
        self.m().top_types = VectorTypeUniquePtr::new_move(other.top_types.p());
        self.m().generic_type_instantiation_namespaces =
            VectorNamespace::new_move(other.generic_type_instantiation_namespaces.p());
        self.m().next_type_id = other.next_type_id;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.generic_type_instantiation_namespaces.destroy_4();
        self.top_types.destroy_4();
        self.bit_field_struct_types.destroy_4();
        self.aggregate_types.destroy_4();
        self.nominal_types.destroy_4();
        self.union_types.destroy();
        self.all_builtin_pointer_types.destroy_3();
        self.function_pointer_types.destroy();
    }

    #[inline]
    pub unsafe fn get_abstract_type(
        parent: Ptr<Type>,
        name: Ptr<string>,
        flags: AbstractTypeFlags,
        generated: Ptr<string>,
        non_constexpr_version: Ptr<Type>,
        specialized_from: Ptr<MaybeSpecializationKey>,
    ) -> Ptr<AbstractType> {
        rt::scoped!(unique_ptr<AbstractType, default_delete<AbstractType>>, ptr = {
            rt::temp!(t, MaybeSpecializationKey);
            unique_ptr::<AbstractType, default_delete<AbstractType>>::with_ptr({
                let p = rt::operator_new(size_of::<AbstractType>()).cast::<AbstractType>();

                p.construct(parent, flags, name, generated, non_constexpr_version, {
                    t.p().construct_copy(specialized_from);
                    t.live()
                });
                p
            })
        });
        let result: Ptr<AbstractType> = ptr.get();
        if !non_constexpr_version.is_null() {
            // DCHECK(ptr->is_constexpr());
            non_constexpr_version.dyn_set_constexpr_version(result.cast());
        }
        ContextualVariable::<Self, Self>::get().nominal_types.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<Type, default_delete<Type>>::from_unique_ptr(ptr.p())).0,
        ));
        result
    }

    #[inline]
    pub unsafe fn get_struct_type(
        decl: Ptr<StructDeclaration>,
        specialized_from: Ptr<MaybeSpecializationKey>,
    ) -> Ptr<StructType> {
        rt::scoped!(unique_ptr<StructType, default_delete<StructType>>, ptr = {
            rt::temp!(t, MaybeSpecializationKey);
            unique_ptr::<StructType, default_delete<StructType>>::with_ptr({
                let p = rt::operator_new(size_of::<StructType>()).cast::<StructType>();
                let _part = rt::on_throw(|| rt::operator_delete(p.cast::<rt::c_void>()));
                rt::ok!(p.construct(current_namespace(), decl, {
                    t.p().construct_copy(specialized_from);
                    t.live()
                }));
                p
            })
        });
        let result: Ptr<StructType> = ptr.get();
        ContextualVariable::<Self, Self>::get().aggregate_types.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AggregateType, default_delete<AggregateType>>::from_unique_ptr(ptr.p())).0,
        ));
        result
    }

    #[inline]
    pub unsafe fn get_bit_field_struct_type(
        parent: Ptr<Type>,
        decl: Ptr<BitFieldStructDeclaration>,
    ) -> Ptr<BitFieldStructType> {
        rt::scoped!(unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>, ptr = unique_ptr::<BitFieldStructType, default_delete<BitFieldStructType>>::with_ptr({
            let p = rt::operator_new(size_of::<BitFieldStructType>()).cast::<BitFieldStructType>();

            p.construct(current_namespace(), parent, decl);
            p
        }));
        let result: Ptr<BitFieldStructType> = ptr.get();
        ContextualVariable::<Self, Self>::get().bit_field_struct_types.push_back_move_3(ptr.p());
        result
    }

    #[inline]
    pub unsafe fn get_class_type(
        parent: Ptr<Type>,
        name: Ptr<string>,
        flags: ClassFlags,
        generates: Ptr<string>,
        decl: Ptr<ClassDeclaration>,
        alias: Ptr<TypeAlias>,
    ) -> Ptr<ClassType> {
        rt::scoped!(unique_ptr<ClassType, default_delete<ClassType>>, type_ = unique_ptr::<ClassType, default_delete<ClassType>>::with_ptr({
            let p = rt::operator_new(size_of::<ClassType>()).cast::<ClassType>();

            p.construct(parent, current_namespace(), name, flags, generates, decl, alias);
            p
        }));
        let result: Ptr<ClassType> = type_.get();
        ContextualVariable::<Self, Self>::get().aggregate_types.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AggregateType, default_delete<AggregateType>>::from_unique_ptr(type_.p())).0,
        ));
        result
    }

    #[inline]
    pub unsafe fn get_builtin_pointer_type(
        argument_types: Ptr<TypeVector>,
        return_type: Ptr<Type>,
    ) -> Ptr<BuiltinPointerType> {
        let self_: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        let builtin_type: Ptr<Type> = rt::ok!(self_.get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*BUILTIN_POINTER_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )));
        let result: Ptr<BuiltinPointerType> = {
            rt::temp!(t, TypeVector);
            rt::temp!(t_2, BuiltinPointerType);
            self_.function_pointer_types.add({
                t_2.p().construct(
                    builtin_type,
                    {
                        *t.p().m() = TypeVector::new_move(argument_types);
                        t.live()
                    },
                    return_type,
                    self_.all_builtin_pointer_types.size(),
                );
                t_2.live()
            })
        };
        if result.function_pointer_type_id() == self_.all_builtin_pointer_types.size() {
            self_.all_builtin_pointer_types.push_back_copy_4(result);
        }
        result
    }

    #[inline]
    pub unsafe fn get_reference_generic(is_const: bool) -> Ptr<GenericType> {
        rt::ok!(Declarations::lookup_unique_generic_type(Ptr::to(
            &mut rt::scoped(QualifiedName::with_namespace_qualification(
                Ptr::to(
                    &mut rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                        initializer_list::<string>::of(
                            &rt::scoped([string::with_value(
                                *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                rt::zeroed!(allocator<i8>)
                            )])
                            .0
                        )
                    ))
                    .0
                ),
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        if is_const { *CONST_REFERENCE_TYPE_STRING.p() } else { *MUTABLE_REFERENCE_TYPE_STRING.p() },
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                )
            ))
            .0
        )))
    }

    #[inline]
    pub unsafe fn get_const_reference_generic() -> Ptr<GenericType> { rt::ok!(Self::get_reference_generic(true)) }

    #[inline]
    pub unsafe fn get_mutable_reference_generic() -> Ptr<GenericType> { rt::ok!(Self::get_reference_generic(false)) }

    #[inline]
    pub unsafe fn get_mutable_slice_generic() -> Ptr<GenericType> {
        rt::ok!(Declarations::lookup_unique_generic_type(Ptr::to(
            &mut rt::scoped(QualifiedName::new(Ptr::to(
                &mut rt::scoped(string::with_value(*MUTABLE_SLICE_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
            )))
            .0
        )))
    }

    #[inline]
    pub unsafe fn get_const_slice_generic() -> Ptr<GenericType> {
        rt::ok!(Declarations::lookup_unique_generic_type(Ptr::to(
            &mut rt::scoped(QualifiedName::new(Ptr::to(
                &mut rt::scoped(string::with_value(*CONST_SLICE_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
            )))
            .0
        )))
    }

    #[inline]
    pub unsafe fn get_weak_generic() -> Ptr<GenericType> {
        Declarations::lookup_global_unique_generic_type(Ptr::to(
            &mut rt::scoped(string::with_value(*WEAK_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0,
        ))
    }

    #[inline]
    pub unsafe fn get_smi_tagged_generic() -> Ptr<GenericType> {
        rt::ok!(Declarations::lookup_global_unique_generic_type(Ptr::to(
            &mut rt::scoped(string::with_value(*SMI_TAGGED_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_lazy_generic() -> Ptr<GenericType> {
        rt::ok!(Declarations::lookup_global_unique_generic_type(Ptr::to(
            &mut rt::scoped(string::with_value(*LAZY_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_reference_type(referenced_type: Ptr<Type>, is_const: bool) -> Ptr<Type> {
        rt::ok!(Self::get_generic_type_instance(
            rt::ok!(Self::get_reference_generic(is_const)),
            Ptr::to(&mut rt::scoped(TypeVector::from_initializer_list_ptr(initializer_list::of(&[referenced_type]))).0)
        ))
    }

    #[inline]
    pub unsafe fn get_mutable_reference_type(referenced_type: Ptr<Type>) -> Ptr<Type> {
        rt::ok!(Self::get_reference_type(referenced_type, false))
    }

    #[inline]
    pub unsafe fn get_mutable_slice_type(referenced_type: Ptr<Type>) -> Ptr<Type> {
        rt::ok!(Self::get_generic_type_instance(
            rt::ok!(Self::get_mutable_slice_generic()),
            Ptr::to(&mut rt::scoped(TypeVector::from_initializer_list_ptr(initializer_list::of(&[referenced_type]))).0)
        ))
    }

    #[inline]
    pub unsafe fn get_const_slice_type(referenced_type: Ptr<Type>) -> Ptr<Type> {
        rt::ok!(Self::get_generic_type_instance(
            rt::ok!(Self::get_const_slice_generic()),
            Ptr::to(&mut rt::scoped(TypeVector::from_initializer_list_ptr(initializer_list::of(&[referenced_type]))).0)
        ))
    }

    #[inline]
    pub unsafe fn all_builtin_pointer_types() -> Ptr<vector<Ptr<BuiltinPointerType>, allocator<Ptr<BuiltinPointerType>>>>
    {
        ContextualVariable::<Self, Self>::get().all_builtin_pointer_types.p()
    }

    #[inline]
    pub unsafe fn get_union_type(type_: Ptr<UnionType>) -> Ptr<Type> {
        let single: optional_2<Ptr<Type>> = type_.get_single_member();
        if single.to_bool() {
            return *single.deref_mut();
        }
        {
            rt::temp!(t, UnionType);
            ContextualVariable::<Self, Self>::get()
                .union_types
                .add({
                    t.p().construct_move(type_);
                    t.live()
                })
                .cast()
        }
    }

    #[inline]
    pub unsafe fn get_union_type_type(a: Ptr<Type>, b: Ptr<Type>) -> Ptr<Type> {
        if a.dyn_is_subtype_of(b) {
            return b;
        }
        if b.dyn_is_subtype_of(a) {
            return a;
        }
        let mut result = rt::room!(UnionType);
        UnionType::from_type(result.p(), a);
        let _result = rt::guard(result.p());
        rt::ok!(result.extend(b));
        {
            rt::temp!(t, UnionType);
            Self::get_union_type({
                t.p().construct_move(result.p());
                t.live()
            })
        }
    }

    #[inline]
    pub unsafe fn get_top_type(reason: Ptr<string>, source_type: Ptr<Type>) -> Ptr<TopType> {
        rt::scoped!(unique_ptr<TopType, default_delete<TopType>>, type_ = {
            rt::temp!(t, string);
            unique_ptr::<TopType, default_delete<TopType>>::with_ptr({
                let p = rt::operator_new(size_of::<TopType>()).cast::<TopType>();

                p.construct({
                    *t.p().m() = string::new_move(reason);
                    t.live()
                }, source_type);
                p
            })
        });
        let result: Ptr<TopType> = type_.get();
        ContextualVariable::<Self, Self>::get().top_types.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<Type, default_delete<Type>>::from_unique_ptr(type_.p())).0,
        ));
        result
    }

    #[inline]
    pub unsafe fn get_arguments_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*ARGUMENTS_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_bool_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*BOOL_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_constexpr_bool_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*CONSTEXPR_BOOL_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_constexpr_string_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*CONSTEXPR_STRING_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_constexpr_instance_type_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*CONSTEXPR_INSTANCE_TYPE_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_void_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*VOID_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_raw_ptr_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*RAWPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_external_pointer_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*EXTERNALPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_cpp_heap_pointer_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*CPPHEAPPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_trusted_pointer_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*TRUSTEDPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_protected_pointer_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*PROTECTEDPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_object_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*OBJECT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_heap_object_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*HEAP_OBJECT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_tagged_zero_pattern_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*TAGGED_ZERO_PATTERN_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_js_any_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*JSANY_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_js_object_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*JSOBJECT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_tagged_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*TAGGED_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_strong_tagged_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*STRONG_TAGGED_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_uninitialized_heap_object_type() -> Ptr<Type> {
        rt::ok!(
            ContextualVariable::<Self, Self>::get().get_builtin_type(Ptr::to(
                &mut rt::scoped(QualifiedName::with_namespace_qualification(
                    Ptr::to(
                        &mut rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                            initializer_list::<string>::of(
                                &rt::scoped([string::with_value(
                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                    rt::zeroed!(allocator<i8>)
                                )])
                                .0
                            )
                        ))
                        .0
                    ),
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            *UNINITIALIZED_HEAP_OBJECT_TYPE_STRING.p(),
                            rt::zeroed!(allocator<i8>)
                        ))
                        .0
                    )
                ))
                .0
            ))
        )
    }

    #[inline]
    pub unsafe fn get_smi_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*SMI_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_const_string_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*CONST_STRING_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_string_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*STRING_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_number_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*NUMBER_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_int_ptr_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*INTPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_uint_ptr_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*UINTPTR_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_int64_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*INT64_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_uint64_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*UINT64_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_int32_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*INT32_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_uint32_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*UINT32_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_uint31_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*UINT31_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_int16_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*INT16_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_uint16_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*UINT16_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_int8_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*INT8_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_uint8_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*UINT8_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_float64_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*FLOAT64_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_float64_or_undefined_or_hole_type() -> Ptr<Type> {
        rt::ok!(
            ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
                &mut rt::scoped(string::with_value(
                    *FLOAT64_OR_UNDEFINED_OR_HOLE_TYPE_STRING.p(),
                    rt::zeroed!(allocator<i8>)
                ))
                .0
            ))
        )
    }

    #[inline]
    pub unsafe fn get_const_float64_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*CONST_FLOAT64_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_integer_literal_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*INTEGER_LITERAL_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_never_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*NEVER_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_const_int31_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*CONST_INT31_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_const_int32_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*CONST_INT32_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_context_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*CONTEXT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_no_context_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*NO_CONTEXT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_native_context_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*NATIVE_CONTEXT_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn get_js_function_type() -> Ptr<Type> {
        rt::ok!(ContextualVariable::<Self, Self>::get().get_builtin_type_string(Ptr::to(
            &mut rt::scoped(string::with_value(*JS_FUNCTION_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0
        )))
    }

    #[inline]
    pub unsafe fn implicitly_convertable_from(to: Ptr<Type>, mut from: Ptr<Type>) -> optional_2<Ptr<Type>> {
        while !from.is_null() {
            {
                rt::local!(range, vector<Ptr<GenericCallable>, allocator<Ptr<GenericCallable>>>);
                rt::ok!(Declarations::lookup_generic(
                    range,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(*FROM_CONSTEXPR_MACRO_NAME.p(), rt::zeroed!(allocator<i8>)))
                            .0
                    )
                ));
                let _range = rt::guard(range);
                for from_constexpr in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    let specialization: optional_2<Ptr<Callable>> = optional_2::<Ptr<Callable>>::from_optional::<
                        Ptr<Callable>,
                    >(Ptr::to(
                        &mut from_constexpr.get_specialization(Ptr::to(
                            &mut rt::scoped(TypeVector::from_initializer_list_ptr(initializer_list::of(&[to, from]))).0,
                        )),
                    ));
                    if specialization.to_bool() {
                        if {
                            rt::temp!(t, TypeVector);
                            rt::temp!(t_2, TypeVector);
                            eq(
                                {
                                    (*specialization.deref_mut()).signature().get_explicit_types(t.p());
                                    t.live()
                                },
                                {
                                    *t_2.p().m() = TypeVector::from_initializer_list_ptr(initializer_list::of(&[from]));
                                    t_2.live()
                                },
                            )
                        } {
                            return optional_2::from_value(from);
                        }
                    }
                }
            }
            from = from.parent();
        }
        optional_2::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn fresh_type_id() -> usize {
        let p = ContextualVariable::<Self, Self>::get().next_type_id.p();
        let v = *p;
        *p.m() = v.wrapping_add(1);
        v
    }

    #[inline]
    pub unsafe fn get_builtin_type(&self, name: Ptr<QualifiedName>) -> Ptr<Type> {
        rt::ok!(Declarations::lookup_global_type(name))
    }

    #[inline]
    pub unsafe fn get_builtin_type_string(&self, name: Ptr<string>) -> Ptr<Type> {
        rt::ok!(self.get_builtin_type(Ptr::to(
            &mut rt::scoped(QualifiedName::new(Ptr::to(&mut rt::scoped(string::new_copy(name)).0))).0
        )))
    }
}

impl rt::Destroy for TypeOracle {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeOracle) { TypeOracle::destroy(&*this) }
}

impl TypeOracle {
    pub unsafe fn get_aggregate_types() -> Ptr<VectorAggregateType> {
        ContextualVariable::<Self, Self>::get().aggregate_types.p()
    }

    pub unsafe fn get_bit_field_struct_types() -> Ptr<VectorBitFieldStructType> {
        ContextualVariable::<Self, Self>::get().bit_field_struct_types.p()
    }

    pub unsafe fn finalize_aggregate_types() {
        let mut current: usize = 0;
        while current != ContextualVariable::<Self, Self>::get().aggregate_types.size() {
            let p: Ptr<unique_ptr<AggregateType, default_delete<AggregateType>>> =
                ContextualVariable::<Self, Self>::get().aggregate_types.index_mut(current);
            current = current.wrapping_add(1);
            rt::ok!(p.arrow().finalize());
        }
    }

    pub unsafe fn get_generic_type_instance(generic_type: Ptr<GenericType>, arg_types: Ptr<TypeVector>) -> Ptr<Type> {
        let params: Ptr<GenericParameters> = generic_type.generic_parameters();
        if params.size() != arg_types.size() {
            {
                report_error_i8::<usize, usize, 22, usize, 18, usize, 12>(
                    Ptr::new(rt::literal(b"Generic struct takes \0")),
                    Ptr::to(&mut params.size()),
                    Ptr::new(rt::literal(b" parameters, but \0")),
                    Ptr::to(&mut arg_types.size()),
                    Ptr::new(rt::literal(b" were given\0")),
                );
                return rt::nothing();
            };
        }
        let specialization: optional_2<Ptr<Type>> = generic_type.get_specialization(arg_types);
        if specialization.to_bool() {
            *specialization.deref_mut()
        } else {
            // add_specialization can raise an error, which should be reported in the
            // scope of the code requesting the specialization, not the generic type's
            // parent scope, hence the following block.
            let type_: Ptr<Type> = {
                let requester_scope = *ContextualVariable::<CurrentScope, Ptr<Scope>>::get();
                rt::local!(generic_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
                generic_scope.construct_3(generic_type.parent_scope());
                let _generic_scope = rt::guard(generic_scope);
                rt::ok!(TypeVisitor::compute_type_type_declaration(
                    generic_type.declaration(),
                    Ptr::to(
                        &mut rt::scoped(MaybeSpecializationKey::from_value(Ptr::to(
                            &mut rt::scoped(SpecializationKey::<GenericType> {
                                generic: generic_type,
                                specialized_types: TypeVector::new_copy_2(arg_types)
                            })
                            .0
                        )))
                        .0
                    ),
                    requester_scope
                ))
            };
            rt::ok!(generic_type.add_specialization(arg_types, type_));
            type_
        }
    }

    pub unsafe fn create_generic_type_instantiation_namespace() -> Ptr<Namespace> {
        ContextualVariable::<Self, Self>::get().generic_type_instantiation_namespaces.push_back_move_3(Ptr::to(
            &mut rt::scoped(make_unique_namespace_str(*GENERIC_TYPE_INSTANTIATION_NAMESPACE_STRING.p())).0,
        ));
        ContextualVariable::<Self, Self>::get().generic_type_instantiation_namespaces.back_mut().get()
    }

    /// By construction, this list of all classes is topologically sorted w.r.t.
    /// inheritance.
    pub unsafe fn get_classes(ret: Ptr<vector<Ptr<ClassType>, allocator<Ptr<ClassType>>>>) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        let range = ContextualVariable::<Self, Self>::get().aggregate_types.p();
        for t in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            let class_type: Ptr<ClassType> = ClassType::dynamic_cast_mut(t.get().cast());
            if !class_type.is_null() {
                ret.push_back_copy_4(class_type);
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn match_reference_generic(reference_type: Ptr<Type>, is_const: Ptr<bool>) -> optional_2<Ptr<Type>> {
        let type_: optional_2<Ptr<Type>> =
            Type::match_unary_generic(reference_type, rt::ok!(Self::get_mutable_reference_generic()));
        if type_.to_bool() {
            if !is_const.is_null() {
                *is_const.m() = false;
            }
            return type_;
        }
        let type_: optional_2<Ptr<Type>> =
            Type::match_unary_generic(reference_type, rt::ok!(Self::get_const_reference_generic()));
        if type_.to_bool() {
            if !is_const.is_null() {
                *is_const.m() = true;
            }
            return type_;
        }
        optional_2::from_nullopt_t(NULLOPT)
    }
}
