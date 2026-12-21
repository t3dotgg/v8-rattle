// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/type-inference.cc, src/torque/type-inference.h

use crate::lib::functional::equal_to;
use crate::lib::hash_table::{HashNodeUsizeString, __hash_iterator};
use crate::lib::memory::allocator;
use crate::lib::optional::{
    MaybeSpecializationKey, OptionalStringBasicString, __optional_destruct_base, __optional_storage_base, optional_2,
};
use crate::lib::string::{HashBasicString, string};
use crate::lib::unordered_map::{UnorderedMapUsizeString, __hash_map_iterator, eq};
use crate::lib::vector::{GenericParameters, TypeVector, VectorTypePtr, vector};
use crate::src::base::logging::check;
use crate::src::torque::ast::{BasicTypeExpression, TypeExpression};
use crate::src::torque::copies::lib::algorithm::transform_type_optional;
use crate::src::torque::declarable::{GenericType, QualifiedName};
use crate::src::torque::declarations::Declarations;
use crate::src::torque::types::Type;
use crate::src::torque::utils::{MessageBuilder, error_with_arg};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn destroy(&self) {
        self.failure_reason.destroy();
        self.inferred.destroy_3();
        self.type_parameter_from_name.destroy_3();
    }

    #[inline]
    pub unsafe fn has_failed(&self) -> bool {
        __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&self.failure_reason.base)
    }

    #[inline]
    pub unsafe fn get_failure_reason(&self) -> Ptr<string> { self.failure_reason.deref_mut() }

    #[inline]
    pub unsafe fn fail(&self, reason: Ptr<string>) {
        self.failure_reason.assign_move(Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_3(reason)).0));
    }
}

impl rt::Destroy for TypeArgumentInference {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeArgumentInference) { TypeArgumentInference::destroy(&*this) }
}

impl TypeArgumentInference {
    pub unsafe fn construct(
        &self,
        type_parameters: Ptr<GenericParameters>,
        explicit_type_arguments: Ptr<TypeVector>,
        term_parameters: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
        term_argument_types: Ptr<VectorTypePtr>,
    ) {
        self.m().num_explicit = explicit_type_arguments.size();
        self.type_parameter_from_name.construct_with_n(
            type_parameters.size(),
            rt::zeroed!(HashBasicString),
            rt::zeroed!(equal_to<string>),
        );
        let _part = rt::part(self.type_parameter_from_name.p());
        self.m().inferred = VectorTypePtr::with_n_3(type_parameters.size());
        let _part_2 = rt::part(self.inferred.p());
        self.m().failure_reason = OptionalStringBasicString::new();
        let _part_3 = rt::part(self.failure_reason.p());
        if self.num_explicit > type_parameters.size() {
            self.fail(Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"more explicit type arguments than expected".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ));
            return;
        }
        if term_argument_types.size() > term_parameters.size() {
            self.fail(Ptr::to(
                &mut rt::scoped(string::with_value(c"more arguments than expected".p(), rt::zeroed!(allocator<i8>))).0,
            ));
            return;
        }
        let mut i: usize = 0;
        while i < type_parameters.size() {
            *self.type_parameter_from_name.index_copy_4(type_parameters.index(i).name.value.p()).m() = i;
            i += 1;
        }
        let mut i: usize = 0;
        while i < self.num_explicit {
            self.inferred
                .index_mut(i)
                .assign_move(Ptr::to(&mut optional_2::from_value_2(*explicit_type_arguments.index(i))));
            i += 1;
        }
        let mut i: usize = 0;
        while i < term_argument_types.size() {
            if term_argument_types.index(i).to_bool() {
                rt::ok!(self.match_(*term_parameters.index(i), *(*term_argument_types.index(i)).deref()));
            }
            if self.has_failed() {
                return;
            }
            i += 1;
        }
        let mut i: usize = 0;
        while i < type_parameters.size() {
            if !self.inferred.index_mut(i).to_bool() {
                self.fail(Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"failed to infer arguments for all type parameters".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ));
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn get_result(&self, ret: Ptr<TypeVector>) {
        check!(!self.has_failed(), c"!HasFailed()");
        *ret.m() = TypeVector::with_n_3(self.inferred.size());
        let _result = rt::guard(ret);
        transform_type_optional(
            self.inferred.begin(),
            self.inferred.end(),
            ret.begin_mut(),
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
    pub unsafe fn call(&self, maybe_type: optional_2<Ptr<Type>>) -> Ptr<Type> { *maybe_type.deref_mut() }
}

impl TypeArgumentInference {
    pub unsafe fn match_(&self, parameter: Ptr<TypeExpression>, argument_type: Ptr<Type>) {
        let basic: Ptr<BasicTypeExpression> = BasicTypeExpression::dynamic_cast(parameter.cast());
        if !basic.is_null() {
            // If the parameter is referring to one of the type parameters, substitute
            if basic.namespace_qualification.empty() && !basic.is_constexpr {
                let result: __hash_map_iterator<__hash_iterator<Ptr<HashNodeUsizeString>>> =
                    self.type_parameter_from_name.find_mut_string(basic.name.value.p());
                if !eq(result, self.type_parameter_from_name.end_mut()) {
                    let type_parameter_index = result.arrow().second;
                    if type_parameter_index < self.num_explicit {
                        return;
                    }
                    let maybe_inferred: Ptr<optional_2<Ptr<Type>>> = self.inferred.index_mut(type_parameter_index);
                    if maybe_inferred.to_bool() && *(*maybe_inferred).deref_mut() != argument_type {
                        self.fail(Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"found conflicting types for generic parameter".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ));
                    } else {
                        self.inferred
                            .index_mut(type_parameter_index)
                            .assign_move(Ptr::to(&mut optional_2::from_value_2(argument_type)));
                    }
                    return;
                }
            }
            // Try to recurse in case of generic types
            if !basic.generic_arguments.empty() {
                rt::ok!(self.match_generic(basic, argument_type));
            }
            // NOTE: We could also check whether ground parameter types match the
            // argument types, but we are only interested in inferring type arguments
            // here
        } else {
            // TODO(gsps): Perform inference on function and union types
        }
    }

    pub unsafe fn match_generic(&self, parameter: Ptr<BasicTypeExpression>, argument_type: Ptr<Type>) {
        rt::scoped!(
            QualifiedName,
            qualified_name = QualifiedName::with_namespace_qualification(
                Ptr::to(&mut rt::scoped(vector::new_copy_3(parameter.namespace_qualification.p())).0),
                Ptr::to(&mut rt::scoped(string::new_copy(parameter.name.value.p())).0)
            )
        );
        let generic_type: Ptr<GenericType> = rt::ok!(Declarations::lookup_unique_generic_type(qualified_name.p()));
        let specialized_from: Ptr<MaybeSpecializationKey> = argument_type.get_specialized_from();
        if !specialized_from.to_bool() || specialized_from.arrow().generic != generic_type {
            self.fail(Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"found conflicting generic type constructors".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ));
            return;
        }
        let parameters = parameter.generic_arguments.p();
        let argument_types = specialized_from.arrow().specialized_types.p();
        if parameters.size() != argument_types.size() {
            {
                rt::temp!(t, MessageBuilder);
                {
                    ({
                    error_with_arg::<Ptr<[i8; 93]>, [i8; 93]>(t.p(), Ptr::new(rt::literal(b"cannot infer types from generic-struct-typed parameter with incompatible number of arguments\0")));
                    t.live()
                }).position(parameter.pos).throw();
                    return rt::nothing();
                }
            }
        }
        let mut i: usize = 0;
        while i < parameters.size() {
            rt::ok!(self.match_(*parameters.index_mut(i), *argument_types.index(i)));
            if self.has_failed() {
                return;
            }
            i += 1;
        }
    }
}
