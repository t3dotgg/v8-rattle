// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/type-visitor.cc, src/torque/type-visitor.h

use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    MaybeSpecializationKey, NULLOPT, OptionalStorageBaseGenericType, OptionalStringBasicString, OptionalUsizeTuple,
    __optional_destruct_base, __optional_storage_base, optional_2, optional_3,
};
use crate::lib::string::{eq, string};
use crate::lib::tuple::{IGNORE_STATIC, __ignore_type, tie_with_2_args};
use crate::lib::vector::{GenericParameters, LabelDeclarationVector, NameVector, TypeVector, VectorTypePtr, vector};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::bitand_4;
use crate::src::base::logging::{UNIMPLEMENTED_CODE_MESSAGE, fatal_no_security_impact};
use crate::src::torque::ast::{
    AbstractTypeDeclaration, AstNodeKind, BasicTypeExpression, BitFieldStructDeclaration, CallableDeclaration,
    ClassDeclaration, Declaration, FunctionTypeExpression, Identifier, IdentifierExpression, IntegerLiteralExpression,
    PrecomputedTypeExpression, StructDeclaration, THIS_PARAMETER_NAME, TorqueMacroDeclaration, TypeAliasDeclaration,
    TypeDeclaration, TypeExpression, UnionTypeExpression, make_node_identifier_str,
};
use crate::src::torque::constants::{ClassFlag, FieldSynchronization, get_non_constexpr_name};
use crate::src::torque::copies::lib::tuple::{TupleUsizeString, get, get_mut_0};
use crate::src::torque::declarable::{
    CurrentScope, GenericType, Method, Namespace, QualifiedName, Scope, SpecializationRequester, TypeAlias, Value,
};
use crate::src::torque::declarations::Declarations;
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition};
use crate::src::torque::type_inference::TypeArgumentInference;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AbstractType, AggregateType, BitField, BitFieldStructType, ClassType, Field, LabelDeclaration, NameAndType,
    ParameterTypes, Signature, StructType, Type, is_allowed_as_bit_field, is_any_unsigned_integer, size_of_,
};
use crate::src::torque::utils::{
    MessageBuilder, ResidueClass, add, error, error_with_2_args, error_with_arg, lint, mul, report_error,
    report_error_3, report_error_4, report_error_i8_2, report_error_with_2_args, report_error_with_arg,
    transform_vector,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeVisitor {
    pub _empty: u8,
}

impl TypeVisitor {
    #[inline]
    pub unsafe fn compute_type_vector(
        ret: Ptr<TypeVector>,
        v: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
    ) {
        *ret.m() = TypeVector::new();
        let _result = rt::guard(ret);
        for t in rt::values(v.begin().__i, v.end().__i) {
            ret.push_back_move_4(rt::ok!(Self::compute_type(t)));
        }
        core::mem::forget(_result);
    }

    pub unsafe fn compute_type_type_declaration(
        decl: Ptr<TypeDeclaration>,
        specialized_from: Ptr<MaybeSpecializationKey>,
        specialization_requester: Ptr<Scope>,
    ) -> Ptr<Type> {
        let requester_position = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get();
        rt::local!(scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        scope.construct(decl.pos.p());
        let _scope = rt::guard(scope);
        let mut current_scope = *ContextualVariable::<CurrentScope, Ptr<Scope>>::get();
        if specialized_from.to_bool() {
            current_scope = TypeOracle::create_generic_type_instantiation_namespace().cast();
            {
                rt::temp!(t, MaybeSpecializationKey);
                rt::temp!(t_2, string);
                rt::temp!(t_3, SpecializationRequester);
                current_scope.set_specialization_requester({
                    t_3.p().construct(requester_position, specialization_requester, {
                        rt::ok!(Type::compute_name(t_2.p(), decl.name.value.p(), {
                            t.p().construct_copy(specialized_from);
                            t.live()
                        }));
                        t_2.live()
                    });
                    t_3.live()
                });
            }
        }
        rt::local!(new_current_scope_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        new_current_scope_scope.construct_3(current_scope);
        let _new_current_scope_scope = rt::guard(new_current_scope_scope);
        if specialized_from.to_bool() {
            let params: Ptr<GenericParameters> = specialized_from.arrow_mut_2().generic.generic_parameters();
            let arg_types_iterator: __wrap_iter<Ptr<Ptr<Type>>> =
                specialized_from.arrow_mut_2().specialized_types.begin_mut();
            for param in rt::values(params.begin().__i, params.end().__i) {
                let alias: Ptr<TypeAlias> =
                    rt::ok!(Declarations::declare_type(param.name, *arg_types_iterator.deref()));
                alias.set_is_user_defined(false);
                arg_types_iterator.post_inc(0);
            }
        }
        match decl.kind {
            AstNodeKind::AbstractTypeDeclaration => {
                return {
                    rt::temp!(t, MaybeSpecializationKey);
                    rt::ok!(Self::compute_type_abstract_type_declaration(
                        AbstractTypeDeclaration::cast(decl.base.base.p()),
                        {
                            t.p().construct_copy(specialized_from);
                            t.live()
                        }
                    ))
                    .cast()
                };
            }
            AstNodeKind::TypeAliasDeclaration => {
                return {
                    rt::temp!(t, MaybeSpecializationKey);
                    rt::ok!(Self::compute_type_type_alias_declaration(
                        TypeAliasDeclaration::cast(decl.base.base.p()),
                        {
                            t.p().construct_copy(specialized_from);
                            t.live()
                        }
                    ))
                };
            }
            AstNodeKind::BitFieldStructDeclaration => {
                return {
                    rt::temp!(t, MaybeSpecializationKey);
                    rt::ok!(Self::compute_type_bit_field_struct_declaration(
                        BitFieldStructDeclaration::cast(decl.base.base.p()),
                        {
                            t.p().construct_copy(specialized_from);
                            t.live()
                        }
                    ))
                    .cast()
                };
            }
            AstNodeKind::ClassDeclaration => {
                return {
                    rt::temp!(t, MaybeSpecializationKey);
                    rt::ok!(Self::compute_type_class_declaration(ClassDeclaration::cast(decl.base.base.p()), {
                        t.p().construct_copy(specialized_from);
                        t.live()
                    }))
                    .cast()
                };
            }
            AstNodeKind::StructDeclaration => {
                return {
                    rt::temp!(t, MaybeSpecializationKey);
                    rt::ok!(Self::compute_type_struct_declaration(StructDeclaration::cast(decl.base.base.p()), {
                        t.p().construct_copy(specialized_from);
                        t.live()
                    }))
                    .cast()
                };
            }
            _ => {
                fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!());
            }
        }
    }

    pub unsafe fn compute_type_type_alias_declaration(
        decl: Ptr<TypeAliasDeclaration>,
        specialized_from: Ptr<MaybeSpecializationKey>,
    ) -> Ptr<Type> {
        let type_: Ptr<Type> = rt::ok!(Self::compute_type(decl.type_));
        type_.add_alias(Ptr::to(&mut rt::scoped(string::new_copy(decl.name.value.p())).0));
        type_
    }
}

pub unsafe fn compute_generates_type(ret: Ptr<string>, opt_gen: Ptr<OptionalStringBasicString>) {
    if !opt_gen.to_bool() {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    *ret.m() = string::new_copy((*opt_gen).deref_mut());
}

impl TypeVisitor {
    pub unsafe fn compute_type_abstract_type_declaration(
        decl: Ptr<AbstractTypeDeclaration>,
        specialized_from: Ptr<MaybeSpecializationKey>,
    ) -> Ptr<AbstractType> {
        rt::local!(generates, string);
        {
            rt::temp!(t, OptionalStringBasicString);
            compute_generates_type(generates, {
                t.p().construct_copy(decl.generates.p());
                t.live()
            });
        }
        let _generates = rt::guard(generates);
        let mut parent_type: Ptr<Type> = Ptr::null();
        if decl.extends.to_bool() {
            parent_type = rt::ok!(Self::compute_type(*decl.extends.deref_mut()));
            if parent_type.is_union_type() {
                // UnionType::is_supertype_of requires that types can only extend from non-
                // union types in order to work correctly.
                {
                    report_error::<Ptr<string>, 7, _, 29>(
                        Ptr::new(rt::literal(b"type \"\0")),
                        decl.name.value.p(),
                        Ptr::new(rt::literal(b"\" cannot extend a type union\0")),
                    );
                    return rt::nothing();
                };
            }
        }
        if decl.is_constexpr() && decl.is_transient() {
            {
                report_error_with_arg::<Ptr<[i8; 55]>, [i8; 55]>(Ptr::new(rt::literal(
                    b"cannot declare a transient type that is also constexpr\0",
                )));
                return rt::nothing();
            };
        }
        let mut non_constexpr_version: Ptr<Type> = Ptr::null();
        if decl.is_constexpr() {
            rt::scoped!(
                QualifiedName,
                non_constexpr_name = {
                    rt::temp!(t, string);
                    QualifiedName::new({
                        get_non_constexpr_name(t.p(), decl.name.value.p());
                        t.live()
                    })
                }
            );
            let type_: optional_2<Ptr<Type>> = rt::ok!(Declarations::try_lookup_type(non_constexpr_name.p()));
            if type_.to_bool() {
                non_constexpr_version = *type_.deref_mut();
            }
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, MaybeSpecializationKey);
            TypeOracle::get_abstract_type(
                parent_type,
                {
                    *t.p().m() = string::new_copy(decl.name.value.p());
                    t.live()
                },
                decl.flags,
                {
                    *t_2.p().m() = string::new_copy(generates);
                    t_2.live()
                },
                non_constexpr_version,
                {
                    t_3.p().construct_copy(specialized_from);
                    t_3.live()
                },
            )
        }
    }
}

pub unsafe fn declare_methods(
    container_type: Ptr<AggregateType>,
    methods: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>,
) {
    for declaration in rt::values(methods.begin().__i, methods.end().__i) {
        rt::local!(pos_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        pos_scope.construct(declaration.pos.p());
        let _pos_scope = rt::guard(pos_scope);
        let method: Ptr<TorqueMacroDeclaration> = TorqueMacroDeclaration::dynamic_cast(declaration.cast());
        rt::local!(signature, Signature);
        rt::ok!(TypeVisitor::make_signature(signature, method.cast()));
        let _signature = rt::guard(signature);
        signature.parameter_names.insert(
            __wrap_iter::<Ptr<Ptr<Identifier>>>::from_ptr(
                signature.parameter_names.begin_mut().add(signature.implicit_count as isize),
            ),
            Ptr::to(&mut make_node_identifier_str(*THIS_PARAMETER_NAME.p())),
        );
        let body = *method.body.deref_mut();
        let method_name = method.name.value.p();
        signature.parameter_types.types.insert(
            __wrap_iter::<Ptr<Ptr<Type>>>::from_ptr(
                signature.parameter_types.types.begin_mut().add(signature.implicit_count as isize),
            ),
            Ptr::to(&mut container_type.cast()),
        );
        let m: Ptr<Method> = {
            rt::temp!(t, Signature);
            rt::ok!(Declarations::create_method(
                container_type,
                method_name,
                {
                    t.p().construct_copy(signature);
                    t.live()
                },
                body
            ))
        };
        m.set_position(method.pos.p());
        m.set_identifier_position(method.name.pos.p());
        if GlobalContext::collect_kythe_data() {
            KytheData::add_function_definition(m.cast());
        }
    }
}

impl TypeVisitor {
    pub unsafe fn compute_type_bit_field_struct_declaration(
        decl: Ptr<BitFieldStructDeclaration>,
        specialized_from: Ptr<MaybeSpecializationKey>,
    ) -> Ptr<BitFieldStructType> {
        rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        position_scope.construct(decl.pos.p());
        let _position_scope = rt::guard(position_scope);
        if OptionalStorageBaseGenericType::has_value(&specialized_from.base) {
            {
                report_error_with_arg::<Ptr<[i8; 48]>, [i8; 48]>(Ptr::new(rt::literal(
                    b"Bitfield struct specialization is not supported\0",
                )));
                return rt::nothing();
            };
        }
        let parent: Ptr<Type> = rt::ok!(Self::compute_type(decl.parent));
        if !rt::ok!(is_any_unsigned_integer(parent)) {
            {
                rt::temp!(t, string);
                {
                    report_error_4::<string, 64, string>(
                        Ptr::new(rt::literal(b"Bitfield struct must extend from an unsigned integer type, not \0")),
                        {
                            rt::ok!(parent.to_string(t.p()));
                            t.live()
                        },
                    );
                    return rt::nothing();
                }
            }
        }
        rt::local!(opt_size, OptionalUsizeTuple);
        rt::ok!(size_of_(opt_size, parent));
        let _opt_size = rt::guard(opt_size);
        if !__optional_storage_base::<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>::has_value(
            &opt_size.base,
        ) {
            {
                rt::temp!(t, string);
                {
                    report_error_3::<string, 42, _, 33, string>(
                        Ptr::new(rt::literal(b"Cannot determine size of bitfield struct \0")),
                        decl.name.value.p(),
                        Ptr::new(rt::literal(b" because of unsized parent type \0")),
                        {
                            rt::ok!(parent.to_string(t.p()));
                            t.live()
                        },
                    );
                    return rt::nothing();
                }
            }
        }
        let size: usize = 8usize.wrapping_mul(*get_mut_0((*opt_size).deref_mut())); // Convert bytes to bits.
        let type_: Ptr<BitFieldStructType> = TypeOracle::get_bit_field_struct_type(parent, decl);
        // Iterate through all of the declared fields, checking their validity and
        // registering them on the newly-constructed BitFieldStructType instance.
        let mut offset: i32 = 0;
        for field in rt::each(decl.fields.begin_mut().__i, decl.fields.end_mut().__i) {
            rt::local!(field_position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            field_position_scope.construct(field.name_and_type.type_.pos.p());
            let _field_position_scope = rt::guard(field_position_scope);
            let field_type: Ptr<Type> = rt::ok!(Self::compute_type(field.name_and_type.type_));
            if !rt::ok!(is_allowed_as_bit_field(field_type)) {
                {
                    report_error_4::<Ptr<string>, 31, _>(
                        Ptr::new(rt::literal(b"Type not allowed as bitfield: \0")),
                        field.name_and_type.name.value.p(),
                    );
                    return rt::nothing();
                };
            }
            // Compute the maximum number of bits that could be used for a field of this
            // type. Booleans are a special case, not included in SizeOf, because their
            // runtime size is 32 bits but they should only occupy 1 bit as a bitfield.
            let field_type_size: usize = if field_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_bool_type())) {
                1
            } else {
                rt::local!(opt_field_type_size, OptionalUsizeTuple);
                rt::ok!(size_of_(opt_field_type_size, field_type));
                let _opt_field_type_size = rt::guard(opt_field_type_size);
                if !__optional_storage_base::<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>::has_value(
                    &opt_field_type_size.base,
                ) {
                    {
                        rt::temp!(t, string);
                        {
                            report_error_4::<string, 23, string>(Ptr::new(rt::literal(b"Size unknown for type \0")), {
                                rt::ok!(field_type.to_string(t.p()));
                                t.live()
                            });
                            return rt::nothing();
                        }
                    }
                }
                8usize.wrapping_mul(*get_mut_0((*opt_field_type_size).deref_mut()))
            };
            if field.num_bits < 1 || field.num_bits as usize > field_type_size {
                {
                    report_error_4::<Ptr<string>, 28, _>(
                        Ptr::new(rt::literal(b"Invalid number of bits for \0")),
                        field.name_and_type.name.value.p(),
                    );
                    return rt::nothing();
                };
            }
            offset = field.offset.value_or(offset.p());
            if offset < 0 || (offset as usize).wrapping_add(field.num_bits as usize) > size {
                {
                    report_error_4::<Ptr<string>, 29, _>(
                        Ptr::new(rt::literal(b"Bitfield outside storage in \0")),
                        decl.name.value.p(),
                    );
                    return rt::nothing();
                };
            }
            type_.register_field(Ptr::to(
                &mut rt::scoped(BitField {
                    pos: field.name_and_type.name.pos,
                    name_and_type: NameAndType {
                        name: string::new_copy(field.name_and_type.name.value.p()),
                        type_: field_type,
                    },
                    offset,
                    num_bits: field.num_bits,
                })
                .0,
            ));
            offset = offset.wrapping_add(field.num_bits);
        }
        type_
    }

    pub unsafe fn compute_type_struct_declaration(
        decl: Ptr<StructDeclaration>,
        specialized_from: Ptr<MaybeSpecializationKey>,
    ) -> Ptr<StructType> {
        let struct_type: Ptr<StructType> = {
            rt::temp!(t, MaybeSpecializationKey);
            rt::ok!(TypeOracle::get_struct_type(decl, {
                t.p().construct_copy(specialized_from);
                t.live()
            }))
        };
        rt::local!(struct_namespace_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        struct_namespace_scope.construct::<Namespace>(struct_type.nspace());
        let _struct_namespace_scope = rt::guard(struct_namespace_scope);
        rt::local!(decl_position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        decl_position_activator.construct(decl.pos.p());
        let _decl_position_activator = rt::guard(decl_position_activator);
        let mut offset: ResidueClass = ResidueClass::new(0, ResidueClass::MAX_MODULUS_LOG2);
        for field in rt::each(decl.fields.begin_mut().__i, decl.fields.end_mut().__i) {
            rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            position_activator.construct(field.name_and_type.type_.pos.p());
            let _position_activator = rt::guard(position_activator);
            let field_type: Ptr<Type> = rt::ok!(Self::compute_type(field.name_and_type.type_));
            if field_type.dyn_is_constexpr() {
                {
                    report_error_i8_2::<15, 27, _>(
                        Ptr::new(rt::literal(b"struct field \"\0")),
                        field.name_and_type.name.value.p(),
                        Ptr::new(rt::literal(b"\" carries constexpr type \"\0")),
                        field_type,
                        Ptr::new(rt::literal(b"\"\0")),
                    );
                    return rt::nothing();
                };
            }
            rt::scoped!(
                Field,
                f = Field {
                    pos: field.name_and_type.name.pos,
                    aggregate: struct_type.cast(),
                    index: optional_3::from_nullopt_t(NULLOPT),
                    name_and_type: NameAndType {
                        name: string::new_copy(field.name_and_type.name.value.p()),
                        type_: field_type
                    },
                    offset: offset.single_value(),
                    custom_weak_marking: false,
                    const_qualified: field.const_qualified,
                    index_is_constant: false,
                    synchronization: FieldSynchronization::None
                }
            );
            rt::local!(optional_size, OptionalUsizeTuple);
            rt::ok!(size_of_(optional_size, f.name_and_type.type_));
            let _optional_size = rt::guard(optional_size);
            struct_type.register_field(Ptr::to(&mut rt::scoped(Field::new_copy(f.p())).0));
            // Offsets are assigned based on an assumption of no space between members.
            // This might lead to invalid alignment in some cases, but most structs are
            // never actually packed in memory together (they just represent a batch of
            // CSA TNode values that should be passed around together). For any struct
            // that is used as a class field, we verify its offsets when setting up the
            // class type.
            if __optional_storage_base::<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>::has_value(
                &optional_size.base,
            ) {
                let mut field_size: usize = 0;
                Ptr::to(&mut tie_with_2_args::<_, __ignore_type>(field_size.p(), IGNORE_STATIC.p()))
                    .assign((*optional_size).deref_mut());
                offset.add_assign(Ptr::to(&mut ResidueClass::new(field_size, ResidueClass::MAX_MODULUS_LOG2)));
            } else {
                // Structs may contain fields that aren't representable in packed form. If
                // so, the offset of subsequent fields are marked as invalid.
                offset = ResidueClass::unknown();
            }
        }
        struct_type
    }

    pub unsafe fn compute_type_class_declaration(
        decl: Ptr<ClassDeclaration>,
        specialized_from: Ptr<MaybeSpecializationKey>,
    ) -> Ptr<ClassType> {
        // TODO(sigurds): Remove this hack by introducing a declarable for classes.
        let alias: Ptr<TypeAlias> = rt::ok!(Declarations::lookup_type_alias(Ptr::to(
            &mut rt::scoped(QualifiedName::new(Ptr::to(&mut rt::scoped(string::new_copy(decl.name.value.p())).0))).0
        )));
        // DCHECK_EQ(*alias->delayed, decl);
        let flags = decl.flags;
        let is_shape = bitand_4(flags, ClassFlag::IsShape).to_mask_type() != 0;
        rt::scoped!(string, generates = string::new_copy(decl.name.value.p()));
        let super_type: Ptr<Type> = rt::ok!(Self::compute_type(decl.super_));
        if is_shape {
            if bitand_4(flags, ClassFlag::Extern).not() {
                {
                    report_error_with_arg::<Ptr<[i8; 56]>, [i8; 56]>(Ptr::new(rt::literal(
                        b"Shapes must be extern, add \"extern\" to the declaration.\0",
                    )));
                    return rt::nothing();
                };
            }
            if bitand_4(flags, ClassFlag::UndefinedLayout).to_mask_type() != 0 {
                {
                    report_error_with_arg::<Ptr<[i8; 36]>, [i8; 36]>(Ptr::new(rt::literal(
                        b"Shapes need to define their layout.\0",
                    )));
                    return rt::nothing();
                };
            }
            let super_class: Ptr<ClassType> = ClassType::dynamic_cast(super_type.cast());
            if super_class.is_null() || !super_class.is_subtype_of(rt::ok!(TypeOracle::get_js_object_type())) {
                {
                    rt::temp!(t, MessageBuilder);
                    {
                        ({
                            rt::ok!(error_with_2_args::<[i8; 37], Type>(
                                t.p(),
                                Ptr::new(rt::literal(b"Shapes need to extend a subclass of \0")),
                                rt::ok!(TypeOracle::get_js_object_type())
                            ));
                            t.live()
                        })
                        .throw();
                        return rt::nothing();
                    }
                }
            }
            // Shapes use their super class in CSA code since they have incomplete
            // support for type-checks on the C++ side.
            generates.assign_str_str_2(super_class.name());
        }
        if super_type != rt::ok!(TypeOracle::get_strong_tagged_type()) {
            let super_class: Ptr<ClassType> = ClassType::dynamic_cast(super_type.cast());
            if super_class.is_null() {
                {
                    report_error::<Ptr<string>, 8, _, 63>(
                        Ptr::new(rt::literal(b"class \"\0")),
                        decl.name.value.p(),
                        Ptr::new(rt::literal(b"\" must extend either StrongTagged or an already declared class\0")),
                    );
                    return rt::nothing();
                };
            }
            if super_class.has_undefined_layout() && bitand_4(flags, ClassFlag::UndefinedLayout).not() {
                {
                    rt::temp!(t, MessageBuilder);
                    ({
                        error::<Ptr<string>, 8, _, 56>(
                            t.p(),
                            Ptr::new(rt::literal(b"Class \"\0")),
                            decl.name.value.p(),
                            Ptr::new(rt::literal(b"\" defines its layout but extends a class which does not\0")),
                        );
                        t.live()
                    })
                    .position(decl.pos);
                }
            }
            if bitand_4(flags, ClassFlag::Export).to_mask_type() != 0
                && !(super_class.should_export() || super_class.is_extern())
            {
                {
                    rt::temp!(t, MessageBuilder);
                    error::<Ptr<Ptr<Identifier>>, 21, _, 49>(
                        t.p(),
                        Ptr::new(rt::literal(b"cannot export class \0")),
                        decl.name.p(),
                        Ptr::new(rt::literal(b" because superclass is neither @export or extern\0")),
                    );
                    t.live();
                }
            }
        }
        if bitand_4(flags, ClassFlag::Export).to_mask_type() != 0
            && bitand_4(flags, ClassFlag::UndefinedLayout).to_mask_type() != 0
        {
            {
                rt::temp!(t, MessageBuilder);
                error::<Ptr<string>, 8, _, 41>(
                    t.p(),
                    Ptr::new(rt::literal(b"Class \"\0")),
                    decl.name.value.p(),
                    Ptr::new(rt::literal(b"\" requires a layout but doesn't have one\0")),
                );
                t.live();
            }
        }
        if bitand_4(flags, ClassFlag::Extern).to_mask_type() != 0 {
            if decl.generates.to_bool() {
                rt::local!(explicit_generates, string);
                {
                    rt::temp!(t, OptionalStringBasicString);
                    compute_generates_type(explicit_generates, {
                        t.p().construct_copy(decl.generates.p());
                        t.live()
                    });
                }
                let _explicit_generates = rt::guard(explicit_generates);
                if eq(explicit_generates, generates.p()) {
                    {
                        rt::temp!(t, MessageBuilder);
                        lint::<42>(
                            t.p(),
                            Ptr::new(rt::literal(b"Unnecessary 'generates' clause for class \0")),
                            decl.name.value.p(),
                        );
                        t.live();
                    }
                }
                generates.assign_str_str_2(explicit_generates);
            }
            if bitand_4(flags, ClassFlag::Export).to_mask_type() != 0 {
                {
                    rt::temp!(t, MessageBuilder);
                    error_with_arg::<Ptr<[i8; 44]>, [i8; 44]>(
                        t.p(),
                        Ptr::new(rt::literal(b"cannot export a class that is marked extern\0")),
                    );
                    t.live();
                }
            }
        } else {
            if decl.generates.to_bool() {
                {
                    report_error_with_arg::<Ptr<[i8; 50]>, [i8; 50]>(Ptr::new(rt::literal(
                        b"Only extern classes can specify a generated type.\0",
                    )));
                    return rt::nothing();
                };
            }
            if super_type != rt::ok!(TypeOracle::get_strong_tagged_type()) {
                if bitand_4(flags, ClassFlag::UndefinedLayout).to_mask_type() != 0 {
                    {
                        rt::temp!(t, MessageBuilder);
                        error_with_arg::<Ptr<[i8; 47]>, [i8; 47]>(
                            t.p(),
                            Ptr::new(rt::literal(b"non-external classes must have defined layouts\0")),
                        );
                        t.live();
                    }
                }
            }
        }
        if bitand_4(flags, ClassFlag::Extern).not()
            && bitand_4(flags, ClassFlag::HasSameInstanceTypeAsParent).to_mask_type() != 0
        {
            {
                rt::temp!(t, MessageBuilder);
                error_with_arg::<Ptr<[i8; 66]>, [i8; 66]>(
                    t.p(),
                    Ptr::new(rt::literal(b"non-extern Torque-defined classes must have unique instance types\0")),
                );
                t.live();
            }
        }
        if bitand_4(flags, ClassFlag::HasSameInstanceTypeAsParent).to_mask_type() != 0
            && !(bitand_4(flags, ClassFlag::DoNotGenerateCast).to_mask_type() != 0
                || bitand_4(flags, ClassFlag::IsShape).to_mask_type() != 0)
        {
            {
                rt::temp!(t, MessageBuilder);
                error_with_arg::<Ptr<[i8; 83]>, [i8; 83]>(
                    t.p(),
                    Ptr::new(rt::literal(
                        b"classes that inherit their instance type must be annotated with @doNotGenerateCast\0",
                    )),
                );
                t.live();
            }
        }
        TypeOracle::get_class_type(super_type, decl.name.value.p(), flags, generates.p(), decl, alias)
    }

    pub unsafe fn compute_type(type_expression: Ptr<TypeExpression>) -> Ptr<Type> {
        let basic: Ptr<BasicTypeExpression> = BasicTypeExpression::dynamic_cast(type_expression.cast());
        if !basic.is_null() {
            rt::scoped!(
                QualifiedName,
                qualified_name = QualifiedName::with_namespace_qualification(
                    Ptr::to(&mut rt::scoped(vector::new_copy_3(basic.namespace_qualification.p())).0),
                    Ptr::to(&mut rt::scoped(string::new_copy(basic.name.value.p())).0)
                )
            );
            let args = basic.generic_arguments.p();
            let type_: Ptr<Type>;
            let pos: SourcePosition;
            if args.empty() {
                let alias: Ptr<TypeAlias> = rt::ok!(Declarations::lookup_type_alias(qualified_name.p()));
                type_ = rt::ok!(alias.type_());
                pos = alias.get_declaration_position();
                if GlobalContext::collect_kythe_data() {
                    if alias.is_user_defined() {
                        KytheData::add_type_use(basic.name.pos, alias.cast());
                    }
                }
            } else {
                let generic_type: Ptr<GenericType> =
                    rt::ok!(Declarations::lookup_unique_generic_type(qualified_name.p()));
                {
                    rt::temp!(t, TypeVector);
                    type_ = rt::ok!(TypeOracle::get_generic_type_instance(generic_type, {
                        rt::ok!(Self::compute_type_vector(t.p(), args));
                        t.live()
                    }));
                }
                pos = generic_type.declaration().name.pos;
                if GlobalContext::collect_kythe_data() {
                    KytheData::add_type_use(basic.name.pos, generic_type.cast());
                }
            }
            if GlobalContext::collect_language_server_data() {
                LanguageServerData::add_definition(type_expression.pos, pos);
            }
            return type_;
        }
        let union_type: Ptr<UnionTypeExpression> = UnionTypeExpression::dynamic_cast(type_expression.cast());
        if !union_type.is_null() {
            return rt::ok!(TypeOracle::get_union_type_type(
                rt::ok!(Self::compute_type(union_type.a)),
                rt::ok!(Self::compute_type(union_type.b))
            ));
        }
        let function_type_exp: Ptr<FunctionTypeExpression> =
            FunctionTypeExpression::dynamic_cast(type_expression.cast());
        if !function_type_exp.is_null() {
            rt::scoped!(TypeVector, argument_types = TypeVector::new());
            for type_exp in
                rt::values(function_type_exp.parameters.begin_mut().__i, function_type_exp.parameters.end_mut().__i)
            {
                argument_types.push_back_move_4(rt::ok!(Self::compute_type(type_exp)));
            }
            return rt::ok!(TypeOracle::get_builtin_pointer_type(
                Ptr::to(&mut rt::scoped(TypeVector::new_move(argument_types.p())).0),
                rt::ok!(Self::compute_type(function_type_exp.return_type))
            ))
            .cast();
        }
        let precomputed: Ptr<PrecomputedTypeExpression> = PrecomputedTypeExpression::cast(type_expression.cast());
        precomputed.type_
    }

    pub unsafe fn make_signature(ret: Ptr<Signature>, declaration: Ptr<CallableDeclaration>) {
        rt::scoped!(LabelDeclarationVector, definition_vector = LabelDeclarationVector::new());
        for label in rt::each(declaration.labels.begin().__i, declaration.labels.end().__i) {
            let mut def = rt::room!(LabelDeclaration);
            def.name = label.name;
            rt::ok!(Self::compute_type_vector(def.types.p(), label.types.p()));
            let _def = rt::guard(def.p());
            definition_vector.push_back_copy_6(def.p());
        }
        rt::scoped!(OptionalStringBasicString, arguments_variable = OptionalStringBasicString::new());
        if declaration.parameters.has_varargs {
            arguments_variable.assign_value_string(declaration.parameters.arguments_variable.p());
        }
        {
            rt::temp!(t, NameVector);
            rt::temp!(t_3, OptionalStringBasicString);
            rt::temp!(t_2, ParameterTypes);
            rt::temp!(t_4, LabelDeclarationVector);
            ret.construct_with_n(
                {
                    *t.p().m() = NameVector::new_copy_2(declaration.parameters.names.p());
                    t.live()
                },
                {
                    t_3.p().construct_copy(arguments_variable.p());
                    t_3.live()
                },
                {
                    let v = t_2.p();
                    rt::ok!(Self::compute_type_vector(v.types.p(), declaration.parameters.types.p()));
                    v.m().var_args = declaration.parameters.has_varargs;
                    t_2.live()
                },
                declaration.parameters.implicit_count,
                rt::ok!(Self::compute_type(declaration.return_type)),
                {
                    *t_4.p().m() = LabelDeclarationVector::new_copy_3(definition_vector.p());
                    t_4.live()
                },
                declaration.transitioning,
            );
        }
        let _result = rt::guard(ret);
        core::mem::forget(_result);
    }

    pub unsafe fn visit_class_fields_and_methods(class_type: Ptr<ClassType>, class_declaration: Ptr<ClassDeclaration>) {
        let super_class: Ptr<ClassType> = class_type.get_super_class();
        let mut class_offset: ResidueClass = ResidueClass::new(0, ResidueClass::MAX_MODULUS_LOG2);
        let mut header_size: usize = 0;
        if !super_class.is_null() {
            class_offset = rt::ok!(super_class.size());
            header_size = rt::ok!(super_class.header_size());
        }
        for field_expression in rt::each(class_declaration.fields.begin().__i, class_declaration.fields.end().__i) {
            rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            position_activator.construct(field_expression.name_and_type.type_.pos.p());
            let _position_activator = rt::guard(position_activator);
            let field_type: Ptr<Type> = rt::ok!(Self::compute_type(field_expression.name_and_type.type_));
            if class_type.is_shape() {
                if !field_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_object_type())) {
                    {
                        report_error_with_2_args::<[i8; 70], _>(
                            Ptr::new(rt::literal(
                                b"in-object properties only support subtypes of Object, but found type \0",
                            )),
                            field_type,
                        );
                        return rt::nothing();
                    };
                }
                if field_expression.custom_weak_marking {
                    {
                        report_error_with_arg::<Ptr<[i8; 51]>, [i8; 51]>(Ptr::new(rt::literal(
                            b"in-object properties cannot use @customWeakMarking\0",
                        )));
                        return rt::nothing();
                    };
                }
            }
            let array_length = field_expression.index;
            let mut index_is_constant = false;
            if array_length.to_bool_2() {
                if !IntegerLiteralExpression::dynamic_cast(array_length.arrow_mut_2().expr.cast()).is_null() {
                    index_is_constant = true;
                } else {
                    let identifier: Ptr<IdentifierExpression> =
                        IdentifierExpression::dynamic_cast(array_length.arrow_mut_2().expr.cast());
                    if !identifier.is_null() {
                        rt::scoped!(
                            QualifiedName,
                            qualified_name = QualifiedName::with_namespace_qualification(
                                Ptr::to(&mut rt::scoped(vector::new_copy_3(identifier.namespace_qualification.p())).0),
                                Ptr::to(&mut rt::scoped(string::new_copy(identifier.name.value.p())).0)
                            )
                        );
                        let mut values = rt::room!(vector<Ptr<Value>, allocator<Ptr<Value>>>);
                        rt::ok!(Declarations::try_lookup_as(values.p(), qualified_name.p()));
                        let _values = rt::guard(values.p());
                        if values.size() == 1
                            && ((*values.index_mut(0)).is_namespace_constant()
                                || (*values.index_mut(0)).is_extern_constant())
                        {
                            index_is_constant = true;
                        }
                    }
                }
            }
            let field: Ptr<Field> = class_type.register_field(Ptr::to(
                &mut rt::scoped(Field {
                    pos: field_expression.name_and_type.name.pos,
                    aggregate: class_type.cast(),
                    index: array_length,
                    name_and_type: NameAndType {
                        name: string::new_copy(field_expression.name_and_type.name.value.p()),
                        type_: field_type,
                    },
                    offset: class_offset.single_value(),
                    custom_weak_marking: field_expression.custom_weak_marking,
                    const_qualified: field_expression.const_qualified,
                    index_is_constant,
                    synchronization: field_expression.synchronization,
                })
                .0,
            ));
            let field_size: ResidueClass = {
                rt::temp!(t, TupleUsizeString);
                ResidueClass::new(
                    *get({
                        rt::ok!(field.get_field_size_information(t.p()));
                        t.live()
                    }),
                    ResidueClass::MAX_MODULUS_LOG2,
                )
            };
            if field.index.to_bool_2() {
                // Validate that a value at any index in a packed array is aligned
                // correctly, since it is possible to define a struct whose size is not a
                // multiple of its alignment.
                rt::ok!(field.validate_alignment(add(
                    class_offset.p(),
                    Ptr::to(&mut mul(field_size.p(), Ptr::to(&mut ResidueClass::unknown())))
                )));
                let literal: Ptr<IntegerLiteralExpression> =
                    IntegerLiteralExpression::dynamic_cast(field.index.arrow().expr.cast());
                if !literal.is_null() {
                    let value: optional_2<usize> = literal.value.try_to::<usize>();
                    if value.to_bool() {
                        field_size.mul_assign(Ptr::to(&mut ResidueClass::new(
                            *value.deref_mut(),
                            ResidueClass::MAX_MODULUS_LOG2,
                        )));
                    } else {
                        {
                            rt::temp!(t, MessageBuilder);
                            ({
                                error_with_arg::<Ptr<[i8; 24]>, [i8; 24]>(
                                    t.p(),
                                    Ptr::new(rt::literal(b"Not a valid field index\0")),
                                );
                                t.live()
                            })
                            .position(field.pos);
                        }
                    }
                } else {
                    field_size.mul_assign(Ptr::to(&mut ResidueClass::unknown()));
                }
            }
            rt::ok!(field.validate_alignment(class_offset));
            class_offset.add_assign(field_size.p());
            // In-object properties are not considered part of the header.
            if class_offset.single_value().to_bool() && !class_type.is_shape() {
                header_size = *(*Ptr::to(&mut class_offset.single_value())).deref_move();
            }
            if !field.index.to_bool_2() && !class_offset.single_value().to_bool() {
                {
                    rt::temp!(t, MessageBuilder);
                    ({
                        error_with_arg::<Ptr<[i8; 51]>, [i8; 51]>(
                            t.p(),
                            Ptr::new(rt::literal(b"Indexed fields have to be at the end of the object\0")),
                        );
                        t.live()
                    })
                    .position(field.pos);
                }
            }
        }
        rt::dcheck!(header_size > 0);
        class_type.m().header_size = header_size;
        class_type.m().size = class_offset;
        rt::ok!(class_type.generate_accessors());
        rt::ok!(declare_methods(class_type.cast(), class_declaration.methods.p()));
    }

    pub unsafe fn visit_struct_methods(struct_type: Ptr<StructType>, struct_declaration: Ptr<StructDeclaration>) {
        rt::ok!(declare_methods(struct_type.cast(), struct_declaration.methods.p()));
    }

    /// Can return either StructType or BitFieldStructType, since they can both be
    /// used in struct expressions like `MyStruct{ a: 0, b: foo }`
    pub unsafe fn compute_type_for_struct_expression(
        type_expression: Ptr<TypeExpression>,
        term_argument_types: Ptr<TypeVector>,
    ) -> Ptr<Type> {
        let basic: Ptr<BasicTypeExpression> = BasicTypeExpression::dynamic_cast(type_expression.cast());
        if basic.is_null() {
            {
                report_error_with_arg::<Ptr<[i8; 51]>, [i8; 51]>(Ptr::new(rt::literal(
                    b"expected basic type expression referring to struct\0",
                )));
                return rt::nothing();
            };
        }
        rt::scoped!(
            QualifiedName,
            qualified_name = QualifiedName::with_namespace_qualification(
                Ptr::to(&mut rt::scoped(vector::new_copy_3(basic.namespace_qualification.p())).0),
                Ptr::to(&mut rt::scoped(string::new_copy(basic.name.value.p())).0)
            )
        );
        let maybe_generic_type: optional_2<Ptr<GenericType>> =
            rt::ok!(Declarations::try_lookup_generic_type(qualified_name.p()));
        let decl: Ptr<StructDeclaration> = if maybe_generic_type.to_bool() {
            StructDeclaration::dynamic_cast((*maybe_generic_type.deref_mut()).declaration().base.base.p())
        } else {
            Ptr::null()
        };
        // Compute types of non-generic structs as usual
        if !(maybe_generic_type.to_bool() && !decl.is_null()) {
            let type_: Ptr<Type> = rt::ok!(Self::compute_type(type_expression));
            if !type_.is_struct_type() && !type_.is_bit_field_struct_type() {
                {
                    report_error_with_2_args::<_, [i8; 55]>(
                        type_,
                        Ptr::new(rt::literal(b" is not a struct or bitfield struct, but used like one\0")),
                    );
                    return rt::nothing();
                };
            }
            return type_;
        }
        let generic_type = *maybe_generic_type.deref_mut();
        let mut explicit_type_arguments = rt::room!(TypeVector);
        rt::ok!(Self::compute_type_vector(explicit_type_arguments.p(), basic.generic_arguments.p()));
        let _explicit_type_arguments = rt::guard(explicit_type_arguments.p());
        rt::scoped!(
            vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
            term_parameters = vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()
        );
        let fields = decl.fields.p();
        term_parameters.reserve_3(fields.size());
        for field in rt::each(fields.begin_mut().__i, fields.end_mut().__i) {
            term_parameters.push_back_copy_4(field.name_and_type.type_);
        }
        rt::local!(generic_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        generic_scope.construct_3(generic_type.parent_scope());
        let _generic_scope = rt::guard(generic_scope);
        rt::local!(inference, TypeArgumentInference);
        {
            rt::temp!(t, VectorTypePtr);
            rt::ok!(inference.construct(
                generic_type.generic_parameters(),
                explicit_type_arguments.p(),
                term_parameters.p(),
                {
                    transform_vector(t.p(), term_argument_types);
                    t.live()
                }
            ));
        }
        let _inference = rt::guard(inference);
        if inference.has_failed() {
            {
                report_error_3::<Ptr<string>, 43, _, 18, string>(
                    Ptr::new(rt::literal(b"failed to infer type arguments for struct \0")),
                    basic.name.p(),
                    Ptr::new(rt::literal(b" initialization: \0")),
                    inference.get_failure_reason(),
                );
                return rt::nothing();
            };
        }
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::add_definition(type_expression.pos, generic_type.declaration().name.pos);
        }
        {
            rt::temp!(t, TypeVector);
            StructType::cast(
                rt::ok!(TypeOracle::get_generic_type_instance(generic_type, {
                    inference.get_result(t.p());
                    t.live()
                }))
                .cast(),
            )
            .cast()
        }
    }
}
