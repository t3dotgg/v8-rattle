// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/type-inference.cc, src/torque/type-inference.h

use crate::lib::functional::equal_to;
use crate::lib::hash_table::{HashNodeUsizeString, __hash_iterator};
use crate::lib::memory::allocator;
use crate::lib::optional::{
    MaybeSpecializationKey, OptionalStringBasicString, __optional_destruct_base, __optional_storage_base, optional,
};
use crate::lib::string::{HashBasicString, string};
use crate::lib::unordered_map::{UnorderedMapUsizeString, __hash_map_iterator, eq};
use crate::lib::vector::{GenericParameters, TypeVector, VectorTypePtr, vector};
use crate::src::base::logging::check;
use crate::src::torque::ast::{AstNode, BasicTypeExpression, TypeExpression};
use crate::src::torque::copies::lib::algorithm::transform_type_optional;
use crate::src::torque::declarable::{GenericType, QualifiedName};
use crate::src::torque::declarations::Declarations;
use crate::src::torque::types::Type;
use crate::src::torque::utils::{MessageBuilder, error};

/// Type argument inference computes a potential instantiation of a generic
/// callable given some concrete argument types. As an example, consider the
/// generic macro
///
///   macro Pick<T: type>(x: T, y: T): T
///
/// along with a given call site, such as
///
///   pick(1, 2);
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
///   pick(1, aSmi);  // inference fails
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
    pub num_explicit: usize,
    pub type_parameter_from_name: UnorderedMapUsizeString,
    pub inferred: VectorTypePtr,
    pub failure_reason: OptionalStringBasicString,
}

impl TypeArgumentInference {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalStringBasicString::destroy(&raw mut (*this).failure_reason);
        VectorTypePtr::destroy_3(&raw mut (*this).inferred);
        UnorderedMapUsizeString::destroy_7(&raw mut (*this).type_parameter_from_name);
    }

    #[inline]
    pub unsafe fn has_failed(this: *const Self) -> bool {
        __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
            &raw const (*this).failure_reason.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn get_failure_reason(this: *mut Self) -> *const string {
        OptionalStringBasicString::deref_mut(&raw mut (*this).failure_reason)
    }

    #[inline]
    pub unsafe fn fail(this: *mut Self, reason: *mut string) {
        OptionalStringBasicString::assign_move_string_basic_string(
            &raw mut (*this).failure_reason,
            &mut rt::scoped(OptionalStringBasicString::from_v_ref(reason)).0,
        );
    }
}

impl rt::Destroy for TypeArgumentInference {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeArgumentInference) { TypeArgumentInference::destroy(this) }
}

impl TypeArgumentInference {
    pub unsafe fn construct(
        this: *mut Self,
        type_parameters: *const GenericParameters,
        explicit_type_arguments: *const TypeVector,
        term_parameters: *const vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
        term_argument_types: *const VectorTypePtr,
    ) {
        (*this).num_explicit = TypeVector::size(explicit_type_arguments);
        UnorderedMapUsizeString::construct_with_n(
            &raw mut (*this).type_parameter_from_name,
            GenericParameters::size(type_parameters),
            rt::zeroed!(HashBasicString),
            rt::zeroed!(equal_to<string>),
        );
        let _part = rt::part(&raw mut (*this).type_parameter_from_name);
        (*this).inferred = VectorTypePtr::with_n_type_optional(GenericParameters::size(type_parameters));
        let _part_2 = rt::part(&raw mut (*this).inferred);
        (*this).failure_reason = OptionalStringBasicString::new();
        let _part_3 = rt::part(&raw mut (*this).failure_reason);
        if (*this).num_explicit > GenericParameters::size(type_parameters) {
            Self::fail(
                this,
                &mut rt::scoped(string::with_s(
                    c"more explicit type arguments than expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        if VectorTypePtr::size(term_argument_types)
            > vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::size(term_parameters)
        {
            Self::fail(
                this,
                &mut rt::scoped(string::with_s(c"more arguments than expected".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        let mut i: usize = 0;
        while i < GenericParameters::size(type_parameters) {
            *UnorderedMapUsizeString::index_copy_3(
                &raw mut (*this).type_parameter_from_name,
                &raw const (*(*GenericParameters::index(type_parameters, i)).name).value,
            ) = i;
            i += 1;
        }
        let mut i: usize = 0;
        while i < (*this).num_explicit {
            optional::<*const Type>::assign_move(
                VectorTypePtr::index_mut(&raw mut (*this).inferred, i),
                &mut optional::<*const Type>::from_v_2(*TypeVector::index(explicit_type_arguments, i)),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < VectorTypePtr::size(term_argument_types) {
            if (*VectorTypePtr::index(term_argument_types, i)).to_bool() {
                rt::ok!(Self::match_(
                    this,
                    *vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::index(term_parameters, i),
                    *optional::<*const Type>::deref(VectorTypePtr::index(term_argument_types, i))
                ));
            }
            if Self::has_failed(this) {
                return;
            }
            i += 1;
        }
        let mut i: usize = 0;
        while i < GenericParameters::size(type_parameters) {
            if !(*VectorTypePtr::index_mut(&raw mut (*this).inferred, i)).to_bool() {
                Self::fail(
                    this,
                    &mut rt::scoped(string::with_s(
                        c"failed to infer arguments for all type parameters".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn get_result(ret: *mut TypeVector, this: *const Self) {
        check!(!Self::has_failed(this), c"!HasFailed()");
        *ret = TypeVector::with_n_type(VectorTypePtr::size(&raw const (*this).inferred));
        let _result = rt::guard(ret);
        transform_type_optional(
            VectorTypePtr::begin(&raw const (*this).inferred),
            VectorTypePtr::end(&raw const (*this).inferred),
            TypeVector::begin_mut(ret),
            GetResultClosure { _empty: 0 },
        );
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetResultClosure {
    pub _empty: u8,
}

impl GetResultClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut maybe_type: optional<*const Type>) -> *const Type {
        *optional::<*const Type>::deref_mut(&raw mut maybe_type)
    }
}

impl TypeArgumentInference {
    pub unsafe fn match_(this: *mut Self, parameter: *mut TypeExpression, argument_type: *const Type) {
        let basic: *mut BasicTypeExpression = BasicTypeExpression::dynamic_cast(parameter as *mut AstNode);
        if !basic.is_null() {
            // If the parameter is referring to one of the type parameters, substitute
            if vector::<string, allocator<string>>::empty(&raw const (*basic).namespace_qualification)
                && !(*basic).is_constexpr
            {
                let result: __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeString>> =
                    UnorderedMapUsizeString::find_mut_string(
                        &raw mut (*this).type_parameter_from_name,
                        &raw const (*(*basic).name).value,
                    );
                if !eq::<string, usize>(
                    result,
                    UnorderedMapUsizeString::end_mut(&raw mut (*this).type_parameter_from_name),
                ) {
                    let type_parameter_index = (*result.arrow()).second;
                    if type_parameter_index < (*this).num_explicit {
                        return;
                    }
                    let maybe_inferred: *mut optional<*const Type> =
                        VectorTypePtr::index_mut(&raw mut (*this).inferred, type_parameter_index);
                    if (*maybe_inferred).to_bool()
                        && *optional::<*const Type>::deref_mut(maybe_inferred) != argument_type
                    {
                        Self::fail(
                            this,
                            &mut rt::scoped(string::with_s(
                                c"found conflicting types for generic parameter".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        );
                    } else {
                        optional::<*const Type>::assign_move(
                            VectorTypePtr::index_mut(&raw mut (*this).inferred, type_parameter_index),
                            &mut optional::<*const Type>::from_v_ref(argument_type),
                        );
                    }
                    return;
                }
            }
            // Try to recurse in case of generic types
            if !vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::empty(
                &raw const (*basic).generic_arguments,
            ) {
                rt::ok!(Self::match_generic(this, basic, argument_type));
            }
            // NOTE: We could also check whether ground parameter types match the
            // argument types, but we are only interested in inferring type arguments
            // here
        } else {
            // TODO(gsps): Perform inference on function and union types
        }
    }

    pub unsafe fn match_generic(this: *mut Self, parameter: *mut BasicTypeExpression, argument_type: *const Type) {
        rt::scoped!(
            QualifiedName,
            qualified_name = QualifiedName::with_namespace_qualification(
                &mut rt::scoped(vector::<string, allocator<string>>::new_copy_3(
                    &raw const (*parameter).namespace_qualification
                ))
                .0,
                &mut rt::scoped(string::new_copy(&raw const (*(*parameter).name).value)).0
            )
        );
        let generic_type: *mut GenericType =
            rt::ok!(Declarations::lookup_unique_generic_type(&raw const qualified_name));
        let specialized_from: *const MaybeSpecializationKey = Type::get_specialized_from(argument_type);
        if !MaybeSpecializationKey::to_bool(specialized_from)
            || (*MaybeSpecializationKey::arrow(specialized_from)).generic != generic_type
        {
            Self::fail(
                this,
                &mut rt::scoped(string::with_s(
                    c"found conflicting generic type constructors".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        let parameters = &raw mut (*parameter).generic_arguments;
        let argument_types = &raw const (*MaybeSpecializationKey::arrow(specialized_from)).specialized_types;
        if vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::size(parameters)
            != TypeVector::size(argument_types)
        {
            {
                rt::temp!(t, MessageBuilder);
                {
                    MessageBuilder::throw(MessageBuilder::position(
                        {
                            error::<*const [i8; 93], *const [i8; 93]>(t.p(), rt::literal(b"cannot infer types from generic-struct-typed parameter with incompatible number of arguments\0"));
                            t.live()
                        },
                        (*parameter).base.base.pos,
                    ));
                    return rt::nothing();
                }
            }
        }
        let mut i: usize = 0;
        while i < vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::size(parameters) {
            rt::ok!(Self::match_(
                this,
                *vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::index_mut(parameters, i),
                *TypeVector::index(argument_types, i)
            ));
            if Self::has_failed(this) {
                return;
            }
            i += 1;
        }
    }
}
