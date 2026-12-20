// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/declarable.cc, src/torque/declarable.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_string;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__vector::vector::vector_string;
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, op_eq_i8_char_traits_i8_allocator_i8, string,
};
use crate::lib::string_view::string_view;
use crate::src::torque::ast::{
    AstNode, CallableDeclaration, Expression, GenericCallableDeclaration, GenericParameter, GenericTypeDeclaration,
    Identifier, Statement, TorqueBuiltinDeclaration, TorqueMacroDeclaration, TypeDeclaration,
};
use crate::src::torque::copies::lib::__optional::optional::{
    MaybeSpecializationKey, optional_Callable_ptr, optional_Statement_ptr, optional_TypeDeclaration_ptr,
    optional_TypeExpression_ptr, optional_VisitResult, optional_const_Type_ptr, optional_vector_TypeConstraint,
};
use crate::src::torque::copies::lib::__vector::vector::{
    GenericParameters, LabelDeclarationVector, vector_Declarable_ptr, vector_Identifier_ptr, vector_TypeConstraint,
    vector_TypeExpression_ptr, vector_const_Type_ptr, vector_optional_const_Type_ptr,
};
use crate::src::torque::copies::lib::unordered_map::{
    op_eq___hash_map_const_iterator_d2b3_ref, op_eq___hash_map_const_iterator_f381_ref, unordered_map_2366,
    unordered_map_3528, unordered_map_string_vector_Declarable_ptr,
};
use crate::src::torque::copies::src::base::contextual::{
    ContextualVariable_CurrentScope_Scope_ptr, ContextualVariable_CurrentScope_Scope_ptr_Scope,
    ContextualVariable_e4cb, ContextualVariable_e4cb_Scope,
};
use crate::src::torque::copies::src::base::flags::{Flags_Flag_i32, op_and};
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::type_inference::TypeArgumentInference;
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::types::{
    AggregateType, Signature, TopType, Type, TypeBase, Type_vtable, VisitResult, op_shl_ParameterTypes_ref,
    op_shl_vector_const_Type_ptr_ref,
};
use crate::src::torque::utils::{
    Error_string_ref, MessageBuilder, PrintCommaSeparatedList_Lambda_GenericParameters, ReportError_string,
    ToString_i8_array_ref_e513, kTestNamespaceName, torque_ReportError_i8_array_ref_i8_array_ref_95_8d569,
    torque_ReportError_i8_array_ref_i8_array_ref_95_b411e,
    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_60128,
};

impl QualifiedName {
    pub unsafe fn Parse(ret: *mut Self, mut qualified_name: string_view) {
        let mut qualifications = vector_string::__Cr_new_47bef();
        let _qualifications = rt::guard(&raw mut qualifications);
        loop {
            let namespace_delimiter_index: usize = qualified_name.__Cr_find_i8_ptr_usize_const_b9ed5(c"::".as_ptr(), 0);
            if namespace_delimiter_index == usize::MAX {
                break;
            }
            vector_string::__Cr_emplace_back_string_view_string_view_ref_1084_11d7d(
                &raw mut qualifications,
                &mut qualified_name.__Cr_substr_usize_usize_const_e5c3a(0, namespace_delimiter_index),
            );
            qualified_name = qualified_name
                .__Cr_substr_usize_usize_const_e5c3a(namespace_delimiter_index.wrapping_add(2), usize::MAX);
        }
        {
            rt::temp!(t_2, vector_string);
            rt::temp!(t_1, string);
            Self::ctor_vector_string(
                ret,
                {
                    *t_2.p() = vector_string::__Cr_new_vector_string_ref_06d32(&raw mut qualifications);
                    t_2.live()
                },
                {
                    string::ctor_string_view_0(t_1.p(), qualified_name, rt::zeroed!(allocator_i8));
                    t_1.live()
                },
            );
        }
    }
}

pub unsafe fn op_shl_QualifiedName_ref(os: *mut ostream, name: *const QualifiedName) -> *mut ostream {
    for qualifier in rt::each(
        vector_string::__Cr_begin_const_b3197(&raw const (*name).namespace_qualification).__i_,
        vector_string::__Cr_end_const_54b6e(&raw const (*name).namespace_qualification).__i_,
    ) {
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(os, qualifier), c"::".as_ptr());
    }
    op_shl_i8_char_traits_i8_allocator_i8(os, &raw const (*name).name)
}

pub unsafe fn op_shl_Callable_ref(os: *mut ostream, m: *const Callable) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(os, c"callable ".as_ptr()),
            Callable::ReadableName(m),
        ),
        c"(".as_ptr(),
    );
    if (*Callable::signature(m)).implicit_count != 0 {
        op_shl_char_traits_i8_i8_ptr(os, c"implicit ".as_ptr());
        let mut implicit_parameter_types = rt::room!(vector_const_Type_ptr);
        vector_const_Type_ptr::ctor___wrap_iter_const_Type_ptr_ptr_0(
            &raw mut implicit_parameter_types,
            vector_const_Type_ptr::begin_const(&raw const (*Callable::signature(m)).parameter_types.types),
            vector_const_Type_ptr::begin_const(&raw const (*Callable::signature(m)).parameter_types.types)
                .op_add((*Callable::signature(m)).implicit_count as isize),
        );
        let _implicit_parameter_types = rt::guard(&raw mut implicit_parameter_types);
        op_shl_char_traits_i8_i8_ptr(
            rt::ok!(op_shl_vector_const_Type_ptr_ref(os, &raw const implicit_parameter_types)),
            c")(".as_ptr(),
        );
        let mut explicit_parameter_types = rt::room!(vector_const_Type_ptr);
        vector_const_Type_ptr::ctor___wrap_iter_const_Type_ptr_ptr_0(
            &raw mut explicit_parameter_types,
            vector_const_Type_ptr::begin_const(&raw const (*Callable::signature(m)).parameter_types.types)
                .op_add((*Callable::signature(m)).implicit_count as isize),
            vector_const_Type_ptr::end_const(&raw const (*Callable::signature(m)).parameter_types.types),
        );
        let _explicit_parameter_types = rt::guard(&raw mut explicit_parameter_types);
        rt::ok!(op_shl_vector_const_Type_ptr_ref(os, &raw const explicit_parameter_types));
    } else {
        rt::ok!(op_shl_ParameterTypes_ref(os, &raw const (*Callable::signature(m)).parameter_types));
    }
    rt::ok!(crate::src::torque::types::op_shl(
        op_shl_char_traits_i8_i8_ptr(os, c"): ".as_ptr()),
        (*Callable::signature(m)).return_type
    ));
    os
}

pub unsafe fn op_shl(os: *mut ostream, b: *const Builtin) -> *mut ostream {
    op_shl_ParameterTypes_ref(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                crate::src::torque::types::op_shl(
                    op_shl_char_traits_i8_i8_ptr(os, c"builtin ".as_ptr()),
                    (*Callable::signature(b as *const Callable)).return_type,
                ),
                c" ".as_ptr(),
            ),
            Callable::ReadableName(b as *const Callable),
        ),
        &raw const (*Callable::signature(b as *const Callable)).parameter_types,
    );
    os
}

pub unsafe fn op_shl_RuntimeFunction_ref(os: *mut ostream, b: *const RuntimeFunction) -> *mut ostream {
    op_shl_ParameterTypes_ref(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                crate::src::torque::types::op_shl(
                    op_shl_char_traits_i8_i8_ptr(os, c"runtime function ".as_ptr()),
                    (*Callable::signature(b as *const Callable)).return_type,
                ),
                c" ".as_ptr(),
            ),
            Callable::ReadableName(b as *const Callable),
        ),
        &raw const (*Callable::signature(b as *const Callable)).parameter_types,
    );
    os
}

pub unsafe fn op_shl_GenericCallable_ref(os: *mut ostream, g: *const GenericCallable) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(os, c"generic ".as_ptr()),
            GenericDeclarable_Callable_ptr_6e9c::name(g as *const GenericDeclarable_Callable_ptr_6e9c),
        ),
        c"<".as_ptr(),
    );
    PrintCommaSeparatedList_Lambda_GenericParameters(
        os,
        GenericDeclarable_Callable_ptr_6e9c::generic_parameters(g as *const GenericDeclarable_Callable_ptr_6e9c),
        &mut op_shl_Lambda { _empty: 0 },
    );
    op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct op_shl_Lambda {
    pub _empty: u8,
}

impl op_shl_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, identifier: *const GenericParameter) {
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*(*identifier).name).value);
    }
}

impl SpecializationRequester {
    pub unsafe fn ctor_SourcePosition(this: *mut Self, position: SourcePosition, mut s: *mut Scope, name: *mut string) {
        (*this).position = position;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, name);
        // Skip scopes that are not related to template specializations, they might be
        // stack-allocated and not live for long enough.
        while !s.is_null() && Self::IsNone(Scope::GetSpecializationRequester(s)) {
            s = Declarable::ParentScope(s as *const Declarable);
        }
        (*this).scope = s;
    }
}

impl Scope {
    pub unsafe fn Lookup(ret: *mut vector_Declarable_ptr, this: *mut Self, name: *const QualifiedName) {
        if !vector_string::__Cr_empty_const_5d452(&raw const (*name).namespace_qualification)
            && string::empty(vector_string::__Cr_op_index_usize_const_2ca33(
                &raw const (*name).namespace_qualification,
                0,
            ))
        {
            {
                rt::temp!(t_1, QualifiedName);
                rt::ok!(Self::Lookup(ret, GlobalContext::GetDefaultNamespace() as *mut Self, {
                    QualifiedName::DropFirstNamespaceQualification(t_1.p(), name);
                    t_1.live()
                }));
            }
            return;
        }
        *ret = vector_Declarable_ptr::new();
        let _result = rt::guard(ret);
        if !Declarable::ParentScope(this as *const Declarable).is_null() {
            {
                rt::temp!(t_2, vector_Declarable_ptr);
                vector_Declarable_ptr::op_assign(ret, {
                    rt::ok!(Self::Lookup(t_2.p(), Declarable::ParentScope(this as *const Declarable), name));
                    t_2.live()
                })
            };
        }
        {
            let mut range_1 = rt::room!(vector_Declarable_ptr);
            rt::ok!(Self::LookupShallow(&raw mut range_1, this, name));
            let ___range2 = rt::guard(&raw mut range_1);
            for declarable in rt::values(
                vector_Declarable_ptr::begin(&raw mut range_1).__i_,
                vector_Declarable_ptr::end(&raw mut range_1).__i_,
            ) {
                vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_363cc(ret, &raw const declarable);
            }
        }
        _result.forget();
    }
}

impl TypeConstraint {
    pub unsafe fn IsViolated(ret: *mut optional_string, this: *const Self, type_: *const Type) {
        if (*this).upper_bound.to_bool()
            && !((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(
                type_,
                *optional_const_Type_ptr::op_deref_const(&raw const (*this).upper_bound),
            )
        {
            if TypeBase::IsTopType(type_ as *const TypeBase) {
                {
                    rt::temp!(t_1, string);
                    optional_string::ctor_const_string_0(ret, {
                        TopType::reason(t_1.p(), TopType::cast(type_ as *const TypeBase));
                        t_1.live()
                    });
                }
                return;
            } else {
                {
                    rt::temp!(t_2, string);
                    optional_string::__Cr_ctor_string_0_string_ref_389_3ce25(ret, {
                        rt::ok!(ToString_i8_array_ref_e513(
                            t_2.p(),
                            c"expected ".as_ptr() as *const [i8; 10],
                            type_,
                            c" to be a subtype of ".as_ptr() as *const [i8; 21],
                            *optional_const_Type_ptr::op_deref_const(&raw const (*this).upper_bound)
                        ));
                        t_2.live()
                    });
                }
                return;
            }
        }
        *ret = optional_string::__Cr_new_nullopt_t_8e6df(nullopt);
    }
}

pub unsafe fn FindConstraintViolation(
    ret: *mut optional_string,
    types: *const vector_const_Type_ptr,
    constraints: *const vector_TypeConstraint,
) {
    let mut i: usize = 0;
    while i < vector_const_Type_ptr::size(types) {
        {
            let mut violation = rt::room!(optional_string);
            rt::ok!(TypeConstraint::IsViolated(
                &raw mut violation,
                vector_TypeConstraint::op_index(constraints, i),
                *vector_const_Type_ptr::op_index_const(types, i)
            ));
            let _violation = rt::guard(&raw mut violation);
            if optional_string::__Cr_to_bool_const_cd2ea(&raw const violation) {
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_1, string);
                    optional_string::__Cr_ctor_string_0_string_ref_389_3ce25(ret, {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_1.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8(
                                    t_2.p(),
                                    c"Could not instantiate generic, ".as_ptr(),
                                    optional_string::__Cr_op_deref_83742(&raw mut violation),
                                );
                                t_2.live()
                            },
                            c".".as_ptr(),
                        );
                        t_1.live()
                    });
                }
                return;
            }
        }
        i = i.wrapping_add(1);
    }
    *ret = optional_string::__Cr_new_nullopt_t_8e6df(nullopt);
}

pub unsafe fn ComputeConstraints(
    ret: *mut vector_TypeConstraint,
    scope: *mut Scope,
    parameters: *const GenericParameters,
) {
    let mut scope_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
    ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Scope_ptr_ref(&raw mut scope_scope, scope);
    let _scope_scope = rt::guard(&raw mut scope_scope);
    *ret = vector_TypeConstraint::new();
    let _result = rt::guard(ret);
    for parameter in rt::each(GenericParameters::begin(parameters).__i_, GenericParameters::end_const(parameters).__i_)
    {
        if (*parameter).constraint.to_bool() {
            vector_TypeConstraint::push_back(
                ret,
                &mut TypeConstraint::SubtypeConstraint(rt::ok!(TypeVisitor::ComputeType(
                    *optional_TypeExpression_ptr::op_deref_const(&raw const (*parameter).constraint)
                ))),
            );
        } else {
            vector_TypeConstraint::push_back(ret, &mut TypeConstraint::Unconstrained());
        }
    }
    _result.forget();
}

impl GenericCallable {
    pub unsafe fn InferSpecializationTypes(
        ret: *mut TypeArgumentInference,
        this: *mut Self,
        explicit_specialization_types: *const vector_const_Type_ptr,
        arguments: *const vector_optional_const_Type_ptr,
    ) {
        let parameters: *const vector_TypeExpression_ptr =
            &raw const (*GenericDeclarable_Callable_ptr_6e9c::declaration(
                this as *const GenericDeclarable_Callable_ptr_6e9c,
            ))
            .parameters
            .types;
        let mut generic_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Scope_ptr(
            &raw mut generic_scope,
            Declarable::ParentScope(this as *const Declarable),
        );
        let _generic_scope = rt::guard(&raw mut generic_scope);
        rt::ok!(TypeArgumentInference::ctor(
            ret,
            GenericDeclarable_Callable_ptr_6e9c::generic_parameters(this as *const GenericDeclarable_Callable_ptr_6e9c),
            explicit_specialization_types,
            parameters,
            arguments
        ));
        let _inference = rt::guard(ret);
        if !TypeArgumentInference::HasFailed(ret) {
            {
                let mut violation = rt::room!(optional_string);
                {
                    rt::temp!(t_1, vector_const_Type_ptr);
                    rt::ok!(FindConstraintViolation(
                        &raw mut violation,
                        {
                            TypeArgumentInference::GetResult(t_1.p(), ret);
                            t_1.live()
                        },
                        rt::ok!(GenericDeclarable_Callable_ptr_6e9c::Constraints(
                            this as *mut GenericDeclarable_Callable_ptr_6e9c
                        ))
                    ));
                }
                let _violation = rt::guard(&raw mut violation);
                if optional_string::__Cr_to_bool_const_cd2ea(&raw const violation) {
                    {
                        rt::temp!(t_2, string);
                        TypeArgumentInference::Fail(ret, {
                            string::__Cr_ctor_string_ref_366d5(
                                t_2.p(),
                                optional_string::__Cr_op_deref_83742(&raw mut violation),
                            );
                            t_2.live()
                        });
                    }
                }
            }
        }
        _inference.forget();
    }

    pub unsafe fn CallableBody(this: *mut Self) -> optional_Statement_ptr {
        let macro_decl = TorqueMacroDeclaration::DynamicCast(GenericDeclarable_Callable_ptr_6e9c::declaration(
            this as *const GenericDeclarable_Callable_ptr_6e9c,
        ) as *mut AstNode);
        if !macro_decl.is_null() {
            (*macro_decl).body
        } else {
            let builtin_decl = TorqueBuiltinDeclaration::DynamicCast(GenericDeclarable_Callable_ptr_6e9c::declaration(
                this as *const GenericDeclarable_Callable_ptr_6e9c,
            ) as *mut AstNode);
            if !builtin_decl.is_null() { (*builtin_decl).body } else { optional_Statement_ptr::new_nullopt_t(nullopt) }
        }
    }
}

impl Namespace {
    pub unsafe fn IsDefaultNamespace(this: *const Self) -> bool {
        this == GlobalContext::GetDefaultNamespace() as *const Self
    }

    pub unsafe fn IsTestNamespace(this: *const Self) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(Self::name(this), *kTestNamespaceName.p())
    }
}

impl TypeAlias {
    pub unsafe fn Resolve(this: *const Self) -> *const Type {
        if !(*(this as *mut Self)).type_.to_bool() {
            let mut scope_activator = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
            ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Scope_ptr(
                &raw mut scope_activator,
                Declarable::ParentScope(this as *const Declarable),
            );
            let _scope_activator = rt::guard(&raw mut scope_activator);
            let mut position_activator = rt::room!(ContextualVariable_e4cb_Scope);
            ContextualVariable_e4cb_Scope::ctor_SourcePosition(
                &raw mut position_activator,
                &mut Declarable::Position(this as *const Declarable),
            );
            let _position_activator = rt::guard(&raw mut position_activator);
            let decl = *optional_TypeDeclaration_ptr::op_deref(&raw mut (*(this as *mut Self)).delayed_);
            if (*(this as *mut Self)).being_resolved_ {
                rt::large!(s, stringstream);
                stringstream::ctor(s);
                let _s = rt::guard(s);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            (s as *mut u8).add(16) as *mut ostream,
                            c"Cannot create type ".as_ptr(),
                        ),
                        &raw const (*(*decl).name).value,
                    ),
                    c" due to circular dependencies.".as_ptr(),
                );
                {
                    rt::temp!(t_1, string);
                    {
                        ReportError_string({
                            stringstream::str__const(t_1.p(), s);
                            t_1.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            (*(this as *mut Self)).type_ =
                optional_const_Type_ptr::new_const_Type_ptr_0(rt::ok!(TypeVisitor::ComputeType_TypeDeclaration_ptr(
                    decl,
                    &mut rt::scoped(MaybeSpecializationKey::new_nullopt_t(nullopt)).0,
                    std::ptr::null_mut::<Scope>()
                )));
        }
        *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut (*(this as *mut Self)).type_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QualifiedName {
    pub namespace_qualification: vector_string,
    pub name: string,
}

impl rt::Destroy for QualifiedName {
    #[inline(always)]
    unsafe fn destroy(this: *mut QualifiedName) { QualifiedName::dtor(this) }
}

impl QualifiedName {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).name);
        vector_string::__Cr_dtor_81355(&raw mut (*this).namespace_qualification);
    }

    #[inline]
    pub unsafe fn ctor_vector_string(this: *mut Self, namespace_qualification: *mut vector_string, name: *mut string) {
        (*this).namespace_qualification = vector_string::__Cr_new_vector_string_ref_06d32(namespace_qualification);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, name);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *mut string) {
        {
            rt::temp!(t_2, vector_string);
            rt::temp!(t_1, string);
            Self::ctor_vector_string(
                this,
                {
                    *t_2.p() = vector_string::__Cr_new_47bef();
                    t_2.live()
                },
                {
                    string::__Cr_ctor_string_ref_c350e(t_1.p(), name);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn HasNamespaceQualification(this: *const Self) -> bool {
        !vector_string::__Cr_empty_const_5d452(&raw const (*this).namespace_qualification)
    }

    #[inline]
    pub unsafe fn DropFirstNamespaceQualification(ret: *mut Self, this: *const Self) {
        {
            rt::temp!(t_1, vector_string);
            rt::temp!(t_2, string);
            Self::ctor_vector_string(
                ret,
                {
                    vector_string::__Cr_ctor___wrap_iter_const_string_ptr_0___wrap_iter_const_string_ptr___wrap_iter_const__345a3(t_1.p(), vector_string::__Cr_begin_const_b3197(&raw const (*this).namespace_qualification).__Cr_op_add_isize_const_7d490(1), vector_string::__Cr_end_const_54b6e(&raw const (*this).namespace_qualification));
                    t_1.live()
                },
                {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*this).name);
                    t_2.live()
                },
            );
        }
    }
}

pub static Declarable_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque10DeclarableE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Declarable_vtable {
    pub destroy: unsafe fn(*mut Declarable),
    pub delete: unsafe fn(*mut Declarable),
    pub type_name: unsafe fn(*const Declarable) -> *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Declarable {
    pub vptr: *const rt::Table,
    pub kind_: Declarable_Kind,
    pub parent_scope_: *mut Scope,
    pub position_: SourcePosition,
    pub identifier_position_: SourcePosition,
    pub is_user_defined_: bool,
}

impl rt::Destroy for Declarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Declarable) { Declarable::dtor(this) }
}

pub static Declarable_VTABLE: rt::Const<(rt::VTable<Declarable_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Declarable_TYPE_INFO.p(),
    slots: Declarable_vtable {
        destroy: Declarable::dtor,
        delete: |p0| unsafe {
            Declarable::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Declarable::type_name,
    },
},));

impl Declarable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

pub type Declarable_Kind = u32;
impl Declarable {
    pub const kNamespace: Declarable_Kind = 0;
    pub const kTorqueMacro: Declarable_Kind = 1;
    pub const kExternMacro: Declarable_Kind = 2;
    pub const kMethod: Declarable_Kind = 3;
    pub const kBuiltin: Declarable_Kind = 4;
    pub const kRuntimeFunction: Declarable_Kind = 5;
    pub const kIntrinsic: Declarable_Kind = 6;
    pub const kGenericCallable: Declarable_Kind = 7;
    pub const kGenericType: Declarable_Kind = 8;
    pub const kTypeAlias: Declarable_Kind = 9;
    pub const kExternConstant: Declarable_Kind = 10;
    pub const kNamespaceConstant: Declarable_Kind = 11;

    #[inline]
    pub unsafe fn kind(this: *const Self) -> Declarable_Kind { (*this).kind_ }

    #[inline]
    pub unsafe fn IsNamespace(this: *const Self) -> bool { Self::kind(this) as i32 == Self::kNamespace as i32 }

    #[inline]
    pub unsafe fn IsMacro(this: *const Self) -> bool { Self::IsTorqueMacro(this) || Self::IsExternMacro(this) }

    #[inline]
    pub unsafe fn IsTorqueMacro(this: *const Self) -> bool {
        Self::kind(this) as i32 == Self::kTorqueMacro as i32 || Self::IsMethod(this)
    }

    #[inline]
    pub unsafe fn IsMethod(this: *const Self) -> bool { Self::kind(this) as i32 == Self::kMethod as i32 }

    #[inline]
    pub unsafe fn IsExternMacro(this: *const Self) -> bool { Self::kind(this) as i32 == Self::kExternMacro as i32 }

    #[inline]
    pub unsafe fn IsIntrinsic(this: *const Self) -> bool { Self::kind(this) as i32 == Self::kIntrinsic as i32 }

    #[inline]
    pub unsafe fn IsBuiltin(this: *const Self) -> bool { Self::kind(this) as i32 == Self::kBuiltin as i32 }

    #[inline]
    pub unsafe fn IsRuntimeFunction(this: *const Self) -> bool {
        Self::kind(this) as i32 == Self::kRuntimeFunction as i32
    }

    #[inline]
    pub unsafe fn IsGenericCallable(this: *const Self) -> bool {
        Self::kind(this) as i32 == Self::kGenericCallable as i32
    }

    #[inline]
    pub unsafe fn IsGenericType(this: *const Self) -> bool { Self::kind(this) as i32 == Self::kGenericType as i32 }

    #[inline]
    pub unsafe fn IsTypeAlias(this: *const Self) -> bool { Self::kind(this) as i32 == Self::kTypeAlias as i32 }

    #[inline]
    pub unsafe fn IsExternConstant(this: *const Self) -> bool {
        Self::kind(this) as i32 == Self::kExternConstant as i32
    }

    #[inline]
    pub unsafe fn IsNamespaceConstant(this: *const Self) -> bool {
        Self::kind(this) as i32 == Self::kNamespaceConstant as i32
    }

    #[inline]
    pub unsafe fn IsValue(this: *const Self) -> bool { Self::IsExternConstant(this) || Self::IsNamespaceConstant(this) }

    #[inline]
    pub unsafe fn IsScope(this: *const Self) -> bool { Self::IsNamespace(this) || Self::IsCallable(this) }

    #[inline]
    pub unsafe fn IsCallable(this: *const Self) -> bool {
        Self::IsMacro(this)
            || Self::IsBuiltin(this)
            || Self::IsRuntimeFunction(this)
            || Self::IsIntrinsic(this)
            || Self::IsMethod(this)
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"<<unknown>>".as_ptr() }

    #[inline]
    pub unsafe fn ParentScope(this: *const Self) -> *mut Scope { (*this).parent_scope_ }

    // The SourcePosition of the whole declarable. For example, for a macro
    // this will encompass not only the signature, but also the body.
    #[inline]
    pub unsafe fn Position(this: *const Self) -> SourcePosition { (*this).position_ }

    #[inline]
    pub unsafe fn SetPosition(this: *mut Self, position: *const SourcePosition) { (*this).position_ = *position; }

    // The SourcePosition of the identifying name of the declarable. For example,
    // for a macro this will be the SourcePosition of the name.
    // Note that this SourcePosition might not make sense for all kinds of
    // declarables, in that case, the default SourcePosition is returned.
    #[inline]
    pub unsafe fn IdentifierPosition(this: *const Self) -> SourcePosition {
        if (*this).identifier_position_.source.IsValid() { (*this).identifier_position_ } else { (*this).position_ }
    }

    #[inline]
    pub unsafe fn SetIdentifierPosition(this: *mut Self, position: *const SourcePosition) {
        (*this).identifier_position_ = *position;
    }

    #[inline]
    pub unsafe fn IsUserDefined(this: *const Self) -> bool { (*this).is_user_defined_ }

    #[inline]
    pub unsafe fn SetIsUserDefined(this: *mut Self, is_user_defined: bool) {
        (*this).is_user_defined_ = is_user_defined;
    }

    #[inline]
    pub unsafe fn new(kind: Declarable_Kind) -> Self {
        Self {
            vptr: &raw const Declarable_VTABLE.0.0.slots as *const rt::Table,
            kind_: kind,
            parent_scope_: *ContextualVariable_CurrentScope_Scope_ptr::Get(),
            position_: *ContextualVariable_e4cb::Get(),
            identifier_position_: SourcePosition::Invalid(),
            is_user_defined_: true,
        }
    }
}

// Information about what code caused a specialization to exist. This is used
// for error reporting.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationRequester {
    // The position of the expression that caused this specialization.
    pub position: SourcePosition,
    // The Scope which contains the expression that caused this specialization.
    // It may in turn also be within a specialization, which allows us to print
    // the stack of requesters when an error occurs.
    pub scope: *mut Scope,
    // The name of the specialization.
    pub name: string,
}

impl rt::Destroy for SpecializationRequester {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpecializationRequester) { SpecializationRequester::dtor(this) }
}

impl SpecializationRequester {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).position = (*p1).position;
        (*this).scope = (*p1).scope;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).name, &raw const (*p1).name);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).position = (*p1).position;
        (*this).scope = (*p1).scope;
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).name, &raw const (*p1).name);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).name); }

    #[inline]
    pub unsafe fn None_(ret: *mut Self) {
        {
            rt::temp!(t_1, string);
            Self::ctor_SourcePosition(ret, SourcePosition::Invalid(), std::ptr::null_mut::<Scope>(), {
                string::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn IsNone(this: *const Self) -> bool {
        SourcePosition::op_eq(&raw const (*this).position, &SourcePosition::Invalid())
            && (*this).scope.is_null()
            && op_eq_i8_char_traits_i8_allocator_i8(&raw const (*this).name, rt::EMPTY.as_ptr())
    }
}

pub static Scope_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque5ScopeE", Declarable_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope {
    pub base: Declarable,
    pub declarations_: unordered_map_string_vector_Declarable_ptr,
    // If this Scope was created for specializing a generic type or callable,
    // then {requester_} refers to the place that caused the specialization so we
    // can construct useful error messages.
    pub requester_: SpecializationRequester,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope_vtable {
    pub destroy: unsafe fn(*mut Scope),
    pub delete: unsafe fn(*mut Scope),
    pub type_name: unsafe fn(*const Scope) -> *const i8,
}

impl rt::Destroy for Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scope) { Scope::dtor(this) }
}

pub static Scope_VTABLE: rt::Const<(rt::VTable<Scope_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Scope_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Scope_vtable {
        destroy: Scope::dtor,
        delete: |p0| unsafe {
            Scope::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Scope::type_name,
    },
},));

impl Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Scope_VTABLE.0.0.slots as *const rt::Table;
        SpecializationRequester::dtor(&raw mut (*this).requester_);
        unordered_map_string_vector_Declarable_ptr::dtor(&raw mut (*this).declarations_);
        Declarable::dtor(this as *mut Declarable);
    }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::IsScope(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"scope".as_ptr() }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, kind: Declarable_Kind) {
        *(this as *mut Declarable) = Declarable::new(kind);
        (*this).base.vptr = &raw const Scope_VTABLE.0.0.slots as *const rt::Table;
        (*this).declarations_ = unordered_map_string_vector_Declarable_ptr::new();
        SpecializationRequester::None_(&raw mut (*this).requester_);
    }

    #[inline]
    pub unsafe fn LookupShallow(ret: *mut vector_Declarable_ptr, this: *mut Self, name: *const QualifiedName) {
        if !QualifiedName::HasNamespaceQualification(name) {
            vector_Declarable_ptr::ctor(
                ret,
                unordered_map_string_vector_Declarable_ptr::op_index(
                    &raw mut (*this).declarations_,
                    &raw const (*name).name,
                ),
            );
            return;
        }
        let mut child: *mut Self = std::ptr::null_mut::<Self>();
        let range_1: *mut vector_Declarable_ptr = unordered_map_string_vector_Declarable_ptr::op_index(
            &raw mut (*this).declarations_,
            vector_string::__Cr_front_const_a38e9(&raw const (*name).namespace_qualification),
        );
        for declarable in
            rt::values(vector_Declarable_ptr::begin(range_1).__i_, vector_Declarable_ptr::end(range_1).__i_)
        {
            let scope = Self::DynamicCast(declarable);
            if !scope.is_null() {
                if !child.is_null() {
                    {
                        torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_95_60128(
                            c"ambiguous reference to scope ".as_ptr() as *const [i8; 30],
                            vector_string::__Cr_front_const_a38e9(&raw const (*name).namespace_qualification),
                        );
                        return rt::nothing();
                    };
                }
                child = scope;
            }
        }
        if child.is_null() {
            *ret = vector_Declarable_ptr::new();
            return;
        }
        {
            rt::temp!(t_1, QualifiedName);
            rt::ok!(Self::LookupShallow(ret, child, {
                QualifiedName::DropFirstNamespaceQualification(t_1.p(), name);
                t_1.live()
            }));
        }
    }

    #[inline]
    pub unsafe fn AddDeclarable_Builtin(
        this: *mut Self,
        name: *const string,
        declarable: *mut Builtin,
    ) -> *mut Builtin {
        vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_3ca5a(
            unordered_map_string_vector_Declarable_ptr::op_index(&raw mut (*this).declarations_, name),
            &mut (declarable as *mut Declarable),
        );
        declarable
    }

    #[inline]
    pub unsafe fn AddDeclarable_ExternConstant(
        this: *mut Self,
        name: *const string,
        declarable: *mut ExternConstant,
    ) -> *mut ExternConstant {
        vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_3ca5a(
            unordered_map_string_vector_Declarable_ptr::op_index(&raw mut (*this).declarations_, name),
            &mut (declarable as *mut Declarable),
        );
        declarable
    }

    #[inline]
    pub unsafe fn AddDeclarable_GenericCallable(
        this: *mut Self,
        name: *const string,
        declarable: *mut GenericCallable,
    ) -> *mut GenericCallable {
        vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_3ca5a(
            unordered_map_string_vector_Declarable_ptr::op_index(&raw mut (*this).declarations_, name),
            &mut (declarable as *mut Declarable),
        );
        declarable
    }

    #[inline]
    pub unsafe fn AddDeclarable_GenericType(
        this: *mut Self,
        name: *const string,
        declarable: *mut GenericType,
    ) -> *mut GenericType {
        vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_3ca5a(
            unordered_map_string_vector_Declarable_ptr::op_index(&raw mut (*this).declarations_, name),
            &mut (declarable as *mut Declarable),
        );
        declarable
    }

    #[inline]
    pub unsafe fn AddDeclarable_Intrinsic(
        this: *mut Self,
        name: *const string,
        declarable: *mut Intrinsic,
    ) -> *mut Intrinsic {
        vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_3ca5a(
            unordered_map_string_vector_Declarable_ptr::op_index(&raw mut (*this).declarations_, name),
            &mut (declarable as *mut Declarable),
        );
        declarable
    }

    #[inline]
    pub unsafe fn AddDeclarable_Macro(this: *mut Self, name: *const string, declarable: *mut Macro) -> *mut Macro {
        vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_3ca5a(
            unordered_map_string_vector_Declarable_ptr::op_index(&raw mut (*this).declarations_, name),
            &mut (declarable as *mut Declarable),
        );
        declarable
    }

    #[inline]
    pub unsafe fn AddDeclarable_Namespace(
        this: *mut Self,
        name: *const string,
        declarable: *mut Namespace,
    ) -> *mut Namespace {
        vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_3ca5a(
            unordered_map_string_vector_Declarable_ptr::op_index(&raw mut (*this).declarations_, name),
            &mut (declarable as *mut Declarable),
        );
        declarable
    }

    #[inline]
    pub unsafe fn AddDeclarable_NamespaceConstant(
        this: *mut Self,
        name: *const string,
        declarable: *mut NamespaceConstant,
    ) -> *mut NamespaceConstant {
        vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_3ca5a(
            unordered_map_string_vector_Declarable_ptr::op_index(&raw mut (*this).declarations_, name),
            &mut (declarable as *mut Declarable),
        );
        declarable
    }

    #[inline]
    pub unsafe fn AddDeclarable_RuntimeFunction(
        this: *mut Self,
        name: *const string,
        declarable: *mut RuntimeFunction,
    ) -> *mut RuntimeFunction {
        vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_3ca5a(
            unordered_map_string_vector_Declarable_ptr::op_index(&raw mut (*this).declarations_, name),
            &mut (declarable as *mut Declarable),
        );
        declarable
    }

    #[inline]
    pub unsafe fn AddDeclarable_TypeAlias(
        this: *mut Self,
        name: *const string,
        declarable: *mut TypeAlias,
    ) -> *mut TypeAlias {
        vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_3ca5a(
            unordered_map_string_vector_Declarable_ptr::op_index(&raw mut (*this).declarations_, name),
            &mut (declarable as *mut Declarable),
        );
        declarable
    }

    #[inline]
    pub unsafe fn GetSpecializationRequester(this: *const Self) -> *const SpecializationRequester {
        &raw const (*this).requester_
    }

    #[inline]
    pub unsafe fn SetSpecializationRequester(this: *mut Self, requester: *const SpecializationRequester) {
        SpecializationRequester::op_assign(&raw mut (*this).requester_, requester);
    }
}

pub static Namespace_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque9NamespaceE",
    Scope_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Namespace {
    pub base: Scope,
    pub name_: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Namespace_vtable {
    pub destroy: unsafe fn(*mut Namespace),
    pub delete: unsafe fn(*mut Namespace),
    pub type_name: unsafe fn(*const Namespace) -> *const i8,
}

impl rt::Destroy for Namespace {
    #[inline(always)]
    unsafe fn destroy(this: *mut Namespace) { Namespace::dtor(this) }
}

pub static Namespace_VTABLE: rt::Const<(rt::VTable<Namespace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Namespace_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Namespace_vtable {
        destroy: Namespace::dtor,
        delete: |p0| unsafe {
            Namespace::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Namespace::type_name,
    },
},));

impl Namespace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const Namespace_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).name_);
        Scope::dtor(this as *mut Scope);
    }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::IsNamespace(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"namespace".as_ptr() }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *const string) {
        Scope::ctor(this as *mut Scope, Declarable::kNamespace);
        (*this).base.base.vptr = &raw const Namespace_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).name_, name);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const string { &raw const (*this).name_ }
}

#[inline]
pub unsafe fn CurrentNamespace() -> *mut Namespace {
    let mut scope = *ContextualVariable_CurrentScope_Scope_ptr::Get();
    loop {
        let n = Namespace::DynamicCast(scope as *mut Declarable);
        if !n.is_null() {
            return n;
        }
        scope = Declarable::ParentScope(scope as *const Declarable);
    }
}

pub static Value_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque5ValueE", Declarable_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    pub base: Declarable,
    pub type_: *const Type,
    pub name_: *mut Identifier,
    pub value_: optional_VisitResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_vtable {
    pub destroy: unsafe fn(*mut Value),
    pub delete: unsafe fn(*mut Value),
    pub type_name: unsafe fn(*const Value) -> *const i8,
    pub IsConst: unsafe fn(*const Value) -> bool,
}

impl rt::Destroy for Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut Value) { Value::dtor(this) }
}

pub static Value_VTABLE: rt::Const<(rt::VTable<Value_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Value_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Value_vtable {
        destroy: Value::dtor,
        delete: |p0| unsafe {
            Value::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Value::type_name,
        IsConst: Value::IsConst,
    },
},));

impl Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Value_VTABLE.0.0.slots as *const rt::Table;
        optional_VisitResult::dtor(&raw mut (*this).value_);
        Declarable::dtor(this as *mut Declarable);
    }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::IsValue(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"value".as_ptr() }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const Identifier { (*this).name_ }

    #[inline]
    pub unsafe fn IsConst(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn value(ret: *mut VisitResult, this: *const Self) {
        VisitResult::torque_ctor_VisitResult_ref_dcf38(
            ret,
            optional_VisitResult::op_deref_const(&raw const (*this).value_),
        );
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const Type { (*this).type_ }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: *mut VisitResult) {
        optional_VisitResult::op_assign_VisitResult_ref_0(&raw mut (*this).value_, value);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, kind: Declarable_Kind, type_: *const Type, name: *mut Identifier) {
        *(this as *mut Declarable) = Declarable::new(kind);
        (*this).base.vptr = &raw const Value_VTABLE.0.0.slots as *const rt::Table;
        (*this).type_ = type_;
        (*this).name_ = name;
        (*this).value_ = optional_VisitResult::new();
    }
}

pub static NamespaceConstant_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque17NamespaceConstantE", Value_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceConstant {
    pub base: Value,
    pub external_name_: string,
    pub body_: *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceConstant_vtable {
    pub destroy: unsafe fn(*mut NamespaceConstant),
    pub delete: unsafe fn(*mut NamespaceConstant),
    pub type_name: unsafe fn(*const NamespaceConstant) -> *const i8,
    pub IsConst: unsafe fn(*const NamespaceConstant) -> bool,
}

pub static NamespaceConstant_VTABLE: rt::Const<(rt::VTable<NamespaceConstant_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: NamespaceConstant_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: NamespaceConstant_vtable {
            destroy: NamespaceConstant::dtor,
            delete: |p0| unsafe {
                NamespaceConstant::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_name: NamespaceConstant::type_name,
            IsConst: |p0| unsafe { Value::IsConst(p0 as *const Value) },
        },
    },));

impl NamespaceConstant {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const NamespaceConstant_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).external_name_);
        Value::dtor(this as *mut Value);
    }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::IsNamespaceConstant(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"constant".as_ptr() }

    #[inline]
    pub unsafe fn external_name(this: *const Self) -> *const string { &raw const (*this).external_name_ }

    #[inline]
    pub unsafe fn body(this: *const Self) -> *mut Expression { (*this).body_ }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        constant_name: *mut Identifier,
        external_name: *mut string,
        type_: *const Type,
        body: *mut Expression,
    ) {
        Value::ctor(this as *mut Value, Declarable::kNamespaceConstant, type_, constant_name);
        (*this).base.base.vptr = &raw const NamespaceConstant_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).external_name_, external_name);
        (*this).body_ = body;
    }
}

pub static ExternConstant_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque14ExternConstantE", Value_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternConstant {
    pub base: Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternConstant_vtable {
    pub destroy: unsafe fn(*mut ExternConstant),
    pub delete: unsafe fn(*mut ExternConstant),
    pub type_name: unsafe fn(*const ExternConstant) -> *const i8,
    pub IsConst: unsafe fn(*const ExternConstant) -> bool,
}

pub static ExternConstant_VTABLE: rt::Const<(rt::VTable<ExternConstant_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ExternConstant_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ExternConstant_vtable {
        destroy: ExternConstant::dtor,
        delete: |p0| unsafe {
            ExternConstant::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: ExternConstant::type_name,
        IsConst: |p0| unsafe { Value::IsConst(p0 as *const Value) },
    },
},));

impl ExternConstant {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Value::dtor(this as *mut Value); }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"constant".as_ptr() }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *mut Identifier, type_: *const Type, value: *mut string) {
        Value::ctor(this as *mut Value, Declarable::kExternConstant, type_, name);
        (*this).base.base.vptr = &raw const ExternConstant_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, VisitResult);
            Value::set_value(this as *mut Value, {
                VisitResult::ctor_Type_ptr_string_ref(t_1.p(), type_, value);
                t_1.live()
            });
        }
    }
}

pub type OutputType = i32;
pub mod output_type {
    pub const kCSA: i32 = 0;
    pub const kCCDebug: i32 = 1;
}

pub static Callable_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque8CallableE",
    Scope_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Callable {
    pub base: Scope,
    pub external_name_: string,
    pub readable_name_: string,
    pub signature_: Signature,
    pub returns_: usize,
    pub body_: optional_Statement_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Callable_vtable {
    pub destroy: unsafe fn(*mut Callable),
    pub delete: unsafe fn(*mut Callable),
    pub type_name: unsafe fn(*const Callable) -> *const i8,
    pub ShouldBeInlined: unsafe fn(*const Callable, OutputType) -> bool,
    pub CCName: unsafe fn(*mut string, *const Callable),
    pub CCDebugName: unsafe fn(*mut string, *const Callable),
}

impl rt::Destroy for Callable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Callable) { Callable::dtor(this) }
}

pub static Callable_VTABLE: rt::Const<(rt::VTable<Callable_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Callable_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Callable_vtable {
        destroy: Callable::dtor,
        delete: |p0| unsafe {
            Callable::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Callable::type_name,
        ShouldBeInlined: Callable::ShouldBeInlined,
        CCName: Callable::CCName,
        CCDebugName: Callable::CCDebugName,
    },
},));

impl Callable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const Callable_VTABLE.0.0.slots as *const rt::Table;
        Signature::dtor(&raw mut (*this).signature_);
        string::dtor(&raw mut (*this).readable_name_);
        string::dtor(&raw mut (*this).external_name_);
        Scope::dtor(this as *mut Scope);
    }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::IsCallable(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"callable".as_ptr() }

    #[inline]
    pub unsafe fn ExternalName(this: *const Self) -> *const string { &raw const (*this).external_name_ }

    #[inline]
    pub unsafe fn ReadableName(this: *const Self) -> *const string { &raw const (*this).readable_name_ }

    #[inline]
    pub unsafe fn signature(this: *const Self) -> *const Signature { &raw const (*this).signature_ }

    #[inline]
    pub unsafe fn IsTransitioning(this: *const Self) -> bool { (*Self::signature(this)).transitioning }

    #[inline]
    pub unsafe fn parameter_names(this: *const Self) -> *const vector_Identifier_ptr {
        &raw const (*this).signature_.parameter_names
    }

    #[inline]
    pub unsafe fn HasReturnValue(this: *const Self) -> bool { !Type::IsVoidOrNever((*this).signature_.return_type) }

    #[inline]
    pub unsafe fn IncrementReturns(this: *mut Self) { (*this).returns_ = (*this).returns_.wrapping_add(1); }

    #[inline]
    pub unsafe fn HasReturns(this: *const Self) -> bool { (*this).returns_ != 0 }

    #[inline]
    pub unsafe fn body(this: *const Self) -> optional_Statement_ptr { (*this).body_ }

    #[inline]
    pub unsafe fn IsExternal(this: *const Self) -> bool { !(*this).body_.base.base.base.base.base.has_value() }

    #[inline]
    pub unsafe fn ShouldBeInlined(this: *const Self, output_type: OutputType) -> bool { false }

    #[inline]
    pub unsafe fn ShouldGenerateExternalCode(this: *const Self, output_type: OutputType) -> bool {
        !((**(this as *const *const Callable_vtable)).ShouldBeInlined)(this, output_type)
    }

    #[inline]
    pub unsafe fn PrefixNameForCCOutput(ret: *mut string, name: *const string) {
        // If a Torque macro requires a C++ runtime function to be generated, then
        // the generated function begins with this prefix to avoid any naming
        // collisions with the generated CSA function for the same macro.
        op_add_i8_char_traits_i8_allocator_i8(ret, c"TqRuntime".as_ptr(), name);
    }

    #[inline]
    pub unsafe fn PrefixNameForCCDebugOutput(ret: *mut string, name: *const string) {
        // If a Torque macro requires a C++ runtime function to be generated, then
        // the generated function begins with this prefix to avoid any naming
        // collisions with the generated CSA function for the same macro.
        op_add_i8_char_traits_i8_allocator_i8(ret, c"TqDebug".as_ptr(), name);
    }

    // Name to use in runtime C++ code.
    #[inline]
    pub unsafe fn CCName(ret: *mut string, this: *const Self) {
        Self::PrefixNameForCCOutput(ret, Self::ExternalName(this));
    }

    // Name to use in debug C++ code.
    #[inline]
    pub unsafe fn CCDebugName(ret: *mut string, this: *const Self) {
        Self::PrefixNameForCCDebugOutput(ret, Self::ExternalName(this));
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        kind: Declarable_Kind,
        external_name: *mut string,
        readable_name: *mut string,
        signature: *mut Signature,
        body: optional_Statement_ptr,
    ) {
        Scope::ctor(this as *mut Scope, kind);
        (*this).base.base.vptr = &raw const Callable_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).external_name_, external_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).readable_name_, readable_name);
        Signature::torque_ctor_Signature_ref_a6f5d(&raw mut (*this).signature_, signature);
        (*this).returns_ = 0;
        (*this).body_ = body;
    }
}

pub static Macro_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque5MacroE",
    Callable_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Macro {
    pub base: Callable,
    pub used_: bool,
    pub supports_tsa_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Macro_vtable {
    pub destroy: unsafe fn(*mut Macro),
    pub delete: unsafe fn(*mut Macro),
    pub type_name: unsafe fn(*const Macro) -> *const i8,
    pub ShouldBeInlined: unsafe fn(*const Macro, OutputType) -> bool,
    pub CCName: unsafe fn(*mut string, *const Macro),
    pub CCDebugName: unsafe fn(*mut string, *const Macro),
}

impl rt::Destroy for Macro {
    #[inline(always)]
    unsafe fn destroy(this: *mut Macro) { Macro::dtor(this) }
}

pub static Macro_VTABLE: rt::Const<(rt::VTable<Macro_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Macro_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Macro_vtable {
        destroy: Macro::dtor,
        delete: |p0| unsafe {
            Macro::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Macro::type_name,
        ShouldBeInlined: Macro::ShouldBeInlined,
        CCName: |p0, p1| unsafe { Callable::CCName(p0, p1 as *const Callable) },
        CCDebugName: |p0, p1| unsafe { Callable::CCDebugName(p0, p1 as *const Callable) },
    },
},));

impl Macro {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Callable::dtor(this as *mut Callable); }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::IsMacro(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"macro".as_ptr() }

    #[inline]
    pub unsafe fn ShouldBeInlined(this: *const Self, output_type: OutputType) -> bool {
        let range_1: *const LabelDeclarationVector = &raw const (*Callable::signature(this as *const Callable)).labels;
        for label in
            rt::each(LabelDeclarationVector::begin(range_1).__i_, LabelDeclarationVector::end_const(range_1).__i_)
        {
            for type_ in rt::values(
                vector_const_Type_ptr::begin_const(&raw const (*label).types).__i_,
                vector_const_Type_ptr::end_const(&raw const (*label).types).__i_,
            ) {
                if Type::StructSupertype(type_).to_bool() {
                    return true;
                }
            }
        }
        // Intrinsics that are used internally in Torque and implemented as torque
        // code should be inlined and not generate C++ definitions.
        if *string::op_index_const(Callable::ReadableName(this as *const Callable), 0) as u8 == b'%' {
            return true;
        }
        Callable::ShouldBeInlined(this as *const Callable, output_type)
    }

    #[inline]
    pub unsafe fn SetUsed(this: *mut Self) { (*this).used_ = true; }

    #[inline]
    pub unsafe fn IsUsed(this: *const Self) -> bool { (*this).used_ }

    #[inline]
    pub unsafe fn SetSupportsTSA(this: *mut Self, supports_tsa: bool) { (*this).supports_tsa_ = supports_tsa; }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        kind: Declarable_Kind,
        external_name: *mut string,
        readable_name: *mut string,
        signature: *const Signature,
        body: optional_Statement_ptr,
    ) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::large_temp!(t_3, Signature);
            Callable::ctor(
                this as *mut Callable,
                kind,
                {
                    string::__Cr_ctor_string_ref_c350e(t_1.p(), external_name);
                    t_1.live()
                },
                {
                    string::__Cr_ctor_string_ref_c350e(t_2.p(), readable_name);
                    t_2.live()
                },
                {
                    Signature::torque_ctor_Signature_ref_a3ed6(t_3.p(), signature);
                    t_3.live()
                },
                body,
            );
        }
        let _part = rt::part(this as *mut Callable);
        *(this as *mut *const rt::Table) = &raw const Macro_VTABLE.0.0.slots as *const rt::Table;
        (*this).used_ = false;
        (*this).supports_tsa_ = false;
        if (*signature).parameter_types.var_args {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_b411e(
                    c"Varargs are not supported for macros.".as_ptr() as *const [i8; 38],
                );
                return rt::nothing();
            };
        }
    }
}

pub static ExternMacro_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque11ExternMacroE", Macro_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternMacro {
    pub base: Macro,
    pub external_assembler_name_: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternMacro_vtable {
    pub destroy: unsafe fn(*mut ExternMacro),
    pub delete: unsafe fn(*mut ExternMacro),
    pub type_name: unsafe fn(*const ExternMacro) -> *const i8,
    pub ShouldBeInlined: unsafe fn(*const ExternMacro, OutputType) -> bool,
    pub CCName: unsafe fn(*mut string, *const ExternMacro),
    pub CCDebugName: unsafe fn(*mut string, *const ExternMacro),
}

pub static ExternMacro_VTABLE: rt::Const<(rt::VTable<ExternMacro_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ExternMacro_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ExternMacro_vtable {
        destroy: ExternMacro::dtor,
        delete: |p0| unsafe {
            ExternMacro::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: ExternMacro::type_name,
        ShouldBeInlined: |p0, p1| unsafe { Macro::ShouldBeInlined(p0 as *const Macro, p1) },
        CCName: ExternMacro::CCName,
        CCDebugName: ExternMacro::CCDebugName,
    },
},));

impl ExternMacro {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const ExternMacro_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).external_assembler_name_);
        Macro::dtor(this as *mut Macro);
    }

    #[inline]
    pub unsafe fn torque_DynamicCast_Declarable_ptr_cf544(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::IsExternMacro(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn torque_DynamicCast_Declarable_ptr_450fa(declarable: *const Declarable) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !Declarable::IsExternMacro(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"ExternMacro".as_ptr() }

    #[inline]
    pub unsafe fn external_assembler_name(this: *const Self) -> *const string {
        &raw const (*this).external_assembler_name_
    }

    #[inline]
    pub unsafe fn CCName(ret: *mut string, this: *const Self) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_2.p(),
                                c"TorqueRuntimeMacroShims::".as_ptr(),
                                Self::external_assembler_name(this),
                            );
                            t_2.live()
                        },
                        c"::".as_ptr(),
                    );
                    t_1.live()
                },
                Callable::ExternalName(this as *const Callable),
            );
        }
    }

    #[inline]
    pub unsafe fn CCDebugName(ret: *mut string, this: *const Self) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_2.p(),
                                c"TorqueDebugMacroShims::".as_ptr(),
                                Self::external_assembler_name(this),
                            );
                            t_2.live()
                        },
                        c"::".as_ptr(),
                    );
                    t_1.live()
                },
                Callable::ExternalName(this as *const Callable),
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        name: *const string,
        external_assembler_name: *mut string,
        signature: *mut Signature,
    ) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::ok!(Macro::ctor(
                this as *mut Macro,
                Declarable::kExternMacro,
                {
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), name);
                    t_1.live()
                },
                {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), name);
                    t_2.live()
                },
                signature,
                optional_Statement_ptr::new_nullopt_t(nullopt)
            ));
        }
        *(this as *mut *const rt::Table) = &raw const ExternMacro_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).external_assembler_name_, external_assembler_name);
    }
}

pub static TorqueMacro_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque11TorqueMacroE", Macro_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMacro {
    pub base: Callable,
    pub used_: bool,
    pub supports_tsa_: bool,
    pub exported_to_csa_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMacro_vtable {
    pub destroy: unsafe fn(*mut TorqueMacro),
    pub delete: unsafe fn(*mut TorqueMacro),
    pub type_name: unsafe fn(*const TorqueMacro) -> *const i8,
    pub ShouldBeInlined: unsafe fn(*const TorqueMacro, OutputType) -> bool,
    pub CCName: unsafe fn(*mut string, *const TorqueMacro),
    pub CCDebugName: unsafe fn(*mut string, *const TorqueMacro),
}

impl rt::Destroy for TorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueMacro) { TorqueMacro::dtor(this) }
}

pub static TorqueMacro_VTABLE: rt::Const<(rt::VTable<TorqueMacro_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TorqueMacro_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: TorqueMacro_vtable {
        destroy: TorqueMacro::dtor,
        delete: |p0| unsafe {
            TorqueMacro::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: TorqueMacro::type_name,
        ShouldBeInlined: |p0, p1| unsafe { Macro::ShouldBeInlined(p0 as *const Macro, p1) },
        CCName: TorqueMacro::CCName,
        CCDebugName: TorqueMacro::CCDebugName,
    },
},));

impl TorqueMacro {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Macro::dtor(this as *mut Macro); }

    #[inline]
    pub unsafe fn torque_DynamicCast_Declarable_ptr_33d36(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::IsTorqueMacro(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn torque_DynamicCast_Declarable_ptr_8f162(declarable: *const Declarable) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !Declarable::IsTorqueMacro(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"TorqueMacro".as_ptr() }

    #[inline]
    pub unsafe fn IsExportedToCSA(this: *const Self) -> bool { (*this).exported_to_csa_ }

    #[inline]
    pub unsafe fn CCName(ret: *mut string, this: *const Self) {
        // Exported functions must have unique and C++-friendly readable names, so
        // prefer those wherever possible.
        Callable::PrefixNameForCCOutput(
            ret,
            if Self::IsExportedToCSA(this) {
                Callable::ReadableName(this as *const Callable)
            } else {
                Callable::ExternalName(this as *const Callable)
            },
        );
    }

    #[inline]
    pub unsafe fn CCDebugName(ret: *mut string, this: *const Self) {
        // Exported functions must have unique and C++-friendly readable names, so
        // prefer those wherever possible.
        Callable::PrefixNameForCCDebugOutput(
            ret,
            if Self::IsExportedToCSA(this) {
                Callable::ReadableName(this as *const Callable)
            } else {
                Callable::ExternalName(this as *const Callable)
            },
        );
    }

    #[inline]
    pub unsafe fn ctor_Kind(
        this: *mut Self,
        kind: Declarable_Kind,
        external_name: *mut string,
        readable_name: *mut string,
        signature: *const Signature,
        body: optional_Statement_ptr,
        is_user_defined: bool,
        exported_to_csa: bool,
    ) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::ok!(Macro::ctor(
                this as *mut Macro,
                kind,
                {
                    string::__Cr_ctor_string_ref_c350e(t_1.p(), external_name);
                    t_1.live()
                },
                {
                    string::__Cr_ctor_string_ref_c350e(t_2.p(), readable_name);
                    t_2.live()
                },
                signature,
                body
            ));
        }
        *(this as *mut *const rt::Table) = &raw const TorqueMacro_VTABLE.0.0.slots as *const rt::Table;
        (*this).exported_to_csa_ = exported_to_csa;
        Declarable::SetIsUserDefined(this as *mut Declarable, is_user_defined);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        external_name: *mut string,
        readable_name: *mut string,
        signature: *const Signature,
        body: optional_Statement_ptr,
        is_user_defined: bool,
        exported_to_csa: bool,
    ) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::ok!(Self::ctor_Kind(
                this,
                Declarable::kTorqueMacro,
                {
                    string::__Cr_ctor_string_ref_c350e(t_1.p(), external_name);
                    t_1.live()
                },
                {
                    string::__Cr_ctor_string_ref_c350e(t_2.p(), readable_name);
                    t_2.live()
                },
                signature,
                body,
                is_user_defined,
                exported_to_csa
            ));
        }
    }
}

pub static Method_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque6MethodE",
    TorqueMacro_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Method {
    pub base: TorqueMacro,
    pub aggregate_type_: *mut AggregateType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Method_vtable {
    pub destroy: unsafe fn(*mut Method),
    pub delete: unsafe fn(*mut Method),
    pub type_name: unsafe fn(*const Method) -> *const i8,
    pub ShouldBeInlined: unsafe fn(*const Method, OutputType) -> bool,
    pub CCName: unsafe fn(*mut string, *const Method),
    pub CCDebugName: unsafe fn(*mut string, *const Method),
}

pub static Method_VTABLE: rt::Const<(rt::VTable<Method_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Method_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Method_vtable {
        destroy: Method::dtor,
        delete: |p0| unsafe {
            Method::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Method::type_name,
        ShouldBeInlined: Method::ShouldBeInlined,
        CCName: |p0, p1| unsafe { TorqueMacro::CCName(p0, p1 as *const TorqueMacro) },
        CCDebugName: |p0, p1| unsafe { TorqueMacro::CCDebugName(p0, p1 as *const TorqueMacro) },
    },
},));

impl Method {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TorqueMacro::dtor(this as *mut TorqueMacro); }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::IsMethod(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"Method".as_ptr() }

    #[inline]
    pub unsafe fn ShouldBeInlined(this: *const Self, output_type: OutputType) -> bool {
        Macro::ShouldBeInlined(this as *const Macro, output_type)
            || TypeBase::IsStructType(*vector_const_Type_ptr::op_index_const(
                &raw const (*Callable::signature(this as *const Callable)).parameter_types.types,
                (*Callable::signature(this as *const Callable)).implicit_count,
            ) as *const TypeBase)
    }

    #[inline]
    pub unsafe fn aggregate_type(this: *const Self) -> *mut AggregateType { (*this).aggregate_type_ }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        aggregate_type: *mut AggregateType,
        external_name: *mut string,
        readable_name: *mut string,
        signature: *const Signature,
        body: *mut Statement,
    ) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::ok!(TorqueMacro::ctor_Kind(
                this as *mut TorqueMacro,
                Declarable::kMethod,
                {
                    string::__Cr_ctor_string_ref_c350e(t_1.p(), external_name);
                    t_1.live()
                },
                {
                    string::__Cr_ctor_string_ref_c350e(t_2.p(), readable_name);
                    t_2.live()
                },
                signature,
                optional_Statement_ptr::new_Statement_ptr_ref_0(body),
                true,
                false
            ));
        }
        *(this as *mut *const rt::Table) = &raw const Method_VTABLE.0.0.slots as *const rt::Table;
        (*this).aggregate_type_ = aggregate_type;
    }
}

pub static Builtin_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque7BuiltinE",
    Callable_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin {
    pub base: Callable,
    pub kind_: Builtin_Kind,
    pub flags_: Flags_Flag_i32,
    pub use_counter_name_: optional_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_vtable {
    pub destroy: unsafe fn(*mut Builtin),
    pub delete: unsafe fn(*mut Builtin),
    pub type_name: unsafe fn(*const Builtin) -> *const i8,
    pub ShouldBeInlined: unsafe fn(*const Builtin, OutputType) -> bool,
    pub CCName: unsafe fn(*mut string, *const Builtin),
    pub CCDebugName: unsafe fn(*mut string, *const Builtin),
}

pub static Builtin_VTABLE: rt::Const<(rt::VTable<Builtin_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Builtin_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Builtin_vtable {
        destroy: Builtin::dtor,
        delete: |p0| unsafe {
            Builtin::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Builtin::type_name,
        ShouldBeInlined: |p0, p1| unsafe { Callable::ShouldBeInlined(p0 as *const Callable, p1) },
        CCName: |p0, p1| unsafe { Callable::CCName(p0, p1 as *const Callable) },
        CCDebugName: |p0, p1| unsafe { Callable::CCDebugName(p0, p1 as *const Callable) },
    },
},));

impl Builtin {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const Builtin_VTABLE.0.0.slots as *const rt::Table;
        optional_string::dtor(&raw mut (*this).use_counter_name_);
        Callable::dtor(this as *mut Callable);
    }
}

pub type Builtin_Kind = u32;
impl Builtin {
    pub const kStub: Builtin_Kind = 0;
    pub const kFixedArgsJavaScript: Builtin_Kind = 1;
    pub const kVarArgsJavaScript: Builtin_Kind = 2;
}

pub type Builtin_Flag = i32;
pub mod builtin_flag {
    pub const kNone: i32 = 0;
    pub const kCustomInterfaceDescriptor: i32 = 1 << 0;
    pub const kSupportsTSA: i32 = 1 << 1;
}

impl Builtin {
    #[inline]
    pub unsafe fn DynamicCast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::IsBuiltin(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"builtin".as_ptr() }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> Builtin_Kind { (*this).kind_ }

    #[inline]
    pub unsafe fn use_counter_name(ret: *mut optional_string, this: *const Self) {
        optional_string::__Cr_ctor_optional_string_ref_c1eb7(ret, &raw const (*this).use_counter_name_);
    }

    #[inline]
    pub unsafe fn IsStub(this: *const Self) -> bool { (*this).kind_ as i32 == Self::kStub as i32 }

    #[inline]
    pub unsafe fn IsVarArgsJavaScript(this: *const Self) -> bool {
        (*this).kind_ as i32 == Self::kVarArgsJavaScript as i32
    }

    #[inline]
    pub unsafe fn IsFixedArgsJavaScript(this: *const Self) -> bool {
        (*this).kind_ as i32 == Self::kFixedArgsJavaScript as i32
    }

    #[inline]
    pub unsafe fn IsJavaScript(this: *const Self) -> bool {
        Self::IsVarArgsJavaScript(this) || Self::IsFixedArgsJavaScript(this)
    }

    #[inline]
    pub unsafe fn HasCustomInterfaceDescriptor(this: *const Self) -> bool {
        op_and((*this).flags_, builtin_flag::kCustomInterfaceDescriptor).to_i32() != 0
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        external_name: *mut string,
        readable_name: *mut string,
        kind: Builtin_Kind,
        flags: Flags_Flag_i32,
        signature: *const Signature,
        use_counter_name: *mut optional_string,
        body: optional_Statement_ptr,
    ) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::large_temp!(t_3, Signature);
            Callable::ctor(
                this as *mut Callable,
                Declarable::kBuiltin,
                {
                    string::__Cr_ctor_string_ref_c350e(t_1.p(), external_name);
                    t_1.live()
                },
                {
                    string::__Cr_ctor_string_ref_c350e(t_2.p(), readable_name);
                    t_2.live()
                },
                {
                    Signature::torque_ctor_Signature_ref_a3ed6(t_3.p(), signature);
                    t_3.live()
                },
                body,
            );
        }
        *(this as *mut *const rt::Table) = &raw const Builtin_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind_ = kind;
        (*this).flags_ = flags;
        optional_string::__Cr_ctor_optional_string_ref_c1eb7(&raw mut (*this).use_counter_name_, use_counter_name);
    }
}

pub static RuntimeFunction_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque15RuntimeFunctionE", Callable_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeFunction {
    pub base: Callable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeFunction_vtable {
    pub destroy: unsafe fn(*mut RuntimeFunction),
    pub delete: unsafe fn(*mut RuntimeFunction),
    pub type_name: unsafe fn(*const RuntimeFunction) -> *const i8,
    pub ShouldBeInlined: unsafe fn(*const RuntimeFunction, OutputType) -> bool,
    pub CCName: unsafe fn(*mut string, *const RuntimeFunction),
    pub CCDebugName: unsafe fn(*mut string, *const RuntimeFunction),
}

pub static RuntimeFunction_VTABLE: rt::Const<(rt::VTable<RuntimeFunction_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: RuntimeFunction_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: RuntimeFunction_vtable {
        destroy: RuntimeFunction::dtor,
        delete: |p0| unsafe {
            RuntimeFunction::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: RuntimeFunction::type_name,
        ShouldBeInlined: |p0, p1| unsafe { Callable::ShouldBeInlined(p0 as *const Callable, p1) },
        CCName: |p0, p1| unsafe { Callable::CCName(p0, p1 as *const Callable) },
        CCDebugName: |p0, p1| unsafe { Callable::CCDebugName(p0, p1 as *const Callable) },
    },
},));

impl RuntimeFunction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Callable::dtor(this as *mut Callable); }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::IsRuntimeFunction(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"runtime".as_ptr() }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *const string, signature: *const Signature) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::large_temp!(t_3, Signature);
            Callable::ctor(
                this as *mut Callable,
                Declarable::kRuntimeFunction,
                {
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), name);
                    t_1.live()
                },
                {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), name);
                    t_2.live()
                },
                {
                    Signature::torque_ctor_Signature_ref_a3ed6(t_3.p(), signature);
                    t_3.live()
                },
                optional_Statement_ptr::new_nullopt_t(nullopt),
            );
        }
        *(this as *mut *const rt::Table) = &raw const RuntimeFunction_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Intrinsic_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque9IntrinsicE",
    Callable_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intrinsic {
    pub base: Callable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intrinsic_vtable {
    pub destroy: unsafe fn(*mut Intrinsic),
    pub delete: unsafe fn(*mut Intrinsic),
    pub type_name: unsafe fn(*const Intrinsic) -> *const i8,
    pub ShouldBeInlined: unsafe fn(*const Intrinsic, OutputType) -> bool,
    pub CCName: unsafe fn(*mut string, *const Intrinsic),
    pub CCDebugName: unsafe fn(*mut string, *const Intrinsic),
}

pub static Intrinsic_VTABLE: rt::Const<(rt::VTable<Intrinsic_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Intrinsic_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Intrinsic_vtable {
        destroy: Intrinsic::dtor,
        delete: |p0| unsafe {
            Intrinsic::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: Intrinsic::type_name,
        ShouldBeInlined: |p0, p1| unsafe { Callable::ShouldBeInlined(p0 as *const Callable, p1) },
        CCName: |p0, p1| unsafe { Callable::CCName(p0, p1 as *const Callable) },
        CCDebugName: |p0, p1| unsafe { Callable::CCDebugName(p0, p1 as *const Callable) },
    },
},));

impl Intrinsic {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Callable::dtor(this as *mut Callable); }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::IsIntrinsic(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"intrinsic".as_ptr() }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *mut string, signature: *const Signature) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::large_temp!(t_3, Signature);
            Callable::ctor(
                this as *mut Callable,
                Declarable::kIntrinsic,
                {
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), name);
                    t_1.live()
                },
                {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), name);
                    t_2.live()
                },
                {
                    Signature::torque_ctor_Signature_ref_a3ed6(t_3.p(), signature);
                    t_3.live()
                },
                optional_Statement_ptr::new_nullopt_t(nullopt),
            );
        }
        let _part = rt::part(this as *mut Callable);
        *(this as *mut *const rt::Table) = &raw const Intrinsic_VTABLE.0.0.slots as *const rt::Table;
        if (*signature).parameter_types.var_args {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_8d569(
                    c"Varargs are not supported for intrinsics.".as_ptr() as *const [i8; 42],
                );
                return rt::nothing();
            };
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeConstraint {
    pub upper_bound: optional_const_Type_ptr,
}

impl TypeConstraint {
    #[inline]
    pub unsafe fn new() -> Self { Self { upper_bound: optional_const_Type_ptr::new() } }

    #[inline]
    pub unsafe fn Unconstrained() -> Self { Self::new() }

    #[inline]
    pub unsafe fn SubtypeConstraint(upper_bound: *const Type) -> Self {
        let mut result = Self::new();
        result.upper_bound = optional_const_Type_ptr::__Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_13103(upper_bound);
        result
    }
}

pub static GenericDeclarable_const_Type_ptr_f4d5_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17GenericDeclarableIPKNS1_4TypeEPNS1_22GenericTypeDeclarationEEE",
        Declarable_TYPE_INFO.p(),
    ));

pub static GenericDeclarable_Callable_ptr_6e9c_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17GenericDeclarableIPNS1_8CallableEPNS1_26GenericCallableDeclarationEEE",
        Declarable_TYPE_INFO.p(),
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericDeclarable_const_Type_ptr_f4d5 {
    pub base: Declarable,
    pub name_: string,
    pub generic_declaration_: *mut GenericTypeDeclaration,
    pub specializations_: unordered_map_3528,
    pub constraints_: optional_vector_TypeConstraint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericDeclarable_const_Type_ptr_f4d5_vtable {
    pub destroy: unsafe fn(*mut GenericDeclarable_const_Type_ptr_f4d5),
    pub delete: unsafe fn(*mut GenericDeclarable_const_Type_ptr_f4d5),
    pub type_name: unsafe fn(*const GenericDeclarable_const_Type_ptr_f4d5) -> *const i8,
}

impl rt::Destroy for GenericDeclarable_const_Type_ptr_f4d5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenericDeclarable_const_Type_ptr_f4d5) {
        GenericDeclarable_const_Type_ptr_f4d5::dtor(this)
    }
}

pub static GenericDeclarable_const_Type_ptr_f4d5_VTABLE: rt::Const<(
    rt::VTable<GenericDeclarable_const_Type_ptr_f4d5_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GenericDeclarable_const_Type_ptr_f4d5_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: GenericDeclarable_const_Type_ptr_f4d5_vtable {
        destroy: GenericDeclarable_const_Type_ptr_f4d5::dtor,
        delete: |p0| unsafe {
            GenericDeclarable_const_Type_ptr_f4d5::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: |p0| unsafe { Declarable::type_name(p0 as *const Declarable) },
    },
},));

impl GenericDeclarable_const_Type_ptr_f4d5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const GenericDeclarable_const_Type_ptr_f4d5_VTABLE.0.0.slots as *const rt::Table;
        optional_vector_TypeConstraint::dtor(&raw mut (*this).constraints_);
        unordered_map_3528::dtor(&raw mut (*this).specializations_);
        string::dtor(&raw mut (*this).name_);
        Declarable::dtor(this as *mut Declarable);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericDeclarable_Callable_ptr_6e9c {
    pub base: Declarable,
    pub name_: string,
    pub generic_declaration_: *mut GenericCallableDeclaration,
    pub specializations_: unordered_map_2366,
    pub constraints_: optional_vector_TypeConstraint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericDeclarable_Callable_ptr_6e9c_vtable {
    pub destroy: unsafe fn(*mut GenericDeclarable_Callable_ptr_6e9c),
    pub delete: unsafe fn(*mut GenericDeclarable_Callable_ptr_6e9c),
    pub type_name: unsafe fn(*const GenericDeclarable_Callable_ptr_6e9c) -> *const i8,
}

impl rt::Destroy for GenericDeclarable_Callable_ptr_6e9c {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenericDeclarable_Callable_ptr_6e9c) {
        GenericDeclarable_Callable_ptr_6e9c::dtor(this)
    }
}

pub static GenericDeclarable_Callable_ptr_6e9c_VTABLE: rt::Const<(
    rt::VTable<GenericDeclarable_Callable_ptr_6e9c_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GenericDeclarable_Callable_ptr_6e9c_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: GenericDeclarable_Callable_ptr_6e9c_vtable {
        destroy: GenericDeclarable_Callable_ptr_6e9c::dtor,
        delete: |p0| unsafe {
            GenericDeclarable_Callable_ptr_6e9c::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: |p0| unsafe { Declarable::type_name(p0 as *const Declarable) },
    },
},));

impl GenericDeclarable_Callable_ptr_6e9c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const GenericDeclarable_Callable_ptr_6e9c_VTABLE.0.0.slots as *const rt::Table;
        optional_vector_TypeConstraint::dtor(&raw mut (*this).constraints_);
        unordered_map_2366::dtor(&raw mut (*this).specializations_);
        string::dtor(&raw mut (*this).name_);
        Declarable::dtor(this as *mut Declarable);
    }
}

impl GenericDeclarable_const_Type_ptr_f4d5 {
    #[inline]
    pub unsafe fn AddSpecialization(
        this: *mut Self,
        type_arguments: *const vector_const_Type_ptr,
        specialization: *const Type,
    ) {
        {
            let mut violation = rt::room!(optional_string);
            rt::ok!(FindConstraintViolation(&raw mut violation, type_arguments, rt::ok!(Self::Constraints(this))));
            let _violation = rt::guard(&raw mut violation);
            if optional_string::__Cr_to_bool_const_cd2ea(&raw const violation) {
                {
                    rt::temp!(t_1, MessageBuilder);
                    {
                        MessageBuilder::Throw({
                            Error_string_ref(t_1.p(), optional_string::__Cr_op_deref_83742(&raw mut violation));
                            t_1.live()
                        });
                        return rt::nothing();
                    }
                }
            }
        }
        *unordered_map_3528::op_index(&raw mut (*this).specializations_, type_arguments) = specialization;
    }
}

impl GenericDeclarable_Callable_ptr_6e9c {
    #[inline]
    pub unsafe fn AddSpecialization(
        this: *mut Self,
        type_arguments: *const vector_const_Type_ptr,
        specialization: *mut Callable,
    ) {
        {
            let mut violation = rt::room!(optional_string);
            rt::ok!(FindConstraintViolation(&raw mut violation, type_arguments, rt::ok!(Self::Constraints(this))));
            let _violation = rt::guard(&raw mut violation);
            if optional_string::__Cr_to_bool_const_cd2ea(&raw const violation) {
                {
                    rt::temp!(t_1, MessageBuilder);
                    {
                        MessageBuilder::Throw({
                            Error_string_ref(t_1.p(), optional_string::__Cr_op_deref_83742(&raw mut violation));
                            t_1.live()
                        });
                        return rt::nothing();
                    }
                }
            }
        }
        *unordered_map_2366::op_index(&raw mut (*this).specializations_, type_arguments) = specialization;
    }
}

impl GenericDeclarable_const_Type_ptr_f4d5 {
    #[inline]
    pub unsafe fn GetSpecialization(
        this: *const Self,
        type_arguments: *const vector_const_Type_ptr,
    ) -> optional_const_Type_ptr {
        let it = unordered_map_3528::find(&raw const (*this).specializations_, type_arguments);
        if !op_eq___hash_map_const_iterator_f381_ref(it, unordered_map_3528::end(&raw const (*this).specializations_)) {
            return optional_const_Type_ptr::__Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_62f6c((*it.op_arrow()).second);
        }
        optional_const_Type_ptr::new_nullopt_t(nullopt)
    }
}

impl GenericDeclarable_Callable_ptr_6e9c {
    #[inline]
    pub unsafe fn GetSpecialization(
        this: *const Self,
        type_arguments: *const vector_const_Type_ptr,
    ) -> optional_Callable_ptr {
        let it = unordered_map_2366::find(&raw const (*this).specializations_, type_arguments);
        if !op_eq___hash_map_const_iterator_d2b3_ref(it, unordered_map_2366::end(&raw const (*this).specializations_)) {
            return optional_Callable_ptr::new_Callable_ptr_ref_0((*it.op_arrow()).second);
        }
        optional_Callable_ptr::new(nullopt)
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const string { &raw const (*this).name_ }
}

impl GenericDeclarable_const_Type_ptr_f4d5 {
    #[inline]
    pub unsafe fn declaration(this: *const Self) -> *mut TypeDeclaration { (*(*this).generic_declaration_).declaration }
}

impl GenericDeclarable_Callable_ptr_6e9c {
    #[inline]
    pub unsafe fn declaration(this: *const Self) -> *mut CallableDeclaration {
        (*(*this).generic_declaration_).declaration
    }
}

impl GenericDeclarable_const_Type_ptr_f4d5 {
    #[inline]
    pub unsafe fn generic_parameters(this: *const Self) -> *const GenericParameters {
        &raw const (*(*this).generic_declaration_).generic_parameters
    }
}

impl GenericDeclarable_Callable_ptr_6e9c {
    #[inline]
    pub unsafe fn generic_parameters(this: *const Self) -> *const GenericParameters {
        &raw const (*(*this).generic_declaration_).generic_parameters
    }
}

impl GenericDeclarable_const_Type_ptr_f4d5 {
    #[inline]
    pub unsafe fn Constraints(this: *mut Self) -> *const vector_TypeConstraint {
        if !optional_vector_TypeConstraint::to_bool(&raw const (*this).constraints_) {
            {
                rt::temp!(t_1, vector_TypeConstraint);
                optional_vector_TypeConstraint::op_assign_vector_TypeConstraint_0(&raw mut (*this).constraints_, {
                    rt::ok!(ComputeConstraints(
                        t_1.p(),
                        Declarable::ParentScope(this as *const Declarable),
                        Self::generic_parameters(this)
                    ));
                    t_1.live()
                })
            };
        }
        optional_vector_TypeConstraint::op_deref(&raw mut (*this).constraints_)
    }
}

impl GenericDeclarable_Callable_ptr_6e9c {
    #[inline]
    pub unsafe fn Constraints(this: *mut Self) -> *const vector_TypeConstraint {
        if !optional_vector_TypeConstraint::to_bool(&raw const (*this).constraints_) {
            {
                rt::temp!(t_1, vector_TypeConstraint);
                optional_vector_TypeConstraint::op_assign_vector_TypeConstraint_0(&raw mut (*this).constraints_, {
                    rt::ok!(ComputeConstraints(
                        t_1.p(),
                        Declarable::ParentScope(this as *const Declarable),
                        Self::generic_parameters(this)
                    ));
                    t_1.live()
                })
            };
        }
        optional_vector_TypeConstraint::op_deref(&raw mut (*this).constraints_)
    }
}

impl GenericDeclarable_const_Type_ptr_f4d5 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        kind: Declarable_Kind,
        name: *const string,
        generic_declaration: *mut GenericTypeDeclaration,
    ) {
        *(this as *mut Declarable) = Declarable::new(kind);
        (*this).base.vptr = &raw const GenericDeclarable_const_Type_ptr_f4d5_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).name_, name);
        (*this).generic_declaration_ = generic_declaration;
        (*this).specializations_ = unordered_map_3528::new();
        (*this).constraints_ = optional_vector_TypeConstraint::new();
    }
}

impl GenericDeclarable_Callable_ptr_6e9c {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        kind: Declarable_Kind,
        name: *const string,
        generic_declaration: *mut GenericCallableDeclaration,
    ) {
        *(this as *mut Declarable) = Declarable::new(kind);
        (*this).base.vptr = &raw const GenericDeclarable_Callable_ptr_6e9c_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).name_, name);
        (*this).generic_declaration_ = generic_declaration;
        (*this).specializations_ = unordered_map_2366::new();
        (*this).constraints_ = optional_vector_TypeConstraint::new();
    }
}

pub static GenericCallable_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque15GenericCallableE",
        GenericDeclarable_Callable_ptr_6e9c_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericCallable {
    pub base: GenericDeclarable_Callable_ptr_6e9c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericCallable_vtable {
    pub destroy: unsafe fn(*mut GenericCallable),
    pub delete: unsafe fn(*mut GenericCallable),
    pub type_name: unsafe fn(*const GenericCallable) -> *const i8,
}

pub static GenericCallable_VTABLE: rt::Const<(rt::VTable<GenericCallable_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GenericCallable_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: GenericCallable_vtable {
        destroy: GenericCallable::dtor,
        delete: |p0| unsafe {
            GenericCallable::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: GenericCallable::type_name,
    },
},));

impl GenericCallable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        GenericDeclarable_Callable_ptr_6e9c::dtor(this as *mut GenericDeclarable_Callable_ptr_6e9c);
    }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::IsGenericCallable(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"generic_callable".as_ptr() }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *const string, generic_declaration: *mut GenericCallableDeclaration) {
        GenericDeclarable_Callable_ptr_6e9c::ctor(
            this as *mut GenericDeclarable_Callable_ptr_6e9c,
            Declarable::kGenericCallable,
            name,
            generic_declaration,
        );
        (*this).base.base.vptr = &raw const GenericCallable_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static GenericType_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque11GenericTypeE",
        GenericDeclarable_const_Type_ptr_f4d5_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericType {
    pub base: GenericDeclarable_const_Type_ptr_f4d5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericType_vtable {
    pub destroy: unsafe fn(*mut GenericType),
    pub delete: unsafe fn(*mut GenericType),
    pub type_name: unsafe fn(*const GenericType) -> *const i8,
}

pub static GenericType_VTABLE: rt::Const<(rt::VTable<GenericType_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GenericType_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: GenericType_vtable {
        destroy: GenericType::dtor,
        delete: |p0| unsafe {
            GenericType::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: GenericType::type_name,
    },
},));

impl GenericType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        GenericDeclarable_const_Type_ptr_f4d5::dtor(this as *mut GenericDeclarable_const_Type_ptr_f4d5);
    }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::IsGenericType(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"generic_type".as_ptr() }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *const string, generic_declaration: *mut GenericTypeDeclaration) {
        GenericDeclarable_const_Type_ptr_f4d5::ctor(
            this as *mut GenericDeclarable_const_Type_ptr_f4d5,
            Declarable::kGenericType,
            name,
            generic_declaration,
        );
        (*this).base.base.vptr = &raw const GenericType_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypeAlias_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque9TypeAliasE", Declarable_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAlias_vtable {
    pub destroy: unsafe fn(*mut TypeAlias),
    pub delete: unsafe fn(*mut TypeAlias),
    pub type_name: unsafe fn(*const TypeAlias) -> *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAlias {
    pub vptr: *const rt::Table,
    pub kind_: Declarable_Kind,
    pub parent_scope_: *mut Scope,
    pub position_: SourcePosition,
    pub identifier_position_: SourcePosition,
    pub is_user_defined_: bool,
    pub being_resolved_: bool,
    pub delayed_: optional_TypeDeclaration_ptr,
    pub type_: optional_const_Type_ptr,
    pub redeclaration_: bool,
    pub declaration_position_: SourcePosition,
}

pub static TypeAlias_VTABLE: rt::Const<(rt::VTable<TypeAlias_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TypeAlias_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: TypeAlias_vtable {
        destroy: TypeAlias::dtor,
        delete: |p0| unsafe {
            TypeAlias::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_name: TypeAlias::type_name,
    },
},));

impl TypeAlias {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Declarable::dtor(this as *mut Declarable); }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *mut Declarable) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !Declarable::IsTypeAlias(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *mut Declarable) -> *mut Self { declarable as *mut Self }

    #[inline]
    pub unsafe fn type_name(this: *const Self) -> *const i8 { c"type_alias".as_ptr() }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const Type {
        if (*(this as *mut Self)).type_.to_bool() {
            return *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut (*(this as *mut Self)).type_);
        }
        rt::ok!(Self::Resolve(this))
    }

    #[inline]
    pub unsafe fn IsRedeclaration(this: *const Self) -> bool { (*this).redeclaration_ }

    #[inline]
    pub unsafe fn GetDeclarationPosition(this: *const Self) -> SourcePosition { (*this).declaration_position_ }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, type_: *const Type, redeclaration: bool, declaration_position: SourcePosition) {
        *(this as *mut Declarable) = Declarable::new(Declarable::kTypeAlias);
        (*this).vptr = &raw const TypeAlias_VTABLE.0.0.slots as *const rt::Table;
        (*this).being_resolved_ = false;
        (*this).delayed_ = optional_TypeDeclaration_ptr::new();
        (*this).type_ = optional_const_Type_ptr::__Cr_new_Type_ptr_ref_0_Type_ptr_ref_389_13103(type_);
        (*this).redeclaration_ = redeclaration;
        (*this).declaration_position_ = declaration_position;
    }

    #[inline]
    pub unsafe fn ctor_TypeDeclaration_ptr(
        this: *mut Self,
        type_: *mut TypeDeclaration,
        redeclaration: bool,
        declaration_position: SourcePosition,
    ) {
        *(this as *mut Declarable) = Declarable::new(Declarable::kTypeAlias);
        (*this).vptr = &raw const TypeAlias_VTABLE.0.0.slots as *const rt::Table;
        (*this).being_resolved_ = false;
        (*this).delayed_ = optional_TypeDeclaration_ptr::new_TypeDeclaration_ptr_ref_0(type_);
        (*this).type_ = optional_const_Type_ptr::new();
        (*this).redeclaration_ = redeclaration;
        (*this).declaration_position_ = declaration_position;
    }
}
