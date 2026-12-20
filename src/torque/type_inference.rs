// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/type-inference.cc, src/torque/type-inference.h

use crate::lib::functional::equal_to;
use crate::lib::hash_table::HashIteratorString_12;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalGenericType, OptionalStorageBaseStringBasicString, OptionalStringBasicString, optional};
use crate::lib::string::{HashString, basic_string};
use crate::lib::unordered_map::{UnorderedMapUsizeString, __hash_map_iterator, eq};
use crate::lib::vector::{
    VectorGenericParameter, VectorStringAllocator, VectorTypeExpression, VectorTypePtrAllocator,
    VectorTypePtrOptionalAllocator,
};
use crate::src::base::logging::check;
use crate::src::torque::ast::{AstNode, BasicTypeExpression, TypeExpression};
use crate::src::torque::copies::lib::algorithm::transform_type_ptr_optional_ptr_wrap_iter;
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
    pub inferred: VectorTypePtrOptionalAllocator,
    pub failure_reason: OptionalStringBasicString,
}

impl TypeArgumentInference {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalStringBasicString::destroy(&raw mut (*this).failure_reason);
        VectorTypePtrOptionalAllocator::destroy_3(&raw mut (*this).inferred);
        UnorderedMapUsizeString::destroy_5(&raw mut (*this).type_parameter_from_name);
    }

    #[inline]
    pub unsafe fn has_failed(this: *const Self) -> bool {
        OptionalStorageBaseStringBasicString::has_value_2(&raw const (*this).failure_reason.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn get_failure_reason(this: *mut Self) -> *const basic_string<i8> {
        OptionalStringBasicString::deref_mut(&raw mut (*this).failure_reason)
    }

    #[inline]
    pub unsafe fn fail(this: *mut Self, reason: *mut basic_string<i8>) {
        {
            rt::temp!(t, OptionalStringBasicString);
            OptionalStringBasicString::assign_move_string_basic_string(&raw mut (*this).failure_reason, {
                OptionalStringBasicString::construct_from_v_ref(t.p(), reason);
                t.live()
            });
        }
    }
}

impl rt::Destroy for TypeArgumentInference {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeArgumentInference) { TypeArgumentInference::destroy(this) }
}

impl TypeArgumentInference {
    pub unsafe fn construct(
        this: *mut Self,
        type_parameters: *const VectorGenericParameter,
        explicit_type_arguments: *const VectorTypePtrAllocator,
        term_parameters: *const VectorTypeExpression,
        term_argument_types: *const VectorTypePtrOptionalAllocator,
    ) {
        (*this).num_explicit = VectorTypePtrAllocator::size(explicit_type_arguments);
        UnorderedMapUsizeString::construct_with_n(
            &raw mut (*this).type_parameter_from_name,
            VectorGenericParameter::size(type_parameters),
            rt::zeroed!(HashString),
            rt::zeroed!(equal_to<basic_string<i8>>),
        );
        let _part = rt::part(&raw mut (*this).type_parameter_from_name);
        VectorTypePtrOptionalAllocator::construct_from_usize_2(
            &raw mut (*this).inferred,
            VectorGenericParameter::size(type_parameters),
        );
        let _part_2 = rt::part(&raw mut (*this).inferred);
        (*this).failure_reason = OptionalStringBasicString::new();
        let _part_3 = rt::part(&raw mut (*this).failure_reason);
        if (*this).num_explicit > VectorGenericParameter::size(type_parameters) {
            {
                rt::temp!(t, basic_string<i8>);
                Self::fail(this, {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"more explicit type arguments than expected".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
            return;
        }
        if VectorTypePtrOptionalAllocator::size(term_argument_types) > VectorTypeExpression::size(term_parameters) {
            {
                rt::temp!(t, basic_string<i8>);
                Self::fail(this, {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"more arguments than expected".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
            return;
        }
        let mut i: usize = 0;
        while i < VectorGenericParameter::size(type_parameters) {
            *UnorderedMapUsizeString::index_string(
                &raw mut (*this).type_parameter_from_name,
                &raw const (*(*VectorGenericParameter::index_const(type_parameters, i)).name).value,
            ) = i;
            i += 1;
        }
        let mut i: usize = 0;
        while i < (*this).num_explicit {
            optional::<*const Type>::assign_move(
                VectorTypePtrOptionalAllocator::index(&raw mut (*this).inferred, i),
                &mut optional::<*const Type>::from_v_2(*VectorTypePtrAllocator::index_const(
                    explicit_type_arguments,
                    i,
                )),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < VectorTypePtrOptionalAllocator::size(term_argument_types) {
            if (*VectorTypePtrOptionalAllocator::index_const(term_argument_types, i)).to_bool() {
                rt::ok!(Self::match_(
                    this,
                    *VectorTypeExpression::index_const(term_parameters, i),
                    *optional::<*const Type>::deref(VectorTypePtrOptionalAllocator::index_const(
                        term_argument_types,
                        i
                    ))
                ));
            }
            if Self::has_failed(this) {
                return;
            }
            i += 1;
        }
        let mut i: usize = 0;
        while i < VectorGenericParameter::size(type_parameters) {
            if !(*VectorTypePtrOptionalAllocator::index(&raw mut (*this).inferred, i)).to_bool() {
                {
                    rt::temp!(t, basic_string<i8>);
                    Self::fail(this, {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"failed to infer arguments for all type parameters".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                }
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn get_result(ret: *mut VectorTypePtrAllocator, this: *const Self) {
        check!(!Self::has_failed(this), c"!HasFailed()");
        VectorTypePtrAllocator::construct_from_usize_2(
            ret,
            VectorTypePtrOptionalAllocator::size(&raw const (*this).inferred),
        );
        let _result = rt::guard(ret);
        transform_type_ptr_optional_ptr_wrap_iter(
            VectorTypePtrOptionalAllocator::begin_const(&raw const (*this).inferred),
            VectorTypePtrOptionalAllocator::end_const(&raw const (*this).inferred),
            VectorTypePtrAllocator::begin(ret),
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
            if VectorStringAllocator::empty(&raw const (*basic).namespace_qualification) && !(*basic).is_constexpr {
                let result: __hash_map_iterator<HashIteratorString_12> = UnorderedMapUsizeString::find_string(
                    &raw mut (*this).type_parameter_from_name,
                    &raw const (*(*basic).name).value,
                );
                if !eq::<basic_string<i8>, usize>(
                    result,
                    UnorderedMapUsizeString::end(&raw mut (*this).type_parameter_from_name),
                ) {
                    let type_parameter_index = (*result.arrow()).second;
                    if type_parameter_index < (*this).num_explicit {
                        return;
                    }
                    let maybe_inferred: *mut optional<*const Type> =
                        VectorTypePtrOptionalAllocator::index(&raw mut (*this).inferred, type_parameter_index);
                    if (*maybe_inferred).to_bool()
                        && *optional::<*const Type>::deref_mut(maybe_inferred) != argument_type
                    {
                        {
                            rt::temp!(t, basic_string<i8>);
                            Self::fail(this, {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"found conflicting types for generic parameter".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            });
                        }
                    } else {
                        optional::<*const Type>::assign_move(
                            VectorTypePtrOptionalAllocator::index(&raw mut (*this).inferred, type_parameter_index),
                            &mut optional::<*const Type>::from_v_ref(argument_type),
                        );
                    }
                    return;
                }
            }
            // Try to recurse in case of generic types
            if !VectorTypeExpression::empty(&raw const (*basic).generic_arguments) {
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
        rt::local!(qualified_name, QualifiedName);
        {
            rt::temp!(t, VectorStringAllocator);
            rt::temp!(t_2, basic_string<i8>);
            QualifiedName::construct_with_namespace_qualification(
                qualified_name,
                {
                    VectorStringAllocator::construct_copy_3(t.p(), &raw const (*parameter).namespace_qualification);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_copy(t_2.p(), &raw const (*(*parameter).name).value);
                    t_2.live()
                },
            );
        }
        let _qualified_name = rt::guard(qualified_name);
        let generic_type: *mut GenericType = rt::ok!(Declarations::lookup_unique_generic_type(qualified_name));
        let specialized_from: *const OptionalGenericType = Type::get_specialized_from(argument_type);
        if !OptionalGenericType::to_bool(specialized_from)
            || (*OptionalGenericType::arrow(specialized_from)).generic != generic_type
        {
            {
                rt::temp!(t, basic_string<i8>);
                Self::fail(this, {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"found conflicting generic type constructors".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
            return;
        }
        let parameters = &raw mut (*parameter).generic_arguments;
        let argument_types = &raw const (*OptionalGenericType::arrow(specialized_from)).specialized_types;
        if VectorTypeExpression::size(parameters) != VectorTypePtrAllocator::size(argument_types) {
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
        while i < VectorTypeExpression::size(parameters) {
            rt::ok!(Self::match_(
                this,
                *VectorTypeExpression::index(parameters, i),
                *VectorTypePtrAllocator::index_const(argument_types, i)
            ));
            if Self::has_failed(this) {
                return;
            }
            i += 1;
        }
    }
}
