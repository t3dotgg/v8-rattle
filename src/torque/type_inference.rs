// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/type-inference.cc, src/torque/type-inference.h

use crate::lib::__functional::operations::equal_to_string;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::optional::{__optional_storage_base_string, optional_string};
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{hash_string, string};
use crate::lib::unordered_map::unordered_map_string_usize;
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::ast::{AstNode, BasicTypeExpression, TypeExpression};
use crate::src::torque::copies::lib::__algorithm::transform::transform_756b;
use crate::src::torque::copies::lib::__optional::optional::{MaybeSpecializationKey, optional_const_Type_ptr};
use crate::src::torque::copies::lib::__vector::vector::{
    GenericParameters, vector_TypeExpression_ptr, vector_const_Type_ptr, vector_optional_const_Type_ptr,
};
use crate::src::torque::copies::lib::unordered_map::op_eq___hash_map_iterator_8d45_ref;
use crate::src::torque::declarable::QualifiedName;
use crate::src::torque::declarations::Declarations;
use crate::src::torque::types::Type;
use crate::src::torque::utils::{MessageBuilder, torque_Error_i8_array_ref_i8_array_ref_80_6b86e};

impl TypeArgumentInference {
    pub unsafe fn ctor(
        this: *mut Self,
        type_parameters: *const GenericParameters,
        explicit_type_arguments: *const vector_const_Type_ptr,
        term_parameters: *const vector_TypeExpression_ptr,
        term_argument_types: *const vector_optional_const_Type_ptr,
    ) {
        (*this).num_explicit_ = vector_const_Type_ptr::size(explicit_type_arguments);
        unordered_map_string_usize::ctor(
            &raw mut (*this).type_parameter_from_name_,
            GenericParameters::size(type_parameters),
            rt::zeroed!(hash_string),
            rt::zeroed!(equal_to_string),
        );
        let _part = rt::part(&raw mut (*this).type_parameter_from_name_);
        vector_optional_const_Type_ptr::ctor(&raw mut (*this).inferred_, GenericParameters::size(type_parameters));
        let _part_2 = rt::part(&raw mut (*this).inferred_);
        (*this).failure_reason_ = optional_string::__Cr_new_590fe();
        let _part_3 = rt::part(&raw mut (*this).failure_reason_);
        if (*this).num_explicit_ > GenericParameters::size(type_parameters) {
            {
                rt::temp!(t_1, string);
                Self::Fail(this, {
                    string::ctor_0(
                        t_1.p(),
                        c"more explicit type arguments than expected".as_ptr(),
                        rt::zeroed!(allocator_i8),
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
                    string::ctor_0(t_2.p(), c"more arguments than expected".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                });
            }
            return;
        }
        let mut i: usize = 0;
        while i < GenericParameters::size(type_parameters) {
            *unordered_map_string_usize::op_index(
                &raw mut (*this).type_parameter_from_name_,
                &raw const (*(*GenericParameters::op_index(type_parameters, i)).name).value,
            ) = i;
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < (*this).num_explicit_ {
            optional_const_Type_ptr::op_assign(
                vector_optional_const_Type_ptr::op_index(&raw mut (*this).inferred_, i),
                &mut optional_const_Type_ptr::__Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_62f6c(
                    *vector_const_Type_ptr::op_index_const(explicit_type_arguments, i),
                ),
            );
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < vector_optional_const_Type_ptr::size(term_argument_types) {
            if (*vector_optional_const_Type_ptr::op_index_const(term_argument_types, i)).to_bool() {
                rt::ok!(Self::Match(
                    this,
                    *vector_TypeExpression_ptr::op_index_const(term_parameters, i),
                    *optional_const_Type_ptr::op_deref_const(vector_optional_const_Type_ptr::op_index_const(
                        term_argument_types,
                        i
                    ))
                ));
            }
            if Self::HasFailed(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < GenericParameters::size(type_parameters) {
            if !(*vector_optional_const_Type_ptr::op_index(&raw mut (*this).inferred_, i)).to_bool() {
                {
                    rt::temp!(t_3, string);
                    Self::Fail(this, {
                        string::ctor_0(
                            t_3.p(),
                            c"failed to infer arguments for all type parameters".as_ptr(),
                            rt::zeroed!(allocator_i8),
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
        vector_const_Type_ptr::ctor(ret, vector_optional_const_Type_ptr::size(&raw const (*this).inferred_));
        let _result = rt::guard(ret);
        transform_756b(
            vector_optional_const_Type_ptr::begin(&raw const (*this).inferred_),
            vector_optional_const_Type_ptr::end_const(&raw const (*this).inferred_),
            vector_const_Type_ptr::begin(ret),
            TypeArgumentInference_GetResult_Lambda { _empty: 0 },
        );
        _result.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeArgumentInference_GetResult_Lambda {
    pub _empty: u8,
}

impl TypeArgumentInference_GetResult_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut maybe_type: optional_const_Type_ptr) -> *const Type {
        *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut maybe_type)
    }
}

impl TypeArgumentInference {
    pub unsafe fn Match(this: *mut Self, parameter: *mut TypeExpression, argument_type: *const Type) {
        let basic = BasicTypeExpression::DynamicCast(parameter as *mut AstNode);
        if !basic.is_null() {
            // If the parameter is referring to one of the type parameters, substitute
            if vector_string::__Cr_empty_const_5d452(&raw const (*basic).namespace_qualification)
                && !(*basic).is_constexpr
            {
                let result = unordered_map_string_usize::__Cr_find_string_ref_c82a7(
                    &raw mut (*this).type_parameter_from_name_,
                    &raw const (*(*basic).name).value,
                );
                if !op_eq___hash_map_iterator_8d45_ref(
                    result,
                    unordered_map_string_usize::__Cr_end_dab40(&raw mut (*this).type_parameter_from_name_),
                ) {
                    let type_parameter_index = (*result.__Cr_op_arrow_const_7619c()).second;
                    if type_parameter_index < (*this).num_explicit_ {
                        return;
                    }
                    let maybe_inferred: *mut optional_const_Type_ptr =
                        vector_optional_const_Type_ptr::op_index(&raw mut (*this).inferred_, type_parameter_index);
                    if (*maybe_inferred).to_bool()
                        && *optional_const_Type_ptr::__Cr_op_deref_e21cc(maybe_inferred) != argument_type
                    {
                        {
                            rt::temp!(t_1, string);
                            Self::Fail(this, {
                                string::ctor_0(
                                    t_1.p(),
                                    c"found conflicting types for generic parameter".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_1.live()
                            });
                        }
                    } else {
                        optional_const_Type_ptr::op_assign(
                            vector_optional_const_Type_ptr::op_index(&raw mut (*this).inferred_, type_parameter_index),
                            &mut optional_const_Type_ptr::__Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_13103(argument_type),
                        );
                    }
                    return;
                }
            }
            // Try to recurse in case of generic types
            if !vector_TypeExpression_ptr::empty(&raw const (*basic).generic_arguments) {
                rt::ok!(Self::MatchGeneric(this, basic, argument_type));
            }
        }
    }

    pub unsafe fn MatchGeneric(this: *mut Self, parameter: *mut BasicTypeExpression, argument_type: *const Type) {
        let mut qualified_name = rt::room!(QualifiedName);
        {
            rt::temp!(t_1, vector_string);
            rt::temp!(t_2, string);
            QualifiedName::ctor_vector_string(
                &raw mut qualified_name,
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
        let _qualified_name = rt::guard(&raw mut qualified_name);
        let generic_type = rt::ok!(Declarations::LookupUniqueGenericType(&raw const qualified_name));
        let specialized_from: *const MaybeSpecializationKey = Type::GetSpecializedFrom(argument_type);
        if !MaybeSpecializationKey::to_bool(specialized_from)
            || (*MaybeSpecializationKey::op_arrow_const(specialized_from)).generic != generic_type
        {
            {
                rt::temp!(t_3, string);
                Self::Fail(this, {
                    string::ctor_0(
                        t_3.p(),
                        c"found conflicting generic type constructors".as_ptr(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_3.live()
                });
            }
            return;
        }
        let parameters: *mut vector_TypeExpression_ptr = &raw mut (*parameter).generic_arguments;
        let argument_types: *const vector_const_Type_ptr =
            &raw const (*MaybeSpecializationKey::op_arrow_const(specialized_from)).specialized_types;
        if vector_TypeExpression_ptr::size(parameters) != vector_const_Type_ptr::size(argument_types) {
            {
                rt::temp!(t_4, MessageBuilder);
                {
                    MessageBuilder::Throw(MessageBuilder::Position(
                        {
                            torque_Error_i8_array_ref_i8_array_ref_80_6b86e(t_4.p(), c"cannot infer types from generic-struct-typed parameter with incompatible number of arguments".as_ptr() as *const [i8; 93]);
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

// Type argument inference computes a potential instantiation of a generic
// callable given some concrete argument types. As an example, consider the
// generic macro
//
//   macro Pick<T: type>(x: T, y: T): T
//
// along with a given call site, such as
//
//   Pick(1, 2);
//
// The inference proceeds by matching the term argument types (`constexpr
// int31`, in case of `1` and `2`) against the formal parameter types (`T` in
// both cases). During this matching we discover that `T` must equal `constexpr
// int31`.
//
// The inference will not perform any comprehensive type checking of its own,
// but *does* fail if type parameters cannot be soundly instantiated given the
// call site. For instance, for the following call site
//
//   const aSmi: Smi = ...;
//   Pick(1, aSmi);  // inference fails
//
// inference would fail, since `constexpr int31` is distinct from `Smi`. To
// allow for implicit conversions to be tried in a separate step after type
// argument inference, a number of type arguments may be given explicitly:
//
//   Pick<Smi>(1, aSmi);  // inference succeeds (doing nothing)
//
// In the above case the inference simply ignores inconsistent constraints on
// `T`. Similarly, we ignore all constraints arising from formal parameters
// that are function- or union-typed.
//
// Finally, note that term parameters are passed as type expressions, since
// we have no way of expressing a reference to type parameter as a Type. These
// type expressions are resolved during matching, so TypeArgumentInference
// should be instantiated in the appropriate scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeArgumentInference {
    pub num_explicit_: usize,
    pub type_parameter_from_name_: unordered_map_string_usize,
    pub inferred_: vector_optional_const_Type_ptr,
    pub failure_reason_: optional_string,
}

impl rt::Destroy for TypeArgumentInference {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeArgumentInference) { TypeArgumentInference::dtor(this) }
}

impl TypeArgumentInference {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_string::dtor(&raw mut (*this).failure_reason_);
        vector_optional_const_Type_ptr::dtor(&raw mut (*this).inferred_);
        unordered_map_string_usize::__Cr_dtor_8f1c1(&raw mut (*this).type_parameter_from_name_);
    }

    #[inline]
    pub unsafe fn HasFailed(this: *const Self) -> bool {
        __optional_storage_base_string::__Cr_has_value_const_f8dab(
            &raw const (*this).failure_reason_.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn GetFailureReason(this: *mut Self) -> *const string {
        optional_string::__Cr_op_deref_83742(&raw mut (*this).failure_reason_)
    }

    #[inline]
    pub unsafe fn Fail(this: *mut Self, reason: *mut string) {
        {
            rt::temp!(t_1, optional_string);
            optional_string::__Cr_op_assign_optional_string_ref_dc68f(&raw mut (*this).failure_reason_, {
                optional_string::__Cr_ctor_string_ref_0_string_ref_389_cfa48(t_1.p(), reason);
                t_1.live()
            })
        };
    }
}
