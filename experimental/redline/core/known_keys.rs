// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/known_keys.cc

use crate::experimental::redline::core_::builder::{Builder, KnownKey, js_type};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    AssignOp, AssignmentExpression, ClassBody, ClassData, ClassDeclaration, ClassExpression, Expression,
    ExpressionStatement, FunctionData, FunctionDeclaration, FunctionExpression, Identifier, MemberExpression,
    MethodDefinition, MethodKind, NewExpression, NumericLiteral, ObjectExpression, Property, PropertyDefinition,
    PropertyKind, RestElement, Statement, StringLiteral, ThisExpression, VariableDeclarator,
};
use crate::experimental::redline::fast::scope::Binding;
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;
use crate::third_party::libc__::src::src::string::to_string_isize;
use rt::{Place as _, Ptr, Text as _};

pub static KNOWN_KEYS_MAX_CLASS_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_known_keys_max_class_depth() {
    KNOWN_KEYS_MAX_CLASS_DEPTH.p().construct(
        string_view::of(c"codegen.known_keys.max_class_depth"),
        8.0,
        0.0,
        64.0,
        string_view::of(c"most superclasses whose members count as known keys of a class and of its instances"),
    );
}

/// The number of parameters before a rest parameter.
pub unsafe fn arity(fn_: Ptr<FunctionData>) -> i32 {
    if fn_.is_null() {
        return -1;
    }
    let mut n: i32 = 0;
    let begin = fn_.params.begin();
    let end = fn_.params.end();
    while !eq_wrap_iter(begin, end) {
        let param = *begin.deref();
        if param.is::<{ RestElement::KIND as u8 }>() {
            break;
        }
        n = n.wrapping_add(1);
        begin.inc();
    }
    n
}

/// Adds the keys of the `this.<name> = value` statements at the top level of
/// the body of `fn`.
pub unsafe fn add_this_stores(
    tree: Ptr<Tree>,
    fn_: Ptr<FunctionData>,
    on_instance: bool,
    keys: Ptr<vector<KnownKey, allocator<KnownKey>>>,
) {
    if fn_.is_null() || fn_.body.is_null() {
        return;
    }
    let begin = fn_.body.body.begin_mut();
    let end = fn_.body.body.end_mut();
    while !eq_wrap_iter(begin, end) {
        'next: {
            let statement = *begin.deref();
            let expression = statement.as_::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>();
            if expression.is_null() {
                break 'next;
            }
            let assign = expression.expression.as_mut::<AssignmentExpression, { AssignmentExpression::KIND as u8 }>();
            if assign.is_null() || !matches!(assign.op, AssignOp::Assign) {
                break 'next;
            }
            let member = assign.left.as_mut::<MemberExpression, { MemberExpression::KIND as u8 }>();
            if member.is_null() || !member.object.is::<{ ThisExpression::KIND as u8 }>() {
                break 'next;
            }
            let name = key_name(tree, member.property, member.computed);
            if !name.empty() {
                add_known_key(
                    keys,
                    Ptr::to(&mut KnownKey { name, type_: Builder::guess_type(assign.right), arity: -1, on_instance }),
                );
            }
        }
        begin.inc();
    }
}

/// The class that `binding` names, or nullptr.
pub unsafe fn class_of_binding(binding: Ptr<Binding>) -> Ptr<ClassData> {
    let declaration = binding.declaration;
    if declaration.is_null() {
        return Ptr::null();
    }
    let cls = declaration.as_mut::<ClassDeclaration, { ClassDeclaration::KIND as u8 }>();
    if !cls.is_null() {
        return if cls.is_null() { Ptr::null() } else { cls.cast::<u8>().add(size_of::<Statement>()).cast() };
    }
    let cls = declaration.as_mut::<ClassExpression, { ClassExpression::KIND as u8 }>();
    if !cls.is_null() {
        return if cls.is_null() { Ptr::null() } else { cls.cast::<u8>().add(size_of::<Expression>()).cast() };
    }
    let declarator = declaration.as_mut::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>();
    if !declarator.is_null() {
        if declarator.target == binding.identifier.cast() && !declarator.init.is_null() {
            let p_ = declarator.init.as_mut::<ClassExpression, { ClassExpression::KIND as u8 }>();
            return if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Expression>()).cast() };
        }
    }
    Ptr::null()
}

/// Adds the keys of `cls` and of its superclasses that the program declares.
/// The keys of a subclass replace the keys of its superclasses.
pub unsafe fn add_class_chain_keys(
    builder: Ptr<Builder>,
    mut cls: Ptr<ClassData>,
    keys: Ptr<vector<KnownKey, allocator<KnownKey>>>,
) {
    let mut depth: i32 = 0;
    while !cls.is_null() && depth <= KNOWN_KEYS_MAX_CLASS_DEPTH.p().as_int() {
        {
            rt::scoped!(vector<KnownKey, allocator<KnownKey>>, own = vector::<KnownKey, allocator<KnownKey>>::new());
            add_class_keys(builder.tree(), cls.body, own.p());
            for key in rt::each(own.begin_mut().__i, own.end_mut().__i) {
                let mut shadowed = false;
                for known in rt::each(keys.begin_mut().__i, keys.end_mut().__i) {
                    shadowed = shadowed || (eq(known.name, key.name) && known.on_instance == key.on_instance);
                }
                if !shadowed {
                    keys.push_back_copy_3(key);
                }
            }
            let super_name: Ptr<Identifier> = if !cls.super_class.is_null() {
                cls.super_class.as_mut::<Identifier, { Identifier::KIND as u8 }>()
            } else {
                Ptr::null()
            };
            let super_binding: Ptr<Binding> =
                if !super_name.is_null() { builder.scopes().binding_of(super_name) } else { Ptr::null() };
            cls = if !super_binding.is_null() { class_of_binding(super_binding) } else { Ptr::null() };
        }
        depth = depth.wrapping_add(1);
    }
}

// The property keys that the program text gives a value: the keys of an
// object literal, the members of a class and the stores `x.p = v`. The
// Builder derives BindingInfo::keys with these functions, and generators
// record the keys of the values that they declare.

/// The name of a property key that is not computed or that is a literal: an
/// identifier, a string or an integer. Empty for other keys, for example
/// private names. Interns the name in `tree`.
pub unsafe fn key_name(tree: Ptr<Tree>, key: Ptr<Expression>, computed: bool) -> string_view {
    if key.is_null() {
        return string_view::new();
    }
    let id = key.as_::<Identifier, { Identifier::KIND as u8 }>();
    if !id.is_null() {
        return if computed { string_view::new() } else { id.name };
    }
    let text = key.as_::<StringLiteral, { StringLiteral::KIND as u8 }>();
    if !text.is_null() {
        return tree.intern(text.value.to_basic_string_view());
    }
    let number = key.as_::<NumericLiteral, { NumericLiteral::KIND as u8 }>();
    if !number.is_null() {
        let value = number.value;
        // Integers only: they are the names that the printer and the parser
        // agree on without a number-to-string conversion.
        if value >= 0.0 && value < 1e15 && value == rt::math::floor(value) {
            rt::temp!(t, string);
            return tree.intern(
                ({
                    to_string_isize(t.p().raw(), rt::f64_to_isize(value));
                    t.live()
                })
                .to_basic_string_view(),
            );
        }
    }
    string_view::new()
}

/// Adds `key` to `keys`. A key that is already there takes the type of the
/// later fact: the type of the last store is the type of the property.
pub unsafe fn add_known_key(keys: Ptr<vector<KnownKey, allocator<KnownKey>>>, key: Ptr<KnownKey>) {
    for known in rt::each(keys.begin_mut().__i, keys.end_mut().__i) {
        if eq(known.name, key.name) && known.on_instance == key.on_instance {
            known.m().type_ = key.type_;
            known.m().arity = key.arity;
            return;
        }
    }
    keys.push_back_copy_3(key);
}

/// Adds the keys of an object literal.
pub unsafe fn add_object_literal_keys(
    tree: Ptr<Tree>,
    object: Ptr<ObjectExpression>,
    keys: Ptr<vector<KnownKey, allocator<KnownKey>>>,
) {
    let begin = object.properties.begin();
    let end = object.properties.end();
    while !eq_wrap_iter(begin, end) {
        'next: {
            let node = *begin.deref();
            let property = node.as_::<Property, { Property::KIND as u8 }>();
            if property.is_null() {
                // a spread
                break 'next;
            }
            let name = key_name(tree, property.key, property.computed);
            // `__proto__: v` sets the prototype and makes no property.
            if name.empty() || (eq(name, string_view::of(c"__proto__")) && !property.computed) {
                break 'next;
            }
            if property.method {
                let p_ = property.value.as_mut::<FunctionExpression, { FunctionExpression::KIND as u8 }>();
                add_known_key(
                    keys,
                    Ptr::to(&mut KnownKey {
                        name,
                        type_: js_type::FUNCTION,
                        arity: arity(if p_.is_null() {
                            Ptr::null()
                        } else {
                            p_.cast::<u8>().add(size_of::<Expression>()).cast()
                        }),
                        on_instance: false,
                    }),
                );
            } else if !matches!(property.property_kind, PropertyKind::Init) {
                add_known_key(
                    keys,
                    Ptr::to(&mut KnownKey { name, type_: js_type::UNKNOWN, arity: -1, on_instance: false }),
                );
            } else {
                add_known_key(
                    keys,
                    Ptr::to(&mut KnownKey {
                        name,
                        type_: Builder::guess_type(property.value),
                        arity: -1,
                        on_instance: false,
                    }),
                );
            }
        }
        begin.inc();
    }
}

/// Adds the public keys of a class: static keys, and the keys of its
/// instances (on_instance), with the `this.x = v` stores of its constructor.
pub unsafe fn add_class_keys(tree: Ptr<Tree>, body: Ptr<ClassBody>, keys: Ptr<vector<KnownKey, allocator<KnownKey>>>) {
    let begin = body.members.begin();
    let end = body.members.end();
    while !eq_wrap_iter(begin, end) {
        'next: {
            let member = *begin.deref();
            let field = member.as_::<PropertyDefinition, { PropertyDefinition::KIND as u8 }>();
            if !field.is_null() {
                let name = key_name(tree, field.key, field.computed);
                if !name.empty() {
                    // A field without an initializer holds undefined.
                    add_known_key(
                        keys,
                        Ptr::to(&mut KnownKey {
                            name,
                            type_: if !field.value.is_null() {
                                Builder::guess_type(field.value)
                            } else {
                                js_type::NULLISH
                            },
                            arity: -1,
                            on_instance: !field.is_static,
                        }),
                    );
                }
                break 'next;
            }
            let method = member.as_::<MethodDefinition, { MethodDefinition::KIND as u8 }>();
            if method.is_null() {
                // a static block
                break 'next;
            }
            if matches!(method.method_kind, MethodKind::Constructor) {
                add_this_stores(
                    tree,
                    if method.value.is_null() {
                        Ptr::null()
                    } else {
                        method.value.cast::<u8>().add(size_of::<Expression>()).cast()
                    },
                    true,
                    keys,
                );
                break 'next;
            }
            let name = key_name(tree, method.key, method.computed);
            if name.empty() {
                break 'next;
            }
            if matches!(method.method_kind, MethodKind::Method) {
                add_known_key(
                    keys,
                    Ptr::to(&mut KnownKey {
                        name,
                        type_: js_type::FUNCTION,
                        arity: arity(if method.value.is_null() {
                            Ptr::null()
                        } else {
                            method.value.cast::<u8>().add(size_of::<Expression>()).cast()
                        }),
                        on_instance: !method.is_static,
                    }),
                );
            } else {
                add_known_key(
                    keys,
                    Ptr::to(&mut KnownKey { name, type_: js_type::UNKNOWN, arity: -1, on_instance: !method.is_static }),
                );
            }
        }
        begin.inc();
    }
}

/// Adds to `keys` the keys of the instances of a class. These are the keys
/// of `class_keys` that are on_instance. The copies are not on_instance.
pub unsafe fn add_instance_keys(
    class_keys: Ptr<vector<KnownKey, allocator<KnownKey>>>,
    keys: Ptr<vector<KnownKey, allocator<KnownKey>>>,
) {
    for key in rt::each(class_keys.begin().__i, class_keys.end().__i) {
        if key.on_instance {
            let mut own = *key;
            own.on_instance = false;
            add_known_key(keys, own.p());
        }
    }
}

/// The keys of the value of `binding`, derived from the program text. They
/// come from its initializer (an object literal, a class or `new C(...)` of
/// a known class) and from the stores `binding.p = v`.
pub unsafe fn derive_known_keys(
    builder: Ptr<Builder>,
    binding: Ptr<Binding>,
    keys: Ptr<vector<KnownKey, allocator<KnownKey>>>,
) {
    let tree = builder.tree();
    let cls = class_of_binding(binding);
    if !cls.is_null() {
        add_class_chain_keys(builder, cls, keys);
    } else if !binding.declaration.is_null() {
        let declarator = binding.declaration.as_mut::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>();
        let init: Ptr<Expression> = if !declarator.is_null() && declarator.target == binding.identifier.cast() {
            declarator.init
        } else {
            Ptr::null()
        };
        if !init.is_null() {
            let object = init.as_::<ObjectExpression, { ObjectExpression::KIND as u8 }>();
            if !object.is_null() {
                add_object_literal_keys(tree, object, keys);
            } else {
                let construct = init.as_::<NewExpression, { NewExpression::KIND as u8 }>();
                if !construct.is_null() {
                    let callee = construct.callee.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                    let target: Ptr<Binding> =
                        if !callee.is_null() { builder.scopes().binding_of(callee) } else { Ptr::null() };
                    if !target.is_null() {
                        let target_class = class_of_binding(target);
                        if !target_class.is_null() {
                            rt::scoped!(vector<KnownKey, allocator<KnownKey>>, class_keys = vector::<KnownKey, allocator<KnownKey>>::new());
                            add_class_chain_keys(builder, target_class, class_keys.p());
                            add_instance_keys(class_keys.p(), keys);
                        } else if !target.declaration.is_null() {
                            // A constructor function: its `this.x = v` stores.
                            let p_ =
                                target.declaration.as_mut::<FunctionDeclaration, { FunctionDeclaration::KIND as u8 }>();
                            add_this_stores(
                                tree,
                                if p_.is_null() {
                                    Ptr::null()
                                } else {
                                    p_.cast::<u8>().add(size_of::<Statement>()).cast()
                                },
                                false,
                                keys,
                            );
                        }
                    }
                }
            }
        }
    }
    // The stores `binding.p = v` anywhere in the program.
    for reference in rt::values(binding.references.begin().__i, binding.references.end().__i) {
        let parent = builder.parent_of(reference.base.base.p());
        let member: Ptr<MemberExpression> = if !parent.is_null() {
            parent.as_mut::<MemberExpression, { MemberExpression::KIND as u8 }>()
        } else {
            Ptr::null()
        };
        if member.is_null() || member.object != reference.cast() {
            continue;
        }
        let grandparent = builder.parent_of(member.cast());
        let assign: Ptr<AssignmentExpression> = if !grandparent.is_null() {
            grandparent.as_mut::<AssignmentExpression, { AssignmentExpression::KIND as u8 }>()
        } else {
            Ptr::null()
        };
        if assign.is_null() || assign.left != member.cast() {
            continue;
        }
        let name = key_name(tree, member.property, member.computed);
        if !name.empty() {
            add_known_key(
                keys,
                Ptr::to(&mut KnownKey {
                    name,
                    type_: if matches!(assign.op, AssignOp::Assign) {
                        Builder::guess_type(assign.right)
                    } else {
                        js_type::UNKNOWN
                    },
                    arity: -1,
                    on_instance: false,
                }),
            );
        }
    }
}
