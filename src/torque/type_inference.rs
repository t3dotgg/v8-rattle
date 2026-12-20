// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/type-inference.cc, src/torque/type-inference.h

use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__hash_table::{__hash_iterator, __hash_node_5ff8};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::{
    MaybeSpecializationKey, __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_string_0,
    __optional_storage_base_string,
};
use crate::lib::__vector::vector::{
    GenericParameters, vector_TypeExpression_ptr, vector_const_Type_ptr, vector_optional_const_Type_ptr, vector_string,
};
use crate::lib::string::{hash_string, string};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_string_usize};
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::ast::{AstNode, BasicTypeExpression, TypeExpression};
use crate::src::torque::copies::lib::__algorithm::transform::transform_756b;
use crate::src::torque::declarable::{GenericType, QualifiedName};
use crate::src::torque::declarations::Declarations;
use crate::src::torque::types::Type;
use crate::src::torque::utils::{Error_i8_array_ref_80, MessageBuilder};

impl TypeArgumentInference {
    pub unsafe fn ctor(
        this: *mut Self,
        type_parameters: *const GenericParameters,
        explicit_type_arguments: *const vector_const_Type_ptr,
        term_parameters: *const vector_TypeExpression_ptr,
        term_argument_types: *const vector_optional_const_Type_ptr,
    ) {
        (*this).num_explicit_ = vector_const_Type_ptr::size(explicit_type_arguments);
        unordered_map_string_usize::ctor_usize(
            &raw mut (*this).type_parameter_from_name_,
            GenericParameters::size(type_parameters),
            rt::zeroed!(hash_string),
            rt::zeroed!(__Cr_equal_to_7c429<string>),
        );
        let _part = rt::part(&raw mut (*this).type_parameter_from_name_);
        vector_optional_const_Type_ptr::__Cr_ctor_usize_d0279(
            &raw mut (*this).inferred_,
            GenericParameters::size(type_parameters),
        );
        let _part_2 = rt::part(&raw mut (*this).inferred_);
        (*this).failure_reason_ = __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_5e35f();
        let _part_3 = rt::part(&raw mut (*this).failure_reason_);
        if (*this).num_explicit_ > GenericParameters::size(type_parameters) {
            {
                rt::temp!(t_1, string);
                Self::Fail(this, {
                    string::ctor_0(
                        t_1.p(),
                        c"more explicit type arguments than expected".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
            return;
        }
        if vector_optional_const_Type_ptr::size(term_argument_types) > vector_TypeExpression_ptr::size(term_parameters)
        {
            {
                rt::temp!(t_2, string);
                Self::Fail(this, {
                    string::ctor_0(t_2.p(), c"more arguments than expected".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                });
            }
            return;
        }
        let mut i: usize = 0;
        while i < GenericParameters::size(type_parameters) {
            *unordered_map_string_usize::__Cr_op_index_string_ref_53bd6(
                &raw mut (*this).type_parameter_from_name_,
                &raw const (*(*GenericParameters::op_index_const(type_parameters, i)).name).value,
            ) = i;
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < (*this).num_explicit_ {
            __Cr_optional_15d95::<*const Type>::__Cr_op_assign_T_23e35(
                vector_optional_const_Type_ptr::op_index(&raw mut (*this).inferred_, i),
                &mut __Cr_optional_15d95::<*const Type>::__Cr_new_T_389_124fd(*vector_const_Type_ptr::op_index_const(
                    explicit_type_arguments,
                    i,
                )),
            );
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < vector_optional_const_Type_ptr::size(term_argument_types) {
            if (*vector_optional_const_Type_ptr::op_index_const(term_argument_types, i)).__Cr_to_bool_const_b2e93() {
                rt::ok!(Self::Match(
                    this,
                    *vector_TypeExpression_ptr::op_index_const(term_parameters, i),
                    *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_const_d5249(
                        vector_optional_const_Type_ptr::op_index_const(term_argument_types, i)
                    )
                ));
            }
            if Self::HasFailed(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < GenericParameters::size(type_parameters) {
            if !(*vector_optional_const_Type_ptr::op_index(&raw mut (*this).inferred_, i)).__Cr_to_bool_const_b2e93() {
                {
                    rt::temp!(t_3, string);
                    Self::Fail(this, {
                        string::ctor_0(
                            t_3.p(),
                            c"failed to infer arguments for all type parameters".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    });
                }
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn GetResult(ret: *mut vector_const_Type_ptr, this: *const Self) {
        rt::check!(!Self::HasFailed(this), V8_Fatal, c"!HasFailed()");
        vector_const_Type_ptr::__Cr_ctor_usize_95937(
            ret,
            vector_optional_const_Type_ptr::size(&raw const (*this).inferred_),
        );
        let _result = rt::guard(ret);
        transform_756b(
            vector_optional_const_Type_ptr::begin_const(&raw const (*this).inferred_),
            vector_optional_const_Type_ptr::end_const(&raw const (*this).inferred_),
            vector_const_Type_ptr::begin(ret),
            TypeArgumentInference_GetResult_Lambda { _empty: 0 },
        );
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeArgumentInference_GetResult_Lambda {
    pub _empty: u8,
}

impl TypeArgumentInference_GetResult_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut maybe_type: __Cr_optional_15d95<*const Type>) -> *const Type {
        *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_67575(&raw mut maybe_type)
    }
}

impl TypeArgumentInference {
    pub unsafe fn Match(this: *mut Self, parameter: *mut TypeExpression, argument_type: *const Type) {
        let basic: *mut BasicTypeExpression = BasicTypeExpression::DynamicCast(parameter as *mut AstNode);
        if !basic.is_null() {
            // If the parameter is referring to one of the type parameters, substitute
            if vector_string::empty(&raw const (*basic).namespace_qualification) && !(*basic).is_constexpr {
                let result: __hash_map_iterator<__hash_iterator<*mut __hash_node_5ff8>> =
                    unordered_map_string_usize::__Cr_find_string_ref_afbfb(
                        &raw mut (*this).type_parameter_from_name_,
                        &raw const (*(*basic).name).value,
                    );
                if !__Cr_op_eq_T_T_95895::<string, usize>(
                    result,
                    unordered_map_string_usize::end(&raw mut (*this).type_parameter_from_name_),
                ) {
                    let type_parameter_index = (*result.op_arrow()).second;
                    if type_parameter_index < (*this).num_explicit_ {
                        return;
                    }
                    let maybe_inferred: *mut __Cr_optional_15d95<*const Type> =
                        vector_optional_const_Type_ptr::op_index(&raw mut (*this).inferred_, type_parameter_index);
                    if (*maybe_inferred).__Cr_to_bool_const_b2e93()
                        && *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_67575(maybe_inferred) != argument_type
                    {
                        {
                            rt::temp!(t_1, string);
                            Self::Fail(this, {
                                string::ctor_0(
                                    t_1.p(),
                                    c"found conflicting types for generic parameter".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_1.live()
                            });
                        }
                    } else {
                        __Cr_optional_15d95::<*const Type>::__Cr_op_assign_T_23e35(
                            vector_optional_const_Type_ptr::op_index(&raw mut (*this).inferred_, type_parameter_index),
                            &mut __Cr_optional_15d95::<*const Type>::__Cr_new_T_389_124fd(argument_type),
                        );
                    }
                    return;
                }
            }
            // Try to recurse in case of generic types
            if !vector_TypeExpression_ptr::empty(&raw const (*basic).generic_arguments) {
                rt::ok!(Self::MatchGeneric(this, basic, argument_type));
            }
            // NOTE: We could also check whether ground parameter types match the
            // argument types, but we are only interested in inferring type arguments
            // here
        } else {
            // TODO(gsps): Perform inference on function and union types
        }
    }

    pub unsafe fn MatchGeneric(this: *mut Self, parameter: *mut BasicTypeExpression, argument_type: *const Type) {
        rt::local!(qualified_name, QualifiedName);
        {
            rt::temp!(t_1, vector_string);
            rt::temp!(t_2, string);
            QualifiedName::ctor_vector_string(
                qualified_name,
                {
                    vector_string::__Cr_ctor_vector_string_ref_d842b(
                        t_1.p(),
                        &raw const (*parameter).namespace_qualification,
                    );
                    t_1.live()
                },
                {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*(*parameter).name).value);
                    t_2.live()
                },
            );
        }
        let _qualified_name = rt::guard(qualified_name);
        let generic_type: *mut GenericType = rt::ok!(Declarations::LookupUniqueGenericType(qualified_name));
        let specialized_from: *const MaybeSpecializationKey = Type::GetSpecializedFrom(argument_type);
        if !MaybeSpecializationKey::__Cr_to_bool_const_a5a8d(specialized_from)
            || (*MaybeSpecializationKey::__Cr_op_arrow_const_f305d(specialized_from)).generic != generic_type
        {
            {
                rt::temp!(t_3, string);
                Self::Fail(this, {
                    string::ctor_0(
                        t_3.p(),
                        c"found conflicting generic type constructors".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                });
            }
            return;
        }
        let parameters = &raw mut (*parameter).generic_arguments;
        let argument_types =
            &raw const (*MaybeSpecializationKey::__Cr_op_arrow_const_f305d(specialized_from)).specialized_types;
        if vector_TypeExpression_ptr::size(parameters) != vector_const_Type_ptr::size(argument_types) {
            {
                rt::temp!(t_4, MessageBuilder);
                {
                    MessageBuilder::Throw(MessageBuilder::Position(
                        {
                            Error_i8_array_ref_80::<93>(t_4.p(), c"cannot infer types from generic-struct-typed parameter with incompatible number of arguments".as_ptr() as *const [i8; 93]);
                            t_4.live()
                        },
                        (*parameter).base.base.pos,
                    ));
                    return rt::nothing();
                }
            }
        }
        let mut i: usize = 0;
        while i < vector_TypeExpression_ptr::size(parameters) {
            rt::ok!(Self::Match(
                this,
                *vector_TypeExpression_ptr::op_index(parameters, i),
                *vector_const_Type_ptr::op_index_const(argument_types, i)
            ));
            if Self::HasFailed(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

/// Type argument inference computes a potential instantiation of a generic
/// callable given some concrete argument types. As an example, consider the
/// generic macro
///
///   macro Pick<T: type>(x: T, y: T): T
///
/// along with a given call site, such as
///
///   Pick(1, 2);
///
/// The inference proceeds by matching the term argument types (`constexpr
/// int31`, in case of `1` and `2`) against the formal parameter types (`T` in
/// both cases). During this matching we discover that `T` must equal `constexpr
/// int31`.
///
/// The inference will not perform any comprehensive type checking of its own,
/// but *does* fail if type parameters cannot be soundly instantiated given the
/// call site. For instance, for the following call site
///
///   const aSmi: Smi = ...;
///   Pick(1, aSmi);  // inference fails
///
/// inference would fail, since `constexpr int31` is distinct from `Smi`. To
/// allow for implicit conversions to be tried in a separate step after type
/// argument inference, a number of type arguments may be given explicitly:
///
///   Pick<Smi>(1, aSmi);  // inference succeeds (doing nothing)
///
/// In the above case the inference simply ignores inconsistent constraints on
/// `T`. Similarly, we ignore all constraints arising from formal parameters
/// that are function- or union-typed.
///
/// Finally, note that term parameters are passed as type expressions, since
/// we have no way of expressing a reference to type parameter as a Type. These
/// type expressions are resolved during matching, so TypeArgumentInference
/// should be instantiated in the appropriate scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeArgumentInference {
    pub num_explicit_: usize,
    pub type_parameter_from_name_: unordered_map_string_usize,
    pub inferred_: vector_optional_const_Type_ptr,
    pub failure_reason_: __Cr_optional_695cf<string, __optional_move_base_string_0>,
}

impl rt::Destroy for TypeArgumentInference {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeArgumentInference) { TypeArgumentInference::dtor(this) }
}

impl TypeArgumentInference {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_dtor_32709(&raw mut (*this).failure_reason_);
        vector_optional_const_Type_ptr::__Cr_dtor_29b11(&raw mut (*this).inferred_);
        unordered_map_string_usize::__Cr_dtor_2e4bd(&raw mut (*this).type_parameter_from_name_);
    }

    #[inline]
    pub unsafe fn HasFailed(this: *const Self) -> bool {
        __optional_storage_base_string::__Cr_has_value_const_c7ad7(
            &raw const (*this).failure_reason_.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn GetFailureReason(this: *mut Self) -> *const string {
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_deref_6c06b(
            &raw mut (*this).failure_reason_,
        )
    }

    #[inline]
    pub unsafe fn Fail(this: *mut Self, reason: *mut string) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_assign_optional_string_ref_dc68f(
                &raw mut (*this).failure_reason_,
                {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(
                        t_1.p(),
                        reason,
                    );
                    t_1.live()
                },
            );
        }
    }
}
