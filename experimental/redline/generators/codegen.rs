// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/codegen.cc, experimental/redline/generators/codegen.h

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    array, arrow, arrow_expr, assign, bigint, binary, bool_, call, call_method, cond, declare, expr_stmt, function, id,
    index, let_, logical, make, member, null, num, object, prop, prop_expression, regexp, return_, spread, str_, this_,
    try_, unary, undefined, update, with_default,
};
use crate::experimental::redline::core_::builder::{BindingInfo, Builder, JsType, Variable, js_type};
use crate::experimental::redline::core_::environment::{ArgSpec, BuiltinFunction, BuiltinGlobal, Environment};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    ArrayExpression, AssignOp, BinaryOp, CallExpression, Expression, Identifier, LogicalOp, NewExpression, Node,
    NumericLiteral, ObjectExpression, Statement, StringLiteral, UnaryExpression, UnaryOp, UpdateOp, VariableKind, walk,
};
use crate::experimental::redline::fast::scope::{Binding, BindingKind, ScopeKind};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::members;
use crate::experimental::redline::generators::generator::GenContext;
use crate::experimental::redline::generators::members::{
    LiteralMemberSettings, literal_method, literal_prototype, random_known_key, random_member_property_name,
    record_declared_keys,
};
use crate::experimental::redline::generators::shapes_generators::any_iterable;
use crate::experimental::redline::generators::values_generators::maybe_special_value;
use crate::imports::strtod;
use crate::lib::algorithm::reverse;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::string::{add_str, add_string, eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::StringHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne_const_iterator_2, raw_hash_set_2};
use crate::third_party::libc__::src::src::string::{to_string, to_string_isize, to_string_usize};
use rt::{Place as _, Ptr, Text as _};

/// Expression and small-statement synthesis shared by all generators and by
/// the expression-level mutators. Everything is typed only by the coarse
/// JsType guesses; the V8 parser remains the validity oracle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGen {
    pub ctx: Ptr<GenContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExprDepthGuard {
    pub depth: Ptr<i32>,
}

impl ExprDepthGuard {
    #[inline]
    pub unsafe fn new(c: Ptr<GenContext>) -> Self {
        let this = Self { depth: c.expr_depth.p() };
        *this.depth.m() = (*this.depth).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { *self.depth.m() = (*self.depth).wrapping_sub(1); }
}

impl rt::Destroy for ExprDepthGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExprDepthGuard) { ExprDepthGuard::destroy(&*this) }
}

impl CodeGen {
    #[inline]
    pub unsafe fn new(ctx: Ptr<GenContext>) -> Self { Self { ctx } }

    #[inline]
    pub unsafe fn ctx(&self) -> Ptr<GenContext> { self.ctx }

    #[inline]
    pub unsafe fn tree(&self) -> Ptr<Tree> { self.ctx.tree() }

    #[inline]
    pub unsafe fn rng(&self) -> Ptr<Random> { self.ctx.rng() }

    #[inline]
    pub unsafe fn env(&self) -> Ptr<Environment> { self.ctx.env }

    /// Wraps an expression in a statement.
    #[inline]
    pub unsafe fn stmt(&self, e: Ptr<Expression>) -> Ptr<Statement> { expr_stmt(self.tree(), e).cast() }
}

pub unsafe fn is_identifier_start(c: i8) -> bool {
    (c >= b'a' as i8 && c <= b'z' as i8) || (c >= b'A' as i8 && c <= b'Z' as i8) || c as u8 == b'_' || c as u8 == b'$'
}

pub unsafe fn is_identifier_part(c: i8) -> bool { is_identifier_start(c) || (c >= b'0' as i8 && c <= b'9' as i8) }

/// Types for which a literal can be synthesized directly.
pub unsafe fn random_literal_type(rng: Ptr<Random>) -> JsType {
    *RANDOM_LITERAL_TYPE_TYPES
        .p()
        .cast::<JsType>()
        .add(rng.index(rt::len(RANDOM_LITERAL_TYPE_TYPES.p()) / size_of::<JsType>()))
}

pub static RANDOM_LITERAL_TYPE_TYPES: rt::Const<[JsType; 11]> = rt::Const::new([
    js_type::NUMBER,
    js_type::NUMBER,
    js_type::NUMBER,
    js_type::STRING,
    js_type::STRING,
    js_type::BOOLEAN,
    js_type::BIGINT,
    js_type::REGEXP,
    js_type::NULLISH,
    js_type::ARRAY,
    js_type::OBJECT,
]);

/// True for names usable as `obj.name` without quoting.
pub unsafe fn is_identifier_name(name: string_view) -> bool {
    if name.empty() || !is_identifier_start(*name.index(0)) {
        return false;
    }
    for c in rt::values(name.begin().__i, name.end().__i) {
        if !is_identifier_part(c) {
            return false;
        }
    }
    true
}

impl GenContext {
    // --- GenContext
    // ----------------------------------------------------------------

    /// A context for code nested inside a function-like node generated at
    /// this position.
    pub unsafe fn nested(&self, ret: Ptr<Self>, is_function: bool, is_arrow: bool, is_async: bool, is_generator: bool) {
        ret.construct(self.builder, self.generators, self.env);
        let _nested = rt::guard(ret);
        ret.m().slot = self.slot;
        ret.syntax.assign(self.syntax.p());
        ret.visible.assign_value_vector_4::<33>(self.visible.p());
        ret.m().depth = self.depth.wrapping_add(1);
        ret.m().max_depth = self.max_depth;
        ret.m().expr_depth = self.expr_depth;
        ret.m().out = Ptr::null();
        if is_function {
            ret.m().syntax.in_function = true;
            ret.m().syntax.in_async = is_async;
            ret.m().syntax.in_generator = is_generator;
            ret.m().syntax.in_loop = false;
            ret.m().syntax.in_switch = false;
            ret.syntax.labels.clear();
            ret.syntax.loop_labels.clear();
            if !is_arrow {
                ret.m().syntax.in_method = false;
                ret.m().syntax.in_constructor = false;
                ret.m().syntax.has_super_class = false;
                ret.m().syntax.in_static_block = false;
                ret.m().syntax.in_class_field = false;
                ret.m().syntax.static_member = false;
                ret.m().syntax.class_this = false;
                ret.m().syntax.has_this = true;
                ret.m().syntax.has_arguments = true;
            }
        }
        core::mem::forget(_nested);
    }

    /// A context for a loop/switch/block body at this position.
    pub unsafe fn inner(&self, ret: Ptr<Self>, in_loop: bool, in_switch: bool) {
        ret.construct(self.builder, self.generators, self.env);
        let _inner = rt::guard(ret);
        ret.m().slot = self.slot;
        ret.syntax.assign(self.syntax.p());
        ret.visible.assign_value_vector_4::<33>(self.visible.p());
        ret.m().depth = self.depth.wrapping_add(1);
        ret.m().max_depth = self.max_depth;
        ret.m().expr_depth = self.expr_depth;
        ret.m().out = Ptr::null();
        ret.m().cannot_throw = self.cannot_throw; // the inner block runs here too
        if in_loop {
            ret.m().syntax.in_loop = true;
        }
        if in_switch {
            ret.m().syntax.in_switch = true;
        }
        core::mem::forget(_inner);
    }
}

// --- leaves
// --------------------------------------------------------------------

pub static LITERAL_SMALL_INT_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_small_int_max() {
    LITERAL_SMALL_INT_MAX.p().construct(
        string_view::of(c"codegen.literal.small_int_max"),
        1e01,
        0.0,
        1024.0,
        string_view::of(c"largest value of a small random integer literal (0..max)"),
    );
}

pub static LITERAL_MEDIUM_INT_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_medium_int_min() {
    LITERAL_MEDIUM_INT_MIN.p().construct(
        string_view::of(c"codegen.literal.medium_int_min"),
        -5.0,
        -1024.0,
        1024.0,
        string_view::of(c"smallest value of a medium random integer literal"),
    );
}

pub static LITERAL_MEDIUM_INT_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_medium_int_max() {
    LITERAL_MEDIUM_INT_MAX.p().construct(
        string_view::of(c"codegen.literal.medium_int_max"),
        1e02,
        -1024.0,
        1024.0,
        string_view::of(c"largest value of a medium random integer literal"),
    );
}

pub static LITERAL_LARGE_INT_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_large_int_max() {
    LITERAL_LARGE_INT_MAX.p().construct(
        string_view::of(c"codegen.literal.large_int_max"),
        (1i32 << 16) as f64,
        0.0,
        (1i32 << 30) as f64,
        string_view::of(c"largest value of a large random integer literal (0..max)"),
    );
}

impl CodeGen {
    /// small or interesting integer
    pub unsafe fn integer(&self) -> Ptr<Expression> {
        let r = self.rng();
        match r.index(4) {
            0 => num(self.tree(), r.range(0, LITERAL_SMALL_INT_MAX.p().as_int() as isize) as f64).cast(),
            1 => num(
                self.tree(),
                r.range(LITERAL_MEDIUM_INT_MIN.p().as_int() as isize, LITERAL_MEDIUM_INT_MAX.p().as_int() as isize)
                    as f64,
            )
            .cast(),
            2 => {
                let mut v = *r.pick(self.env().numbers());
                if v != v || v != rt::f64_to_isize(v) as f64 {
                    v = 1.0;
                }
                num(self.tree(), v).cast()
            }
            _ => num(self.tree(), r.range(0, LITERAL_LARGE_INT_MAX.p().as_int() as isize) as f64).cast(),
        }
    }
}

pub static LITERAL_FRACTION_MIN: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_fraction_min() {
    LITERAL_FRACTION_MIN.p().construct(
        string_view::of(c"codegen.literal.fraction_min"),
        -1e03,
        -1048576.0,
        1048576.0,
        string_view::of(c"smallest numerator of a random fractional number literal (numerator / 8)"),
    );
}

pub static LITERAL_FRACTION_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_fraction_max() {
    LITERAL_FRACTION_MAX.p().construct(
        string_view::of(c"codegen.literal.fraction_max"),
        1e03,
        -1048576.0,
        1048576.0,
        string_view::of(c"largest numerator of a random fractional number literal (numerator / 8)"),
    );
}

impl CodeGen {
    pub unsafe fn number(&self) -> Ptr<Expression> {
        let r = self.rng();
        match r.index(5) {
            0 | 1 => self.integer(),
            2 => num(self.tree(), *r.pick(self.env().numbers())).cast(),
            3 => num(self.tree(), r.double() * 10.0 - 5.0).cast(),
            _ => num(
                self.tree(),
                r.range(LITERAL_FRACTION_MIN.p().as_int() as isize, LITERAL_FRACTION_MAX.p().as_int() as isize) as f64
                    / 8.0,
            )
            .cast(),
        }
    }
}

pub static LITERAL_RANDOM_STRING_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_random_string_chance() {
    LITERAL_RANDOM_STRING_CHANCE.p().construct(
        string_view::of(c"codegen.literal.random_string_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a string literal is a short random ASCII string instead of a corpus string"),
    );
}

pub static LITERAL_RANDOM_STRING_MAX_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_random_string_max_length() {
    LITERAL_RANDOM_STRING_MAX_LENGTH.p().construct(
        string_view::of(c"codegen.literal.random_string_max_length"),
        6.0,
        0.0,
        64.0,
        string_view::of(c"most characters in a random ASCII string literal"),
    );
}

pub static LITERAL_PROPERTY_NAME_STRING_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_property_name_string_chance() {
    LITERAL_PROPERTY_NAME_STRING_CHANCE.p().construct(
        string_view::of(c"codegen.literal.property_name_string_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a string literal is a property name (useful for computed access)"),
    );
}

impl CodeGen {
    pub unsafe fn string(&self) -> Ptr<Expression> {
        let r = self.rng();
        if r.chance(LITERAL_RANDOM_STRING_CHANCE.p().call()) {
            // Short random ASCII string.
            rt::scoped!(string, s = string::new());
            let n = r.range(0, LITERAL_RANDOM_STRING_MAX_LENGTH.p().as_int() as isize) as i32;
            for _ in 0..n {
                s.push_back((b'a' as usize).wrapping_add(r.index(26)) as i8);
            }
            return str_(self.tree(), s.to_basic_string_view()).cast();
        }
        if r.chance(LITERAL_PROPERTY_NAME_STRING_CHANCE.p().call()) {
            // Property name as string (useful for computed access).
            return str_(self.tree(), self.property_name()).cast();
        }
        str_(self.tree(), *r.pick(self.env().strings())).cast()
    }

    pub unsafe fn boolean(&self) -> Ptr<Expression> { bool_(self.tree(), self.rng().coin()).cast() }
}

pub static LITERAL_BIGINT_TABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_bigint_table_chance() {
    LITERAL_BIGINT_TABLE_CHANCE.p().construct(
        string_view::of(c"codegen.literal.bigint_table_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(
            c"probability that a BigInt literal comes from the table of interesting values instead of being random",
        ),
    );
}

pub static LITERAL_RANDOM_BIGINT_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_random_bigint_max() {
    LITERAL_RANDOM_BIGINT_MAX.p().construct(
        string_view::of(c"codegen.literal.random_bigint_max"),
        1e06,
        0.0,
        (1i32 << 30) as f64,
        string_view::of(c"largest random BigInt literal (0..max)"),
    );
}

impl CodeGen {
    pub unsafe fn bigint(&self) -> Ptr<Expression> {
        let r = self.rng();
        if r.chance(LITERAL_BIGINT_TABLE_CHANCE.p().call()) {
            return bigint(
                self.tree(),
                string_view::from_value(*BIGINT_BIG.p().cast::<Ptr<i8>>().add(r.index(rt::len(BIGINT_BIG.p())))),
            )
            .cast();
        }
        rt::temp!(t, string);
        bigint(
            self.tree(),
            ({
                to_string_isize(t.p().raw(), r.range(0, LITERAL_RANDOM_BIGINT_MAX.p().as_int() as isize));
                t.live()
            })
            .to_basic_string_view(),
        )
        .cast()
    }
}

pub static BIGINT_BIG: rt::Const<[Ptr<i8>; 10]> = rt::Const::new([
    Ptr::new(c"0".as_ptr()),
    Ptr::new(c"1".as_ptr()),
    Ptr::new(c"2".as_ptr()),
    Ptr::new(c"255".as_ptr()),
    Ptr::new(c"256".as_ptr()),
    Ptr::new(c"4294967295".as_ptr()),
    Ptr::new(c"9007199254740993".as_ptr()),
    Ptr::new(c"18446744073709551615".as_ptr()),
    Ptr::new(c"18446744073709551616".as_ptr()),
    Ptr::new(c"340282366920938463463374607431768211456".as_ptr()),
]);

pub static REGEXP_GENERATED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_generated_chance() {
    REGEXP_GENERATED_CHANCE.p().construct(string_view::of(c"codegen.regexp.generated_chance"), 0.75, 0.0, 1.0, string_view::of(c"probability that a regexp literal gets a generated pattern rather than one of the environment's fixed ones"));
}

pub static REGEXP_MAX_TERMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_max_terms() {
    REGEXP_MAX_TERMS.p().construct(
        string_view::of(c"codegen.regexp.max_terms"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"most terms in one alternative of a pattern"),
    );
}

pub static REGEXP_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_max_depth() {
    REGEXP_MAX_DEPTH.p().construct(
        string_view::of(c"codegen.regexp.max_depth"),
        2.0,
        0.0,
        8.0,
        string_view::of(c"deepest group nesting in a pattern"),
    );
}

pub static REGEXP_FLAG_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_regexp_flag_chance() {
    REGEXP_FLAG_CHANCE.p().construct(
        string_view::of(c"codegen.regexp.flag_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of each of the flags d, g, i, m, s, y and of one unicode flag (u or v)"),
    );
}

/// A random regular expression pattern from general building blocks: atoms,
/// escapes, character classes, groups, lookarounds, modifiers, quantifiers,
/// alternatives and backreferences. Valid by construction for its mode
/// (`unicode`: the u or v flag, `sets`: the v flag).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpPatternBuilder {
    pub r: Ptr<Random>,
    pub unicode: bool,
    pub sets: bool,
    pub groups: i32,
    pub names: i32,
}

impl RegExpPatternBuilder {
    #[inline]
    pub unsafe fn new(r: Ptr<Random>, unicode: bool, sets: bool) -> Self {
        Self { r, unicode, sets, groups: 0, names: 0 }
    }

    #[inline]
    pub unsafe fn build(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _out = rt::guard(ret);
        self.disjunction(0, ret);
        core::mem::forget(_out);
    }

    #[inline]
    pub unsafe fn disjunction(&self, depth: i32, out: Ptr<string>) {
        let alternatives: i32 = if self.r.chance(0.25) { 2i32.wrapping_add(self.r.index(2) as i32) } else { 1 };
        for i in 0..alternatives {
            if i > 0 {
                out.add_assign_i8(b'|' as i8);
            }
            let terms: i32 = 1i32.wrapping_add(self.r.index(REGEXP_MAX_TERMS.p().as_int() as usize) as i32);
            for _ in 0..terms {
                self.term(depth, out);
            }
        }
    }

    #[inline]
    pub unsafe fn term(&self, depth: i32, out: Ptr<string>) {
        let nest = depth < REGEXP_MAX_DEPTH.p().as_int();
        match self.r.index(if nest { 9i32 } else { 6i32 } as usize) {
            0 | 1 => {
                self.atom(out);
                self.quantifier(out);
            }
            2 => {
                self.class(out);
                self.quantifier(out);
            }
            3 => {
                out.add_assign_2(self.r.pick_initializer_list(initializer_list::of(&[
                    c"^".p(),
                    c"$".p(),
                    c"\\b".p(),
                    c"\\B".p(),
                ])));
            }
            4 => {
                self.backreference(out);
            }
            5 => {
                out.add_assign_i8(b'.' as i8);
                self.quantifier(out);
            }
            6 => {
                self.group(depth, out);
                self.quantifier(out);
            }
            7 => {
                // Never quantified: an error for lookbehinds, and for all
                // lookarounds in unicode mode.
                out.add_assign_2(self.r.pick_initializer_list(initializer_list::of(&[
                    c"(?=".p(),
                    c"(?!".p(),
                    c"(?<=".p(),
                    c"(?<!".p(),
                ])));
                self.disjunction(depth.wrapping_add(1), out);
                out.add_assign_i8(b')' as i8);
            }
            _ => {
                out.add_assign_2(self.r.pick_initializer_list(initializer_list::of(&[
                    c"(?i:".p(),
                    c"(?m:".p(),
                    c"(?s:".p(),
                    c"(?-i:".p(),
                    c"(?i-s:".p(),
                    c"(?ms:".p(),
                ])));
                self.disjunction(depth.wrapping_add(1), out);
                out.add_assign_i8(b')' as i8);
                self.quantifier(out);
            }
        }
    }

    #[inline]
    pub unsafe fn atom(&self, out: Ptr<string>) {
        match self.r.index(4) {
            0 => {
                out.add_assign_2(self.r.pick_initializer_list(initializer_list::of(&[
                    c"a".p(),
                    c"b".p(),
                    c"x".p(),
                    c"Z".p(),
                    c"0".p(),
                    c"7".p(),
                    c"_".p(),
                    c" ".p(),
                    c",".p(),
                    c"-".p(),
                    c":".p(),
                    c"é".p(),
                    c"中".p(),
                ])));
            }
            1 => {
                out.add_assign_2(self.r.pick_initializer_list(initializer_list::of(&[
                    c"\\d".p(),
                    c"\\D".p(),
                    c"\\w".p(),
                    c"\\W".p(),
                    c"\\s".p(),
                    c"\\S".p(),
                    c"\\n".p(),
                    c"\\t".p(),
                    c"\\.".p(),
                    c"\\/".p(),
                    c"\\\\".p(),
                ])));
            }
            2 => {
                let mut t = rt::room!([Ptr<i8>; 4]);
                let mut t_2 = rt::room!([Ptr<i8>; 3]);
                out.add_assign_2(if self.unicode {
                    self.r.pick_initializer_list(initializer_list::<Ptr<i8>>::of({
                        t = [c"\\u{1F600}".p(), c"\\u0041".p(), c"\\x7f".p(), c"\\cJ".p()];
                        t.p().raw()
                    }))
                } else {
                    self.r.pick_initializer_list(initializer_list::<Ptr<i8>>::of({
                        t_2 = [c"\\u0041".p(), c"\\x7f".p(), c"\\cJ".p()];
                        t_2.p().raw()
                    }))
                });
            }
            _ => {
                if self.unicode {
                    out.add_assign_2(self.r.pick_initializer_list(initializer_list::of(&[
                        c"\\p{L}".p(),
                        c"\\P{L}".p(),
                        c"\\p{Lu}".p(),
                        c"\\p{Nd}".p(),
                        c"\\p{Script=Greek}".p(),
                        c"\\p{ASCII}".p(),
                    ])));
                } else {
                    out.add_assign_2(self.r.pick_initializer_list(initializer_list::of(&[
                        c"ab".p(),
                        c"foo".p(),
                        c"\\d\\d".p(),
                        c"xyz".p(),
                    ])));
                }
            }
        }
    }

    #[inline]
    pub unsafe fn class(&self, out: Ptr<string>) {
        if self.sets && self.r.chance(0.4) {
            out.add_assign_2(self.r.pick_initializer_list(initializer_list::of(&[
                c"[\\p{L}--[a-z]]".p(),
                c"[[a-z]&&[a-f]]".p(),
                c"[\\q{abc|d}]".p(),
                c"[\\p{ASCII}--\\p{L}]".p(),
                c"[[0-9][a-c]]".p(),
            ])));
            return;
        }
        out.add_assign_2(self.r.pick_initializer_list(initializer_list::of(&[
            c"[a-z]".p(),
            c"[^a-z]".p(),
            c"[0-9a-f]".p(),
            c"[\\d]".p(),
            c"[\\s\\S]".p(),
            c"[A-Z_]".p(),
            c"[^\\w]".p(),
            c"[xyz]".p(),
        ])));
    }

    #[inline]
    pub unsafe fn group(&self, depth: i32, out: Ptr<string>) {
        match self.r.index(3) {
            0 => {
                out.add_assign_i8(b'(' as i8);
                self.m().groups = self.groups.wrapping_add(1);
            }
            1 => {
                out.add_assign_2(c"(?:".p());
            }
            _ => {
                self.m().names = self.names.wrapping_add(1);
                self.m().groups = self.groups.wrapping_add(1);
                rt::temp!(t, string);
                to_string(t.p().raw(), self.names);
                rt::object!(string, t_2 = add_str(c"(?<g".p(), t.live()));
                rt::object!(string, t_3 = add_string(t_2, c">".p()));
                out.add_assign(t_3);
            }
        }
        self.disjunction(depth.wrapping_add(1), out);
        out.add_assign_i8(b')' as i8);
    }

    #[inline]
    pub unsafe fn backreference(&self, out: Ptr<string>) {
        if self.names > 0 && self.r.coin() {
            rt::temp!(t, string);
            to_string_usize(t.p().raw(), 1usize.wrapping_add(self.r.index(self.names as usize)));
            rt::object!(string, t_2 = add_str(c"\\k<g".p(), t.live()));
            rt::object!(string, t_3 = add_string(t_2, c">".p()));
            out.add_assign(t_3);
        } else if self.groups > 0 {
            // In a group, so that a following digit does not extend the number.
            rt::temp!(t, string);
            to_string_usize(t.p().raw(), 1usize.wrapping_add(self.r.index(self.groups as usize)));
            rt::object!(string, t_2 = add_str(c"(?:\\".p(), t.live()));
            rt::object!(string, t_3 = add_string(t_2, c")".p()));
            out.add_assign(t_3);
        } else {
            self.atom(out);
        }
    }

    #[inline]
    pub unsafe fn quantifier(&self, out: Ptr<string>) {
        if !self.r.chance(0.4) {
            return;
        }
        out.add_assign_2(self.r.pick_initializer_list(initializer_list::of(&[
            c"*".p(),
            c"+".p(),
            c"?".p(),
            c"{2}".p(),
            c"{1,3}".p(),
            c"{0,}".p(),
        ])));
        if self.r.chance(0.3) {
            out.add_assign_i8(b'?' as i8);
        }
    }
}

impl CodeGen {
    pub unsafe fn regexp(&self) -> Ptr<Expression> {
        let r = self.rng();
        if !r.chance(REGEXP_GENERATED_CHANCE.p().call()) {
            let re = r.pick(self.env().regexps());
            return regexp(self.tree(), re.first, re.second).cast();
        }
        rt::scoped!(string, flags = string::new());
        {
            rt::local!(t, [i8; 6]);
            *t.cast::<i8>().m() = b'd' as i8;
            *t.cast::<i8>().add(1).m() = b'g' as i8;
            *t.cast::<i8>().add(2).m() = b'i' as i8;
            *t.cast::<i8>().add(3).m() = b'm' as i8;
            *t.cast::<i8>().add(4).m() = b's' as i8;
            *t.cast::<i8>().add(5).m() = b'y' as i8;
            let range = initializer_list::<i8>::of(t.raw());
            for flag in rt::values(range.begin(), range.end()) {
                if r.chance(REGEXP_FLAG_CHANCE.p().call()) {
                    flags.add_assign_i8(flag);
                }
            }
        }
        let unicode = r.chance(REGEXP_FLAG_CHANCE.p().call());
        let sets = unicode && r.coin();
        if unicode {
            flags.add_assign_i8(if sets { b'v' as i8 } else { b'u' as i8 });
        }
        let builder = RegExpPatternBuilder::new(r, unicode, sets);
        let a = self.tree();
        rt::object!(string, t = builder.build());
        regexp(a, t.to_basic_string_view(), flags.to_basic_string_view()).cast()
    }

    pub unsafe fn nullish(&self) -> Ptr<Expression> {
        if self.rng().coin() { null(self.tree()).cast() } else { undefined(self.tree()).cast() }
    }
}

pub static CODE_GEN_MAX_EXPR_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_code_gen_max_expr_depth() {
    CODE_GEN_MAX_EXPR_DEPTH.p().construct(
        string_view::of(c"codegen.max_expr_depth"),
        24.0,
        2.0,
        64.0,
        string_view::of(c"deepest nesting of expressions, literals and call arguments across CodeGen helpers"),
    );
}

impl CodeGen {
    pub unsafe fn too_deep(&self) -> bool { self.ctx.expr_depth > CODE_GEN_MAX_EXPR_DEPTH.p().as_int() }

    pub unsafe fn leaf(&self, type_: JsType) -> Ptr<Expression> {
        let id = self.variable(type_);
        if !id.is_null() {
            return id.cast();
        }
        match type_ {
            js_type::STRING => self.string(),
            js_type::BOOLEAN => self.boolean(),
            js_type::BIGINT => self.bigint(),
            js_type::REGEXP => self.regexp(),
            js_type::NULLISH => self.nullish(),
            js_type::ARRAY => array(
                self.tree(),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast(),
            js_type::OBJECT => {
                object(self.tree(), Ptr::to(&mut rt::scoped(vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()).0)).cast()
            }
            js_type::FUNCTION => arrow_expr(
                self.tree(),
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                self.number(),
                false,
            )
            .cast(),
            js_type::SYMBOL => call(
                self.tree(),
                ast_builder::id(self.tree(), string_view::of(c"Symbol")).cast(),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[self.string()]))).0),
            )
            .cast(),
            _ => self.number(),
        }
    }

    // --- leaves ----------------------------------------------------------------

    pub unsafe fn literal(&self, mut type_: JsType) -> Ptr<Expression> {
        let _guard = rt::scoped(ExprDepthGuard::new(self.ctx));
        if self.too_deep() {
            return self.leaf(type_);
        }
        if type_ == js_type::UNKNOWN {
            type_ = random_literal_type(self.rng());
        }
        match type_ {
            js_type::NUMBER => self.number(),
            js_type::STRING => self.string(),
            js_type::BOOLEAN => self.boolean(),
            js_type::BIGINT => self.bigint(),
            js_type::REGEXP => self.regexp(),
            js_type::NULLISH => self.nullish(),
            js_type::ARRAY => self.array_literal(1),
            js_type::OBJECT => self.object_literal(1),
            js_type::FUNCTION => {
                // leaf-ish: no nested statements
                self.function_value(self.ctx.max_depth, Ptr::null())
            }
            js_type::SYMBOL => call(
                self.tree(),
                id(self.tree(), string_view::of(c"Symbol")).cast(),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[self.string()]))).0),
            )
            .cast(),
            _ => {
                // Types that need a constructor.
                let e = self.construct(type_);
                if !e.is_null() {
                    return e;
                }
                self.number()
            }
        }
    }
}

pub static VARIABLE_RECENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_variable_recent_chance() {
    VARIABLE_RECENT_CHANCE.p().construct(string_view::of(c"codegen.variable.recent_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that a variable reference is drawn from the first few candidates only (recently declared ones)"));
}

pub static VARIABLE_RECENT_WINDOW: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_variable_recent_window() {
    VARIABLE_RECENT_WINDOW.p().construct(
        string_view::of(c"codegen.variable.recent_window"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"number of leading candidates considered when preferring recently declared variables"),
    );
}

impl CodeGen {
    /// A visible variable of `type` (UNKNOWN = any), or nullptr.
    pub unsafe fn variable(&self, type_: JsType) -> Ptr<Identifier> {
        rt::scoped!(
            vector<Ptr<Variable>, allocator<Ptr<Variable>>>,
            candidates = vector::<Ptr<Variable>, allocator<Ptr<Variable>>>::new()
        );
        for v in rt::each(self.ctx.visible.begin_mut().__i, self.ctx.visible.end_mut().__i) {
            if eq(v.name, string_view::of(c"arguments")) && !self.ctx.syntax.has_arguments {
                continue;
            }
            if type_ == js_type::UNKNOWN || v.type_ == type_ {
                candidates.push_back_move(v);
            }
        }
        if candidates.empty() && type_ != js_type::UNKNOWN {
            // Fall back to variables of unknown type, which may well have the
            // requested type at runtime.
            for v in rt::each(self.ctx.visible.begin_mut().__i, self.ctx.visible.end_mut().__i) {
                if v.type_ == js_type::UNKNOWN && !eq(v.name, string_view::of(c"arguments")) {
                    candidates.push_back_move(v);
                }
            }
        }
        if candidates.empty() {
            return Ptr::null();
        }
        // Prefer recently declared (innermost) variables slightly.
        let index: usize = if self.rng().chance(VARIABLE_RECENT_CHANCE.p().call()) {
            self.rng().index(candidates.size().min(VARIABLE_RECENT_WINDOW.p().as_int() as usize))
        } else {
            self.rng().index(candidates.size())
        };
        id(self.tree(), (*candidates.index_mut(index)).name)
    }

    /// A visible variable that may be assigned to, or nullptr.
    pub unsafe fn mutable_variable(&self, type_: JsType) -> Ptr<Identifier> {
        rt::scoped!(
            vector<Ptr<Variable>, allocator<Ptr<Variable>>>,
            candidates = vector::<Ptr<Variable>, allocator<Ptr<Variable>>>::new()
        );
        for v in rt::each(self.ctx.visible.begin_mut().__i, self.ctx.visible.end_mut().__i) {
            if v.is_constant {
                continue;
            }
            if eq(v.name, string_view::of(c"arguments")) || eq(v.name, string_view::of(c"eval")) {
                continue;
            }
            if type_ == js_type::UNKNOWN || v.type_ == type_ {
                candidates.push_back_move(v);
            }
        }
        if candidates.empty() {
            return Ptr::null();
        }
        id(self.tree(), (*self.rng().pick_mut(candidates.p())).name)
    }

    pub unsafe fn has_variable(&self, type_: JsType) -> bool {
        for v in rt::each(self.ctx.visible.begin_mut().__i, self.ctx.visible.end_mut().__i) {
            if type_ == js_type::UNKNOWN || v.type_ == type_ {
                return true;
            }
        }
        false
    }
}

// --- composite values
// ----------------------------------------------------------

pub static VALUE_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_value_variable_chance() {
    VALUE_VARIABLE_CHANCE.p().construct(
        string_view::of(c"codegen.value.variable_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that a value is an existing visible variable rather than a fresh expression"),
    );
}

pub static VALUE_COMPOUND_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_value_compound_max_depth() {
    VALUE_COMPOUND_MAX_DEPTH.p().construct(
        string_view::of(c"codegen.value.compound_max_depth"),
        2.0,
        0.0,
        16.0,
        string_view::of(
            c"values nested less deeply than this may be compound expressions (arithmetic, comparison, concatenation)",
        ),
    );
}

pub static VALUE_COMPOUND_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_value_compound_chance() {
    VALUE_COMPOUND_CHANCE.p().construct(
        string_view::of(c"codegen.value.compound_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a shallow value is a compound expression instead of a literal"),
    );
}

pub static VALUE_CONSTRUCT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_value_construct_chance() {
    VALUE_CONSTRUCT_CHANCE.p().construct(
        string_view::of(c"codegen.value.construct_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(
            c"probability that a value of an object-like type is a fresh `new` expression rather than a literal",
        ),
    );
}

impl CodeGen {
    // --- composite values ------------------------------------------------------

    /// A value of (roughly) `type`: variable, literal or a small expression.
    pub unsafe fn value(&self, type_: JsType, depth: i32) -> Ptr<Expression> {
        let _guard = rt::scoped(ExprDepthGuard::new(self.ctx));
        if self.too_deep() {
            return self.leaf(type_);
        }
        let r = self.rng();
        // Variables first: reusing existing values creates data flow.
        if r.chance(VALUE_VARIABLE_CHANCE.p().call()) {
            let id = self.variable(type_);
            if !id.is_null() {
                return id.cast();
            }
        }
        // Rarely a special value: a hole NaN, a thin string, a Wasm struct.
        let special = maybe_special_value(self.p(), type_);
        if !special.is_null() {
            return special;
        }
        if self.ctx.cannot_throw {
            // Only literals: operators, calls and constructors can throw. A type
            // that needs a constructor gets a literal of another type.
            match type_ {
                js_type::UNKNOWN
                | js_type::NUMBER
                | js_type::STRING
                | js_type::BOOLEAN
                | js_type::BIGINT
                | js_type::REGEXP
                | js_type::NULLISH
                | js_type::ARRAY
                | js_type::OBJECT
                | js_type::FUNCTION
                | js_type::SYMBOL => return self.literal(type_),
                _ => return self.literal(js_type::UNKNOWN),
            }
        }
        if depth < VALUE_COMPOUND_MAX_DEPTH.p().as_int() && r.chance(VALUE_COMPOUND_CHANCE.p().call()) {
            match type_ {
                js_type::NUMBER => return self.binary_operation(depth + 1),
                js_type::BOOLEAN => return self.comparison(depth + 1),
                js_type::STRING => {
                    let id = self.variable(js_type::STRING);
                    if !id.is_null() {
                        return binary(self.tree(), BinaryOp::Add, id.cast(), self.string()).cast();
                    }
                }
                js_type::UNKNOWN => return self.expression(depth + 1),
                _ => {}
            }
        }
        if type_ != js_type::UNKNOWN
            && type_ != js_type::NUMBER
            && type_ != js_type::STRING
            && type_ != js_type::BOOLEAN
            && type_ != js_type::BIGINT
            && type_ != js_type::NULLISH
            && type_ != js_type::REGEXP
            && r.chance(VALUE_CONSTRUCT_CHANCE.p().call())
        {
            let e = self.construct(type_);
            if !e.is_null() {
                return e;
            }
        }
        self.literal(type_)
    }
}

pub static EXPRESSION_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_max_depth() {
    EXPRESSION_MAX_DEPTH.p().construct(
        string_view::of(c"codegen.expression.max_depth"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"expression nesting depth at which Expression() stops nesting and produces a plain value"),
    );
}

impl CodeGen {
    /// Any expression, possibly nested (depth-limited).
    pub unsafe fn expression(&self, depth: i32) -> Ptr<Expression> {
        let _guard = rt::scoped(ExprDepthGuard::new(self.ctx));
        if self.too_deep() {
            return self.leaf(js_type::UNKNOWN);
        }
        let r = self.rng();
        if depth >= EXPRESSION_MAX_DEPTH.p().as_int() {
            return self.value(js_type::UNKNOWN, depth);
        }
        match r.index(12) {
            0 => self.binary_operation(depth + 1),
            1 => self.comparison(depth + 1),
            2 => self.unary_operation(depth + 1),
            3 => self.builtin_call(),
            4 => {
                let object = self.object_like();
                self.method_call(object, Builder::guess_type(object))
            }
            5 => self.property(self.object_like()),
            6 => {
                let e = self.construct(js_type::UNKNOWN);
                if !e.is_null() {
                    return e;
                }
                self.leaf(js_type::OBJECT)
            }
            7 => self.call_with_arguments(self.callable(), 3).cast(),
            8 => cond(
                self.tree(),
                self.condition(depth + 1),
                self.value(js_type::UNKNOWN, depth + 1),
                self.value(js_type::UNKNOWN, depth + 1),
            )
            .cast(),
            9 => logical(
                self.tree(),
                Self::random_logical_op(r),
                self.value(js_type::UNKNOWN, depth + 1),
                self.value(js_type::UNKNOWN, depth + 1),
            )
            .cast(),
            10 => unary(self.tree(), UnaryOp::Typeof, self.value(js_type::UNKNOWN, depth + 1)).cast(),
            _ => self.literal(js_type::UNKNOWN),
        }
    }
}

pub static OBJECT_MAX_FIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_max_fields() {
    OBJECT_MAX_FIELDS.p().construct(
        string_view::of(c"codegen.object.max_fields"),
        5.0,
        0.0,
        64.0,
        string_view::of(c"most properties an object literal gets"),
    );
}

pub static OBJECT_FIELD_CONTINUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_field_continue_chance() {
    OBJECT_FIELD_CONTINUE_CHANCE.p().construct(
        string_view::of(c"codegen.object.field_continue_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of adding one more property to an object literal (geometric count)"),
    );
}

pub static OBJECT_METHOD_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_method_max_depth() {
    OBJECT_METHOD_MAX_DEPTH.p().construct(
        string_view::of(c"codegen.object.method_max_depth"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"object literals nested less deeply than this may contain methods and accessors"),
    );
}

pub static OBJECT_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_method_chance() {
    OBJECT_METHOD_CHANCE.p().construct(
        string_view::of(c"codegen.object.method_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that an object literal property is a method or accessor"),
    );
}

pub static OBJECT_METHOD_MAX_EXTRA_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_method_max_extra_statements() {
    OBJECT_METHOD_MAX_EXTRA_STATEMENTS.p().construct(
        string_view::of(c"codegen.object.method_max_extra_statements"),
        2.0,
        0.0,
        64.0,
        string_view::of(c"most statements an object-literal method body gets beyond its first one (geometric count)"),
    );
}

pub static OBJECT_GETTER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_getter_chance() {
    OBJECT_GETTER_CHANCE.p().construct(
        string_view::of(c"codegen.object.getter_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that an object-literal method is a getter instead of a plain method"),
    );
}

pub static OBJECT_SPREAD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_spread_chance() {
    OBJECT_SPREAD_CHANCE.p().construct(
        string_view::of(c"codegen.object.spread_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that an object literal property is a spread of a visible object variable"),
    );
}

pub static OBJECT_LITERAL_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_literal_key_chance() {
    OBJECT_LITERAL_KEY_CHANCE.p().construct(
        string_view::of(c"codegen.object.literal_key_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that an object literal property has a numeric, string or bigint literal key"),
    );
}

pub static OBJECT_PROTO_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_proto_chance() {
    OBJECT_PROTO_CHANCE.p().construct(
        string_view::of(c"codegen.object.proto_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(
            c"probability that an object literal property is a __proto__ entry with an object value (at most one)",
        ),
    );
}

pub static OBJECT_VARIABLE_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_variable_key_chance() {
    OBJECT_VARIABLE_KEY_CHANCE.p().construct(
        string_view::of(c"codegen.object.variable_key_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that an object literal property has a visible variable as computed key"),
    );
}

impl CodeGen {
    pub unsafe fn object_literal(&self, depth: i32) -> Ptr<Expression> {
        let _guard = rt::scoped(ExprDepthGuard::new(self.ctx));
        if self.too_deep() {
            return object(self.tree(), Ptr::to(&mut rt::scoped(vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()).0))
                .cast();
        }
        let r = self.rng();
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            properties = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
        );
        let n = r.small_count(OBJECT_MAX_FIELDS.p().as_int(), OBJECT_FIELD_CONTINUE_CHANCE.p().call());
        let mut has_proto = false;
        for _ in 0..n {
            if !has_proto && r.chance(OBJECT_PROTO_CHANCE.p().call()) {
                properties.push_back_move(literal_prototype(self.ctx, self.p(), depth));
                has_proto = true;
                continue;
            }
            let name = self.property_name();
            if eq(name, string_view::of(c"__proto__")) {
                if has_proto {
                    continue;
                }
                has_proto = true;
            }
            if !is_identifier_name(name) && r.coin() {
                properties.push_back_move(
                    prop_expression(self.tree(), self.key(), self.value(js_type::UNKNOWN, depth.wrapping_add(1)), true)
                        .cast(),
                );
                continue;
            }
            if depth < OBJECT_METHOD_MAX_DEPTH.p().as_int() && r.chance(OBJECT_METHOD_CHANCE.p().call()) {
                // Method or accessor.
                let mut settings = LiteralMemberSettings::new();
                settings.depth = depth;
                settings.getter_chance = OBJECT_GETTER_CHANCE.p().call();
                settings.max_extra_statements = OBJECT_METHOD_MAX_EXTRA_STATEMENTS.p().as_int();
                properties.push_back_move(literal_method(self.ctx, self.p(), name, settings.p()));
                continue;
            }
            if !self.ctx.cannot_throw && r.chance(OBJECT_VARIABLE_KEY_CHANCE.p().call()) {
                // Fuzzilli: ObjectLiteralComputedPropertyGenerator, :900.
                let id = self.variable(js_type::UNKNOWN);
                if !id.is_null() {
                    properties.push_back_move(
                        prop_expression(
                            self.tree(),
                            id.cast(),
                            self.value(js_type::UNKNOWN, depth.wrapping_add(1)),
                            true,
                        )
                        .cast(),
                    );
                    continue;
                }
            }
            // A spread runs the getters of the source object.
            if !self.ctx.cannot_throw && r.chance(OBJECT_SPREAD_CHANCE.p().call()) {
                let spread = self.variable(js_type::OBJECT).cast::<Expression>();
                if !spread.is_null() {
                    properties.push_back_move(ast_builder::spread(self.tree(), spread).base.base.p());
                    continue;
                }
            }
            let key: string_view = if is_identifier_name(name) { name } else { string_view::of(c"p") };
            if r.chance(OBJECT_LITERAL_KEY_CHANCE.p().call()) {
                // A literal key: `{1: v}`, `{"a b": v}`, `{10n: v}`. These are not
                // computed keys: the parser canonicalizes them while building the
                // literal's boilerplate, a path identifier keys never take.
                let literal_key: Ptr<Expression>;
                match r.index(3) {
                    0 => {
                        // A numeric key is a plain literal: no sign allowed.
                        let integer = self.integer();
                        let number = integer.as_mut::<NumericLiteral, { NumericLiteral::KIND as u8 }>();
                        if !number.is_null() {
                            number.m().value = rt::math::fabs(number.value);
                            literal_key = number.cast();
                        } else {
                            literal_key = num(self.tree(), r.index(1000) as f64).cast();
                        }
                    }
                    1 => {
                        literal_key = self.string();
                        let str_ = literal_key.as_mut::<StringLiteral, { StringLiteral::KIND as u8 }>();
                        if !str_.is_null() && eq_str(str_.value.p(), c"__proto__".p()) {
                            if has_proto {
                                continue;
                            }
                            has_proto = true;
                        }
                    }
                    _ => {
                        literal_key = self.bigint();
                    }
                }
                properties.push_back_move(
                    prop_expression(
                        self.tree(),
                        literal_key,
                        self.value(js_type::UNKNOWN, depth.wrapping_add(1)),
                        /* computed= */ false,
                    )
                    .cast(),
                );
                continue;
            }
            if !is_identifier_name(name) && !name.starts_with_str_2(c"Symbol.".p()) {
                // A string or numeric key such as "!" or 42. A well-known symbol
                // keeps the plain key: a non-function value there makes coercions
                // throw.
                let mut computed = false;
                let name_key = members::literal_key(self.tree(), name, computed.p());
                properties.push_back_move(
                    prop_expression(
                        self.tree(),
                        name_key,
                        self.value(js_type::UNKNOWN, depth.wrapping_add(1)),
                        computed,
                    )
                    .cast(),
                );
                continue;
            }
            properties
                .push_back_move(prop(self.tree(), key, self.value(js_type::UNKNOWN, depth.wrapping_add(1))).cast());
        }
        object(self.tree(), Ptr::to(&mut rt::scoped(vector::new_move(properties.p())).0)).cast()
    }
}

pub static ARRAY_MAX_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_array_max_elements() {
    ARRAY_MAX_ELEMENTS.p().construct(
        string_view::of(c"codegen.array.max_elements"),
        8.0,
        0.0,
        64.0,
        string_view::of(c"most elements an array literal gets"),
    );
}

pub static ARRAY_ELEMENT_CONTINUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_array_element_continue_chance() {
    ARRAY_ELEMENT_CONTINUE_CHANCE.p().construct(
        string_view::of(c"codegen.array.element_continue_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability of adding one more element to an array literal (geometric count)"),
    );
}

pub static ARRAY_HOLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_array_hole_chance() {
    ARRAY_HOLE_CHANCE.p().construct(
        string_view::of(c"codegen.array.hole_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability that an array literal element is a hole"),
    );
}

pub static ARRAY_SPREAD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_array_spread_chance() {
    ARRAY_SPREAD_CHANCE.p().construct(
        string_view::of(c"codegen.array.spread_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability that an array literal element is a spread of a visible array variable"),
    );
}

pub static ARRAY_INTEGER_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_array_integer_element_chance() {
    ARRAY_INTEGER_ELEMENT_CHANCE.p().construct(string_view::of(c"codegen.array.integer_element_chance"), 0.7, 0.0, 1.0, string_view::of(c"probability that an element of a numeric array literal is an integer literal rather than any number value"));
}

pub static ARRAY_HOLEY_NUMBER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_array_holey_number_chance() {
    ARRAY_HOLEY_NUMBER_CHANCE.p().construct(string_view::of(c"codegen.array.holey_number_chance"), 0.1, 0.0, 1.0, string_view::of(c"probability that an array literal has numbers and at least one hole ([1, , 3]), for HOLEY_SMI_ELEMENTS and HOLEY_DOUBLE_ELEMENTS"));
}

pub static ARRAY_HOLEY_NUMBER_HOLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_array_holey_number_hole_chance() {
    ARRAY_HOLEY_NUMBER_HOLE_CHANCE.p().construct(
        string_view::of(c"codegen.array.holey_number_hole_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that an element of such an array literal is a hole"),
    );
}

impl CodeGen {
    pub unsafe fn array_literal(&self, depth: i32) -> Ptr<Expression> {
        let _guard = rt::scoped(ExprDepthGuard::new(self.ctx));
        if self.too_deep() {
            return array(
                self.tree(),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast();
        }
        let r = self.rng();
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            elements = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        let n = r.small_count(ARRAY_MAX_ELEMENTS.p().as_int(), ARRAY_ELEMENT_CONTINUE_CHANCE.p().call());
        if r.chance(ARRAY_HOLEY_NUMBER_CHANCE.p().call()) {
            let mut hole = false;
            for _ in 0..n {
                if r.chance(ARRAY_HOLEY_NUMBER_HOLE_CHANCE.p().call()) {
                    elements.push_back_move(Ptr::null());
                    hole = true;
                } else if r.chance(ARRAY_INTEGER_ELEMENT_CHANCE.p().call()) {
                    elements.push_back_move(self.integer());
                } else {
                    elements.push_back_move(self.value(js_type::NUMBER, depth.wrapping_add(1)));
                }
            }
            if !hole {
                // At least one hole.
                elements.insert(
                    __wrap_iter::from_ptr(elements.begin_mut().add(r.index(elements.size().wrapping_add(1)) as isize)),
                    Ptr::to(&mut Ptr::null()),
                );
            }
            return array(self.tree(), Ptr::to(&mut rt::scoped(vector::new_move(elements.p())).0)).cast();
        }
        let mut element_type = js_type::UNKNOWN;
        // Homogeneous arrays are common and exercise elements kinds.
        match r.index(5) {
            0 => {
                element_type = js_type::NUMBER;
            }
            1 => {
                element_type = js_type::STRING;
            }
            2 => {
                element_type = js_type::OBJECT;
            }
            _ => {}
        }
        for _ in 0..n {
            if r.chance(ARRAY_HOLE_CHANCE.p().call()) {
                elements.push_back_move(Ptr::null()); // hole
            } else if !self.ctx.cannot_throw && r.chance(ARRAY_SPREAD_CHANCE.p().call()) {
                // Variable(ARRAY) can fall back to a value that is not iterable.
                let id = self.variable(js_type::ARRAY);
                if !id.is_null() {
                    elements.push_back_move(spread(self.tree(), id.cast()).cast());
                    continue;
                }
                elements.push_back_move(self.value(element_type, depth.wrapping_add(1)));
            } else if element_type == js_type::NUMBER && r.chance(ARRAY_INTEGER_ELEMENT_CHANCE.p().call()) {
                elements.push_back_move(self.integer());
            } else {
                elements.push_back_move(self.value(element_type, depth.wrapping_add(1)));
            }
        }
        array(self.tree(), Ptr::to(&mut rt::scoped(vector::new_move(elements.p())).0)).cast()
    }
}

pub static FUNCTION_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_max_params() {
    FUNCTION_MAX_PARAMS.p().construct(
        string_view::of(c"codegen.function.max_params"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most parameters a generated function expression declares"),
    );
}

pub static FUNCTION_ARROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_arrow_chance() {
    FUNCTION_ARROW_CHANCE.p().construct(
        string_view::of(c"codegen.function.arrow_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that a generated function expression is an arrow function"),
    );
}

pub static FUNCTION_ASYNC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_async_chance() {
    FUNCTION_ASYNC_CHANCE.p().construct(
        string_view::of(c"codegen.function.async_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a generated function expression is async"),
    );
}

pub static FUNCTION_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_generator_chance() {
    FUNCTION_GENERATOR_CHANCE.p().construct(
        string_view::of(c"codegen.function.generator_chance"),
        0.08,
        0.0,
        1.0,
        string_view::of(c"probability that a generated non-arrow function expression is a generator"),
    );
}

pub static FUNCTION_MAX_EXTRA_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_max_extra_statements() {
    FUNCTION_MAX_EXTRA_STATEMENTS.p().construct(
        string_view::of(c"codegen.function.max_extra_statements"),
        3.0,
        0.0,
        64.0,
        string_view::of(c"most statements a generated function body gets beyond its first one (geometric count)"),
    );
}

pub static PARAMETERS_REST_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_parameters_rest_chance() {
    PARAMETERS_REST_CHANCE.p().construct(
        string_view::of(c"codegen.parameters.rest_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that the last parameter of a generated function is a rest parameter (...a)"),
    );
}

pub static PARAMETERS_DEFAULT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_parameters_default_chance() {
    PARAMETERS_DEFAULT_CHANCE.p().construct(
        string_view::of(c"codegen.parameters.default_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a parameter of a generated function gets a default value (a = v)"),
    );
}

pub static PARAMETERS_TYPE_THRESHOLD: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_parameters_type_threshold() {
    PARAMETERS_TYPE_THRESHOLD.p().construct(
        string_view::of(c"codegen.parameters.type_threshold"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"fewest visible variables of a type that make the type a candidate for a typed parameter"),
    );
}

pub static PARAMETERS_UNTYPED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_parameters_untyped_chance() {
    PARAMETERS_UNTYPED_CHANCE.p().construct(
        string_view::of(c"codegen.parameters.untyped_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a parameter of a typed function has no type even if typed candidates exist"),
    );
}

impl CodeGen {
    /// Types for the `count` parameters of a new function: types that enough
    /// visible variables have, so that calls can pass these variables.
    /// Fuzzilli's randomParameters() (ProgramBuilder.swift:641-707). A parameter
    /// type is a type that at least a few visible variables have. Then the calls
    /// of the function can pass these variables.
    pub unsafe fn parameter_types(&self, ret: Ptr<vector<u8, allocator<u8>>>, count: i32) {
        let r = self.rng();
        let mut counts: [i32; 256] = [0; 256];
        for v in rt::each(self.ctx.visible.begin_mut().__i, self.ctx.visible.end_mut().__i) {
            if !eq(v.name, string_view::of(c"arguments")) {
                let p = counts.p().cast::<i32>().offset(v.type_ as isize);
                *p.m() = (*p).wrapping_add(1);
            }
        }
        rt::scoped!(vector<u8, allocator<u8>>, candidates = vector::<u8, allocator<u8>>::new());
        for i in 0..256i32 {
            let type_ = i as JsType;
            if type_ != js_type::UNKNOWN
                && *counts.p().cast::<i32>().offset(i as isize) >= PARAMETERS_TYPE_THRESHOLD.p().as_int()
            {
                candidates.push_back_copy(type_);
            }
        }
        *ret.m() = vector::new();
        let _types = rt::guard(ret);
        ret.reserve(count.max(0) as usize);
        for _ in 0..count {
            if candidates.empty() || r.chance(PARAMETERS_UNTYPED_CHANCE.p().call()) {
                ret.push_back_move(js_type::UNKNOWN);
            } else {
                ret.push_back_copy(*r.pick_mut(candidates.p()));
            }
        }
        core::mem::forget(_types);
    }

    /// `count` parameters for a function whose body uses `nested`. Declares
    /// each fresh name in `nested`. The last parameter can be a rest parameter
    /// (an array), and the others can have a default value that uses the
    /// earlier parameters. Appends the names to `names` if it is not null.
    /// If `types` is not null, each parameter gets a type from
    /// ParameterTypes(), the body sees the parameter with this type, and the
    /// types go to `types`.
    pub unsafe fn parameters(
        &self,
        ret: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
        nested: Ptr<GenContext>,
        count: i32,
        prefix: string_view,
        names: Ptr<vector<string_view, allocator<string_view>>>,
        types: Ptr<vector<u8, allocator<u8>>>,
    ) {
        let r = self.rng();
        *ret.m() = vector::new();
        let _params = rt::guard(ret);
        let rest = count > 0 && r.chance(PARAMETERS_REST_CHANCE.p().call());
        rt::scoped!(vector<u8, allocator<u8>>, param_types = vector::<u8, allocator<u8>>::new());
        if !types.is_null() {
            {
                rt::object!(vector<u8, allocator<u8>>, t = self.parameter_types(count));
                param_types.assign_move(t);
            }
            types.assign_value_vector_2(param_types.p());
        } else {
            param_types.assign_usize(count.max(0) as usize, Ptr::to(&mut js_type::UNKNOWN));
        }
        // A default value sees the enclosing variables and the earlier parameters.
        let defaults = Self::new(nested);
        let before = nested.visible.size();
        for i in 0..count {
            let name = self.ctx.builder.fresh_name(prefix);
            if !names.is_null() {
                names.push_back_copy(name);
            }
            if rest && i == count.wrapping_sub(1) {
                ret.push_back_move(ast_builder::rest(self.tree(), id(self.tree(), name).cast()).cast());
                nested.declare(name, js_type::ARRAY, false);
                continue;
            }
            let type_ = *param_types.index_mut(i as usize);
            let mut param = id(self.tree(), name).cast::<Expression>();
            if r.chance(PARAMETERS_DEFAULT_CHANCE.p().call()) {
                param = with_default(self.tree(), param, defaults.value(type_, 1)).cast();
            }
            ret.push_back_copy(param);
            nested.declare(name, type_, false);
        }
        // Declare() inserts at the front, so the parameters are now last first.
        // Put the first parameter first: JitOptimize gives its warm-up values to
        // the first argument.
        let added = nested.visible.size().wrapping_sub(before);
        if added > 1 {
            reverse(nested.visible.begin_mut(), nested.visible.begin_mut().add(added as isize));
        }
        core::mem::forget(_params);
    }

    /// True if a function with `params` can have a "use strict" directive:
    /// no default, rest or pattern parameter.
    pub unsafe fn simple_parameters(params: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>) -> bool {
        let begin = params.begin();
        let end = params.end();
        while !eq_wrap_iter(begin, end) {
            let param = *begin.deref();
            if !param.is::<{ Identifier::KIND as u8 }>() {
                return false;
            }
            begin.inc();
        }
        true
    }

    /// A "use strict" directive for the start of a function body.
    pub unsafe fn use_strict(&self) -> Ptr<Statement> {
        let s = expr_stmt(self.tree(), str_(self.tree(), string_view::of(c"use strict")).cast());
        s.m().is_directive = true;
        s.m().directive = string_view::of(c"use strict");
        s.cast()
    }
}

pub static FUNCTION_STRICT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_strict_chance() {
    FUNCTION_STRICT_CHANCE.p().construct(
        string_view::of(c"codegen.function.strict_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(
            c"probability that a generated function body with simple parameters starts with a 'use strict' directive",
        ),
    );
}

impl CodeGen {
    /// A function or arrow expression with a generated body. If
    /// `parameter_types` is not null, the parameters get types (see
    /// Parameters()), and their types go to `parameter_types`.
    pub unsafe fn function_value(
        &self,
        depth: i32,
        parameter_types: Ptr<vector<u8, allocator<u8>>>,
    ) -> Ptr<Expression> {
        let _guard = rt::scoped(ExprDepthGuard::new(self.ctx));
        if self.too_deep() {
            if !parameter_types.is_null() {
                parameter_types.clear();
            }
            return arrow_expr(
                self.tree(),
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                self.number(),
                false,
            )
            .cast();
        }
        let r = self.rng();
        let n = r.range(0, FUNCTION_MAX_PARAMS.p().as_int() as isize) as i32;
        rt::object!(GenContext, nested = self.ctx.nested(true, /* is_arrow= */ false, false, false));
        let arrow = r.chance(FUNCTION_ARROW_CHANCE.p().call());
        let is_async = r.chance(FUNCTION_ASYNC_CHANCE.p().call());
        let is_generator = !arrow && r.chance(FUNCTION_GENERATOR_CHANCE.p().call());
        nested.m().syntax.in_async = is_async;
        nested.m().syntax.in_generator = is_generator;
        if arrow {
            // Arrows keep the enclosing this/arguments/super context.
            nested.m().syntax.has_arguments = self.ctx.syntax.has_arguments;
            nested.m().syntax.in_method = self.ctx.syntax.in_method;
            nested.m().syntax.in_constructor = false;
            nested.m().syntax.in_class_field = self.ctx.syntax.in_class_field;
            nested.m().syntax.in_static_block = self.ctx.syntax.in_static_block;
        }
        // After the context is complete: default values must respect it.
        rt::object!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            params = self.parameters(nested, n, string_view::of(c"a"), Ptr::null(), parameter_types)
        );
        // A "use strict" directive (Fuzzilli's StrictModeFunctionGenerator,
        // CodeGenerators.swift:1703) needs a simple parameter list.
        let strict =
            !self.ctx.syntax.strict && Self::simple_parameters(params) && r.chance(FUNCTION_STRICT_CHANCE.p().call());
        if strict {
            nested.m().syntax.strict = true;
        }
        let inner = Self::new(nested);
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        if depth < self.ctx.max_depth {
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                t = inner
                    .body(nested, 1i32.wrapping_add(r.small_count(FUNCTION_MAX_EXTRA_STATEMENTS.p().as_int(), 0.5)))
            );
            body.assign_move(t);
        }
        if arrow && body.empty() && !strict && r.coin() {
            let fn_ = arrow_expr(
                self.tree(),
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                inner.expression(depth.wrapping_add(1)),
                is_async,
            );
            fn_.base_function_data.params.assign_move(params);
            return fn_.cast();
        }
        body.push_back_move(return_(self.tree(), inner.value(js_type::UNKNOWN, depth.wrapping_add(1))).cast());
        if strict {
            body.insert(__wrap_iter::from_ptr(body.begin_mut()), Ptr::to(&mut self.use_strict()));
        }
        if arrow {
            let fn_ = ast_builder::arrow(
                self.tree(),
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
                is_async,
            );
            fn_.base_function_data.params.assign_move(params);
            fn_.m().base_function_data.strict = strict;
            return fn_.cast();
        }
        let fn_ = function(
            self.tree(),
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
            Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
            is_async,
            is_generator,
        );
        fn_.base_function_data.params.assign_move(params);
        fn_.m().base_function_data.strict = strict;
        fn_.cast()
    }
}

pub static CALLABLE_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_callable_variable_chance() {
    CALLABLE_VARIABLE_CHANCE.p().construct(
        string_view::of(c"codegen.callable.variable_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a callee is a visible function variable"),
    );
}

pub static CALLABLE_BUILTIN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_callable_builtin_chance() {
    CALLABLE_BUILTIN_CHANCE.p().construct(
        string_view::of(c"codegen.callable.builtin_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a callee is a builtin function-valued global"),
    );
}

pub static CALLABLE_CLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_callable_class_chance() {
    CALLABLE_CLASS_CHANCE.p().construct(
        string_view::of(c"codegen.callable.class_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a callee is a visible class variable"),
    );
}

impl CodeGen {
    /// Something callable: a function variable, a builtin function or a new
    /// arrow function.
    pub unsafe fn callable(&self) -> Ptr<Expression> {
        let r = self.rng();
        if r.chance(CALLABLE_VARIABLE_CHANCE.p().call()) {
            let id = self.variable(js_type::FUNCTION);
            if !id.is_null() {
                return id.cast();
            }
        }
        if r.chance(CALLABLE_BUILTIN_CHANCE.p().call()) {
            // A builtin function-valued global.
            rt::scoped!(
                vector<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>,
                functions = vector::<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>::new()
            );
            let range = self.env().globals();
            for g in rt::each(range.begin().__i, range.end().__i) {
                if g.type_ == js_type::FUNCTION && !g.constructible {
                    functions.push_back_move(g);
                }
            }
            if !functions.empty() {
                return ast_builder::id(self.tree(), (*r.pick_mut(functions.p())).name).cast();
            }
        }
        if r.chance(CALLABLE_CLASS_CHANCE.p().call()) {
            let id = self.variable(js_type::CLASS);
            if !id.is_null() {
                return id.cast();
            }
        }
        self.function_value(self.ctx.depth.wrapping_add(1), Ptr::null())
    }
}

pub static OBJECT_LIKE_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_like_variable_chance() {
    OBJECT_LIKE_VARIABLE_CHANCE.p().construct(
        string_view::of(c"codegen.object_like.variable_chance"),
        0.75,
        0.0,
        1.0,
        string_view::of(
            c"probability that an object-like operand is a visible variable rather than a builtin or a fresh literal",
        ),
    );
}

pub static OBJECT_LIKE_BUILTIN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_object_like_builtin_chance() {
    OBJECT_LIKE_BUILTIN_CHANCE.p().construct(
        string_view::of(c"codegen.object_like.builtin_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that an object-like operand is a builtin namespace or constructor object"),
    );
}

impl CodeGen {
    /// Something with properties: an object-ish variable or a literal.
    pub unsafe fn object_like(&self) -> Ptr<Expression> {
        let r = self.rng();
        if r.chance(OBJECT_LIKE_VARIABLE_CHANCE.p().call()) {
            let type_ =
                *OBJECT_TYPES.p().cast::<JsType>().add(r.index(rt::len(OBJECT_TYPES.p()) / size_of::<JsType>()));
            let id = self.variable(type_);
            if !id.is_null() {
                return id.cast();
            }
            let id = self.variable(js_type::OBJECT);
            if !id.is_null() {
                return id.cast();
            }
            if r.coin() {
                let id = self.variable(js_type::UNKNOWN);
                if !id.is_null() {
                    return id.cast();
                }
            }
        }
        if r.chance(OBJECT_LIKE_BUILTIN_CHANCE.p().call()) {
            // A builtin namespace or constructor object.
            let g = r.pick(self.env().globals());
            if g.type_ == js_type::OBJECT || g.constructible {
                return self.global_path(g.name);
            }
        }
        if r.coin() {
            return self.object_literal(1);
        }
        self.array_literal(1)
    }
}

pub static OBJECT_TYPES: rt::Const<[JsType; 12]> = rt::Const::new([
    js_type::OBJECT,
    js_type::ARRAY,
    js_type::FUNCTION,
    js_type::MAP,
    js_type::SET,
    js_type::TYPED_ARRAY,
    js_type::CLASS,
    js_type::REGEXP,
    js_type::DATE,
    js_type::ERROR,
    js_type::PROMISE,
    js_type::STRING,
]);

pub static TARGET_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_target_variable_chance() {
    TARGET_VARIABLE_CHANCE.p().construct(
        string_view::of(c"codegen.target.variable_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an assignment target is a mutable visible variable rather than a property"),
    );
}

pub static PROPERTY_NAME_MEMBER_POOL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_name_member_pool_chance() {
    PROPERTY_NAME_MEMBER_POOL_CHANCE.p().construct(string_view::of(c"codegen.property_name.member_pool_chance"), 0.25, 0.0, 1.0, string_view::of(c"probability that a property name comes from the small pool of member names that classes and object literals use"));
}

impl CodeGen {
    /// An assignment target: a mutable variable or a member of an object.
    pub unsafe fn target(&self) -> Ptr<Expression> {
        let r = self.rng();
        if r.chance(TARGET_VARIABLE_CHANCE.p().call()) {
            let id = self.mutable_variable(js_type::UNKNOWN);
            if !id.is_null() {
                return id.cast();
            }
        }
        let object = self.object_like();
        if object.is::<{ ObjectExpression::KIND as u8 }>() || object.is::<{ ArrayExpression::KIND as u8 }>() {
            // `[1,2].x = 3` is legal but pointless; prefer a variable if any.
            let id = self.mutable_variable(js_type::UNKNOWN);
            if !id.is_null() {
                return id.cast();
            }
        }
        self.property(object)
    }

    pub unsafe fn property_name(&self) -> string_view {
        if self.rng().chance(PROPERTY_NAME_MEMBER_POOL_CHANCE.p().call()) {
            return random_member_property_name(self.rng());
        }
        *self.rng().pick(self.env().property_names())
    }

    /// `object.name` or `object[expr]` depending on the name.
    pub unsafe fn property_with_name(&self, object: Ptr<Expression>, name: string_view) -> Ptr<Expression> {
        if is_identifier_name(name) {
            return member(self.tree(), object, name).cast();
        }
        if name.starts_with_str_2(c"Symbol.".p()) {
            return index(
                self.tree(),
                object,
                member(self.tree(), id(self.tree(), string_view::of(c"Symbol")).cast(), name.substr_i8(7, usize::MAX))
                    .cast(),
            )
            .cast();
        }
        // Numeric or otherwise non-identifier key.
        let mut numeric = !name.empty();
        for c in rt::values(name.begin().__i, name.end().__i) {
            if !((c >= b'0' as i8 && c <= b'9' as i8) || c as u8 == b'.' || c as u8 == b'-') {
                numeric = false;
            }
        }
        if numeric {
            let value = strtod(
                rt::scoped(string::with_string_view(name, rt::zeroed!(allocator<i8>))).0.c_str().raw(),
                ptr::null_mut(),
            );
            return index(self.tree(), object, num(self.tree(), value).cast()).cast();
        }
        index(self.tree(), object, str_(self.tree(), name).cast()).cast()
    }
}

pub static PROPERTY_COMPUTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_computed_chance() {
    PROPERTY_COMPUTED_CHANCE.p().construct(
        string_view::of(c"codegen.property.computed_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a property access is computed with a variable or expression key"),
    );
}

pub static PROPERTY_TYPED_NAME_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_typed_name_chance() {
    PROPERTY_TYPED_NAME_CHANCE.p().construct(
        string_view::of(c"codegen.property.typed_name_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(
            c"probability that a property access on a value of known type uses one of that type's properties",
        ),
    );
}

pub static PROPERTY_KNOWN_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_known_key_chance() {
    PROPERTY_KNOWN_KEY_CHANCE.p().construct(string_view::of(c"codegen.property.known_key_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that a property access on a variable with known keys (literal keys, class members, earlier stores) uses one"));
}

impl CodeGen {
    /// random name
    pub unsafe fn property(&self, object: Ptr<Expression>) -> Ptr<Expression> {
        let r = self.rng();
        // A key that the program gave the value: the access finds a property.
        // Fuzzilli: PropertyRetrievalGenerator, CodeGen/CodeGenerators.swift:1932.
        if r.chance(PROPERTY_KNOWN_KEY_CHANCE.p().call()) {
            let key = random_known_key(self.ctx, object, false);
            if key.to_bool_2() {
                return self.property_with_name(object, key.arrow_mut_2().name);
            }
        }
        if r.chance(PROPERTY_COMPUTED_CHANCE.p().call()) {
            // Computed access with a variable or expression key.
            let key = self.variable(if r.coin() { js_type::NUMBER } else { js_type::STRING });
            if !key.is_null() {
                return index(self.tree(), object, key.cast()).cast();
            }
            return index(self.tree(), object, self.key()).cast();
        }
        // Type-directed property names when we know the type.
        let mut type_ = Builder::guess_type(object);
        if object.is::<{ Identifier::KIND as u8 }>() {
            for v in rt::each(self.ctx.visible.begin_mut().__i, self.ctx.visible.end_mut().__i) {
                if eq(v.name, (*object).cast_mut::<Identifier>().name) {
                    type_ = v.type_;
                    break;
                }
            }
        }
        let bt = self.env().for_type(type_);
        if !bt.is_null() {
            if !bt.properties.empty() && r.chance(PROPERTY_TYPED_NAME_CHANCE.p().call()) {
                return self.property_with_name(object, *r.pick(bt.properties.p()));
            }
        }
        self.property_with_name(object, self.property_name())
    }

    /// Random key expression for computed access: string, number, symbol.
    pub unsafe fn key(&self) -> Ptr<Expression> {
        let r = self.rng();
        match r.index(6) {
            0 | 1 => self.integer(),
            2 => str_(self.tree(), self.property_name()).cast(),
            3 => self.string(),
            4 => member(
                self.tree(),
                id(self.tree(), string_view::of(c"Symbol")).cast(),
                string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                    c"iterator".p(),
                    c"toPrimitive".p(),
                    c"hasInstance".p(),
                    c"species".p(),
                    c"toStringTag".p(),
                    c"asyncIterator".p(),
                    c"isConcatSpreadable".p(),
                ]))),
            )
            .cast(),
            _ => self.number(),
        }
    }
}

pub static ARGUMENTS_ARITY_VIOLATION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arguments_arity_violation_chance() {
    ARGUMENTS_ARITY_VIOLATION_CHANCE.p().construct(
        string_view::of(c"codegen.arguments.arity_violation_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(
            c"probability that a builtin call ignores the builtin's arity and passes a random number of arguments",
        ),
    );
}

pub static ARGUMENTS_ARITY_VIOLATION_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arguments_arity_violation_max_args() {
    ARGUMENTS_ARITY_VIOLATION_MAX_ARGS.p().construct(
        string_view::of(c"codegen.arguments.arity_violation_max_args"),
        4.0,
        0.0,
        16.0,
        string_view::of(c"most arguments an arity-violating builtin call passes"),
    );
}

pub static ARGUMENTS_CALLBACK_ARROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arguments_callback_arrow_chance() {
    ARGUMENTS_CALLBACK_ARROW_CHANCE.p().construct(
        string_view::of(c"codegen.arguments.callback_arrow_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(
            c"probability that a function-typed argument is a fresh short arrow rather than an existing function value",
        ),
    );
}

pub static ARGUMENTS_CALLBACK_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arguments_callback_max_params() {
    ARGUMENTS_CALLBACK_MAX_PARAMS.p().construct(
        string_view::of(c"codegen.arguments.callback_max_params"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most parameters a callback arrow argument declares"),
    );
}

pub static ARGUMENTS_CALLBACK_THIS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arguments_callback_this_chance() {
    ARGUMENTS_CALLBACK_THIS_CHANCE.p().construct(string_view::of(c"codegen.arguments.callback_this_chance"), 0.15, 0.0, 1.0, string_view::of(c"probability that a function-typed argument is a new function expression that reads a property of this (the thisArg of forEach, map and the other iterating methods binds it)"));
}

impl CodeGen {
    /// Arguments for a builtin function (respecting its arity and hints).
    pub unsafe fn arguments(
        &self,
        ret: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
        function: Ptr<BuiltinFunction>,
    ) {
        let r = self.rng();
        if !function.params.empty() && !r.chance(ARGUMENTS_ARITY_VIOLATION_CHANCE.p().call()) {
            // The model knows every parameter (codegen_typed.cc).
            self.arguments_for_arg_spec(ret, function.params, 1);
            return;
        }
        let mut n = r.range(function.min_args as isize, function.max_args as isize) as i32;
        if r.chance(ARGUMENTS_ARITY_VIOLATION_CHANCE.p().call()) {
            n = r.range(0, ARGUMENTS_ARITY_VIOLATION_MAX_ARGS.p().as_int() as isize) as i32; // arity violations
        }
        *ret.m() = vector::new();
        let _args = rt::guard(ret);
        for i in 0..n {
            let hint: JsType =
                if i < 3 { *function.args.p().cast::<JsType>().offset(i as isize) } else { js_type::UNKNOWN };
            if hint == js_type::FUNCTION && r.chance(ARGUMENTS_CALLBACK_THIS_CHANCE.p().call()) {
                // A function, not an arrow: its `this` is the receiver of the call.
                let np = r.range(0, ARGUMENTS_CALLBACK_MAX_PARAMS.p().as_int() as isize) as i32;
                rt::object!(GenContext, nested = self.ctx.nested(true, false, false, false));
                rt::object!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    params = self.parameters(nested, np, string_view::of(c"e"), Ptr::null(), Ptr::null())
                );
                let inner = Self::new(nested);
                let callback = ast_builder::function(
                    self.tree(),
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[return_(
                            self.tree(),
                            inner.property(this_(self.tree()).cast()),
                        )
                        .cast()])))
                        .0,
                    ),
                    false,
                    false,
                );
                callback.base_function_data.params.assign_move(params);
                ret.push_back_move(callback.cast());
                continue;
            }
            if hint == js_type::FUNCTION && r.chance(ARGUMENTS_CALLBACK_ARROW_CHANCE.p().call()) {
                // Callbacks: prefer short arrows over existing functions.
                let np = r.range(0, ARGUMENTS_CALLBACK_MAX_PARAMS.p().as_int() as isize) as i32;
                rt::object!(GenContext, nested = self.ctx.nested(true, true, false, false));
                rt::object!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    params = self.parameters(nested, np, string_view::of(c"e"), Ptr::null(), Ptr::null())
                );
                let inner = Self::new(nested);
                let callback = arrow_expr(
                    self.tree(),
                    Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                    inner.expression(2),
                    false,
                );
                callback.base_function_data.params.assign_move(params);
                ret.push_back_move(callback.cast());
                continue;
            }
            ret.push_back_move(self.value(hint, 1));
        }
        core::mem::forget(_args);
    }

    pub unsafe fn arguments_i32(
        &self,
        ret: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
        min_args: i32,
        max_args: i32,
    ) {
        let n = self.rng().range(min_args as isize, max_args as isize) as i32;
        *ret.m() = vector::new();
        let _args = rt::guard(ret);
        if n > 0 {
            ret.reserve(n as usize);
        }
        for _ in 0..n {
            ret.push_back_move(self.value(js_type::UNKNOWN, 1));
        }
        core::mem::forget(_args);
    }

    /// Builtin calls.
    /// Math.max(..) etc.
    pub unsafe fn builtin_call(&self) -> Ptr<Expression> {
        let _guard = rt::scoped(ExprDepthGuard::new(self.ctx));
        if self.too_deep() {
            return self.leaf(js_type::UNKNOWN);
        }
        let r = self.rng();
        rt::scoped!(
            vector<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>,
            candidates = vector::<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>::new()
        );
        let range = self.env().globals();
        for g in rt::each(range.begin().__i, range.end().__i) {
            if !g.static_methods.empty() || (g.type_ == js_type::FUNCTION && !g.constructible) {
                candidates.push_back_move(g);
            }
        }
        if candidates.empty() {
            return self.literal(js_type::UNKNOWN);
        }
        let g = *r.pick_mut(candidates.p());
        if g.static_methods.empty() || (g.type_ == js_type::FUNCTION && !g.constructible && r.coin()) {
            let mut f = BuiltinFunction {
                name: g.name,
                min_args: g.min_args,
                max_args: g.max_args,
                result: g.instance_type,
                args: [js_type::UNKNOWN, js_type::UNKNOWN, js_type::UNKNOWN],
                params: span::new(),
            };
            f.params = g.params;
            let a = self.tree();
            let a_2 = self.global_path(g.name);
            rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t = self.arguments(f.p()));
            return call(a, a_2, t).cast();
        }
        let m = r.pick(g.static_methods.p());
        let a = self.global_path(g.name);
        let name = m.name;
        rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t = self.arguments(m));
        self.call_method(a, name, t).cast()
    }
}

pub static METHOD_CALL_GENERIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_method_call_generic_chance() {
    METHOD_CALL_GENERIC_CHANCE.p().construct(string_view::of(c"codegen.method_call.generic_chance"), 0.1, 0.0, 1.0, string_view::of(c"probability that a method call on a value of known type uses a generic Object method instead of one of the type's methods"));
}

pub static METHOD_CALL_COMPUTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_method_call_computed_chance() {
    METHOD_CALL_COMPUTED_CHANCE.p().construct(string_view::of(c"codegen.method_call.computed_chance"), 0.1, 0.0, 1.0, string_view::of(c"probability that a method call reads the method with a computed key (o[\"m\"](...)) rather than with a dot"));
}

pub static METHOD_CALL_SPREAD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_method_call_spread_chance() {
    METHOD_CALL_SPREAD_CHANCE.p().construct(
        string_view::of(c"codegen.method_call.spread_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a method call appends a spread of an array to its arguments"),
    );
}

impl CodeGen {
    /// `object.name(args)`. Sometimes the callee is `object["name"]`, and
    /// sometimes the call appends a spread of an array to the arguments.
    pub unsafe fn call_method(
        &self,
        object: Ptr<Expression>,
        name: string_view,
        args: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
    ) -> Ptr<CallExpression> {
        let r = self.rng();
        if r.chance(METHOD_CALL_SPREAD_CHANCE.p().call()) {
            // Any iterable: a value of another type can throw.
            args.push_back_move(spread(self.tree(), any_iterable(self.p())).cast());
        }
        let callee: Ptr<Expression> = if r.chance(METHOD_CALL_COMPUTED_CHANCE.p().call()) {
            index(self.tree(), object, str_(self.tree(), name).cast()).cast()
        } else {
            member(self.tree(), object, name).cast()
        };
        call(self.tree(), callee, Ptr::to(&mut rt::scoped(vector::new_move(args)).0))
    }
}

pub static METHOD_CALL_KNOWN_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_method_call_known_method_chance() {
    METHOD_CALL_KNOWN_METHOD_CHANCE.p().construct(string_view::of(c"codegen.method_call.known_method_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that a method call on a variable with known methods (class or literal methods) calls one of them"));
}

impl CodeGen {
    pub unsafe fn method_call(&self, object: Ptr<Expression>, mut type_: JsType) -> Ptr<Expression> {
        let _guard = rt::scoped(ExprDepthGuard::new(self.ctx));
        if self.too_deep() {
            return call_method(
                self.tree(),
                object,
                string_view::of(c"valueOf"),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast();
        }
        let r = self.rng();
        // A method that the program gave the value, with one argument for each of
        // its parameters. Fuzzilli: MethodCallGenerator, CodeGenerators.swift:2262.
        if r.chance(METHOD_CALL_KNOWN_METHOD_CHANCE.p().call()) {
            let method = random_known_key(self.ctx, object, true);
            if method.to_bool_2() {
                rt::scoped!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
                );
                let mut i: i32 = 0;
                while i < method.arrow_mut_2().arity {
                    args.push_back_move(self.value(js_type::UNKNOWN, 1));
                    i += 1;
                }
                return call(
                    self.tree(),
                    self.property_with_name(object, method.arrow_mut_2().name),
                    Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
                )
                .cast();
            }
        }
        if type_ == js_type::UNKNOWN && object.is::<{ Identifier::KIND as u8 }>() {
            for v in rt::each(self.ctx.visible.begin_mut().__i, self.ctx.visible.end_mut().__i) {
                if eq(v.name, (*object).cast_mut::<Identifier>().name) {
                    type_ = v.type_;
                    break;
                }
            }
        }
        let bt = self.env().for_type(type_);
        if bt.is_null() || bt.methods.empty() || r.chance(METHOD_CALL_GENERIC_CHANCE.p().call()) {
            // Generic object methods, or a guess.
            let m = METHOD_CALL_GENERIC.p().cast::<BuiltinFunction>().add(r.index(rt::len(METHOD_CALL_GENERIC.p())));
            let name = m.name;
            rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t = self.arguments(m));
            return self.call_method(object, name, t).cast();
        }
        let m = r.pick(bt.methods.p());
        let name = m.name;
        rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t = self.arguments(m));
        self.call_method(object, name, t).cast()
    }
}

/// Generic object methods, or a guess.
pub static METHOD_CALL_GENERIC: rt::Const<[BuiltinFunction; 6]> = rt::Const::new([
    BuiltinFunction {
        name: string_view::of(c"toString"),
        min_args: 0,
        max_args: 0,
        result: js_type::STRING,
        args: [js_type::UNKNOWN, js_type::UNKNOWN, js_type::UNKNOWN],
        params: span::<ArgSpec> { __data: Ptr::null(), __size: 0 },
    },
    BuiltinFunction {
        name: string_view::of(c"valueOf"),
        min_args: 0,
        max_args: 0,
        result: js_type::UNKNOWN,
        args: [js_type::UNKNOWN, js_type::UNKNOWN, js_type::UNKNOWN],
        params: span::<ArgSpec> { __data: Ptr::null(), __size: 0 },
    },
    BuiltinFunction {
        name: string_view::of(c"hasOwnProperty"),
        min_args: 1,
        max_args: 1,
        result: js_type::BOOLEAN,
        args: [js_type::STRING, js_type::UNKNOWN, js_type::UNKNOWN],
        params: span::<ArgSpec> { __data: Ptr::null(), __size: 0 },
    },
    BuiltinFunction {
        name: string_view::of(c"isPrototypeOf"),
        min_args: 1,
        max_args: 1,
        result: js_type::BOOLEAN,
        args: [js_type::OBJECT, js_type::UNKNOWN, js_type::UNKNOWN],
        params: span::<ArgSpec> { __data: Ptr::null(), __size: 0 },
    },
    BuiltinFunction {
        name: string_view::of(c"propertyIsEnumerable"),
        min_args: 1,
        max_args: 1,
        result: js_type::BOOLEAN,
        args: [js_type::STRING, js_type::UNKNOWN, js_type::UNKNOWN],
        params: span::<ArgSpec> { __data: Ptr::null(), __size: 0 },
    },
    BuiltinFunction {
        name: string_view::of(c"toLocaleString"),
        min_args: 0,
        max_args: 0,
        result: js_type::STRING,
        args: [js_type::UNKNOWN, js_type::UNKNOWN, js_type::UNKNOWN],
        params: span::<ArgSpec> { __data: Ptr::null(), __size: 0 },
    },
]);

pub static CONSTRUCT_MAX_USER_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_construct_max_user_args() {
    CONSTRUCT_MAX_USER_ARGS.p().construct(
        string_view::of(c"codegen.construct.max_user_args"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most arguments passed when constructing a visible user-defined class or function"),
    );
}

pub static CONSTRUCT_TYPED_ARRAY_SIZE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_construct_typed_array_size_chance() {
    CONSTRUCT_TYPED_ARRAY_SIZE_CHANCE.p().construct(string_view::of(c"codegen.construct.typed_array_size_chance"), 0.7, 0.0, 1.0, string_view::of(c"probability that a typed array or ArrayBuffer is constructed from a size rather than from a buffer or array"));
}

impl CodeGen {
    /// new X(..)
    pub unsafe fn construct(&self, type_: JsType) -> Ptr<Expression> {
        let _guard = rt::scoped(ExprDepthGuard::new(self.ctx));
        if self.too_deep() {
            rt::temp!(t, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
            return (if type_ == js_type::UNKNOWN {
                let a = self.tree();
                let a_2 = ast_builder::id(self.tree(), string_view::of(c"Object")).cast::<Expression>();
                *t.p().m() = vector::new();
                make(a, a_2, t.live())
            } else {
                Ptr::<NewExpression>::null()
            })
            .cast();
        }
        let r = self.rng();
        rt::scoped!(
            vector<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>,
            candidates = vector::<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>::new()
        );
        if type_ == js_type::UNKNOWN {
            let range = self.env().globals();
            for g in rt::each(range.begin().__i, range.end().__i) {
                if g.constructible {
                    candidates.push_back_move(g);
                }
            }
        } else {
            rt::object!(
                vector<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>,
                t = self.env().constructors_of(type_)
            );
            candidates.assign_move(t);
        }
        if candidates.empty() {
            if type_ == js_type::UNKNOWN || type_ == js_type::OBJECT || type_ == js_type::CLASS {
                let id = self.variable(js_type::CLASS);
                if !id.is_null() {
                    let a = self.tree();
                    rt::object!(
                        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                        t = self.arguments_i32(0, CONSTRUCT_MAX_USER_ARGS.p().as_int())
                    );
                    return make(a, id.cast(), t).cast();
                }
                let id = self.variable(js_type::FUNCTION);
                if !id.is_null() {
                    let a = self.tree();
                    rt::object!(
                        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                        t = self.arguments_i32(0, CONSTRUCT_MAX_USER_ARGS.p().as_int())
                    );
                    return make(a, id.cast(), t).cast();
                }
            }
            return Ptr::null();
        }
        let g = *r.pick_mut(candidates.p());
        let mut f = BuiltinFunction {
            name: g.name,
            min_args: g.min_args,
            max_args: g.max_args,
            result: g.instance_type,
            args: [js_type::UNKNOWN, js_type::UNKNOWN, js_type::UNKNOWN],
            params: span::new(),
        };
        f.params = g.params;
        // Typed arrays and ArrayBuffers take sizes; promises take executors.
        if g.instance_type == js_type::TYPED_ARRAY || g.instance_type == js_type::ARRAY_BUFFER {
            if r.chance(CONSTRUCT_TYPED_ARRAY_SIZE_CHANCE.p().call()) {
                return make(
                    self.tree(),
                    ast_builder::id(self.tree(), g.name).cast(),
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[self.integer()]))).0),
                )
                .cast();
            }
            let id = self.variable(js_type::ARRAY_BUFFER);
            if !id.is_null() {
                return make(
                    self.tree(),
                    ast_builder::id(self.tree(), g.name).cast(),
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id.cast()]))).0),
                )
                .cast();
            }
            return make(
                self.tree(),
                ast_builder::id(self.tree(), g.name).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[self.array_literal(1)]))).0,
                ),
            )
            .cast();
        }
        if g.instance_type == js_type::PROMISE {
            rt::scoped!(vector<string_view, allocator<string_view>>, params = vector::from_initializer_list(initializer_list::of(&[self.ctx.builder.fresh_name(string_view::of(c"resolve")), self.ctx.builder.fresh_name(string_view::of(c"reject"))])));
            rt::scoped!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                body = vector::from_initializer_list(initializer_list::of(&[self.stmt(
                    call(
                        self.tree(),
                        ast_builder::id(self.tree(), *params.index_mut(r.index(2))).cast(),
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                self.value(js_type::UNKNOWN, 1)
                            ])))
                            .0
                        )
                    )
                    .cast()
                )]))
            );
            return make(
                self.tree(),
                ast_builder::id(self.tree(), g.name).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[arrow(
                        self.tree(),
                        Ptr::to(&mut rt::scoped(vector::new_copy(params.p())).0),
                        Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
                        false,
                    )
                    .cast()])))
                    .0,
                ),
            )
            .cast();
        }
        if g.instance_type == js_type::FUNCTION && eq(g.name, string_view::of(c"Function")) {
            return make(
                self.tree(),
                ast_builder::id(self.tree(), g.name).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        str_(self.tree(), string_view::of(c"a")).cast(),
                        str_(self.tree(), string_view::of(c"return a")).cast(),
                    ])))
                    .0,
                ),
            )
            .cast();
        }
        if eq(g.name, string_view::of(c"Proxy")) {
            return make(
                self.tree(),
                ast_builder::id(self.tree(), g.name).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        self.object_like(),
                        self.object_literal(1),
                    ])))
                    .0,
                ),
            )
            .cast();
        }
        let a = self.tree();
        let a_2 = self.global_path(g.name);
        rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t = self.arguments(f.p()));
        make(a, a_2, t).cast()
    }

    // --- operators
    // -------------------------------------------------------------------

    /// Operator tables.
    pub unsafe fn random_arithmetic_op(r: Ptr<Random>) -> BinaryOp {
        *RANDOM_ARITHMETIC_OP_OPS
            .p()
            .cast::<BinaryOp>()
            .add(r.index(rt::len(RANDOM_ARITHMETIC_OP_OPS.p()) / size_of::<BinaryOp>()))
    }
}

pub static RANDOM_ARITHMETIC_OP_OPS: rt::Const<[BinaryOp; 12]> = rt::Const::new([
    BinaryOp::Add,
    BinaryOp::Sub,
    BinaryOp::Mul,
    BinaryOp::Div,
    BinaryOp::Mod,
    BinaryOp::Exp,
    BinaryOp::BitOr,
    BinaryOp::BitXor,
    BinaryOp::BitAnd,
    BinaryOp::ShiftLeft,
    BinaryOp::ShiftRight,
    BinaryOp::ShiftRightLogical,
]);

impl CodeGen {
    pub unsafe fn random_comparison_op(r: Ptr<Random>) -> BinaryOp {
        *RANDOM_COMPARISON_OP_OPS
            .p()
            .cast::<BinaryOp>()
            .add(r.index(rt::len(RANDOM_COMPARISON_OP_OPS.p()) / size_of::<BinaryOp>()))
    }
}

pub static RANDOM_COMPARISON_OP_OPS: rt::Const<[BinaryOp; 8]> = rt::Const::new([
    BinaryOp::Eq,
    BinaryOp::NotEq,
    BinaryOp::StrictEq,
    BinaryOp::StrictNotEq,
    BinaryOp::LessThan,
    BinaryOp::LessThanEq,
    BinaryOp::GreaterThan,
    BinaryOp::GreaterThanEq,
]);

pub static BINARY_ARITHMETIC_OP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_binary_arithmetic_op_chance() {
    BINARY_ARITHMETIC_OP_CHANCE.p().construct(
        string_view::of(c"codegen.binary.arithmetic_op_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a random binary operator is arithmetic rather than a comparison"),
    );
}

impl CodeGen {
    pub unsafe fn random_binary_op(r: Ptr<Random>) -> BinaryOp {
        if r.chance(BINARY_ARITHMETIC_OP_CHANCE.p().call()) {
            Self::random_arithmetic_op(r)
        } else {
            Self::random_comparison_op(r)
        }
    }

    pub unsafe fn random_unary_op(r: Ptr<Random>) -> UnaryOp {
        *RANDOM_UNARY_OP_OPS.p().cast::<UnaryOp>().add(r.index(rt::len(RANDOM_UNARY_OP_OPS.p()) / size_of::<UnaryOp>()))
    }
}

pub static RANDOM_UNARY_OP_OPS: rt::Const<[UnaryOp; 6]> =
    rt::Const::new([UnaryOp::Minus, UnaryOp::Plus, UnaryOp::Not, UnaryOp::BitNot, UnaryOp::Typeof, UnaryOp::Void]);

impl CodeGen {
    pub unsafe fn random_compound_assign_op(r: Ptr<Random>) -> AssignOp {
        *RANDOM_COMPOUND_ASSIGN_OP_OPS
            .p()
            .cast::<AssignOp>()
            .add(r.index(rt::len(RANDOM_COMPOUND_ASSIGN_OP_OPS.p()) / size_of::<AssignOp>()))
    }
}

pub static RANDOM_COMPOUND_ASSIGN_OP_OPS: rt::Const<[AssignOp; 15]> = rt::Const::new([
    AssignOp::AddAssign,
    AssignOp::SubAssign,
    AssignOp::MulAssign,
    AssignOp::DivAssign,
    AssignOp::ModAssign,
    AssignOp::ExpAssign,
    AssignOp::ShiftLeftAssign,
    AssignOp::ShiftRightAssign,
    AssignOp::ShiftRightLogicalAssign,
    AssignOp::BitOrAssign,
    AssignOp::BitXorAssign,
    AssignOp::BitAndAssign,
    AssignOp::OrAssign,
    AssignOp::AndAssign,
    AssignOp::NullishAssign,
]);

impl CodeGen {
    pub unsafe fn random_logical_op(r: Ptr<Random>) -> LogicalOp {
        r.pick_initializer_list(initializer_list::of(&[LogicalOp::And, LogicalOp::Or, LogicalOp::Nullish]))
    }
}

pub static BINARY_BIGINT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_binary_bigint_chance() {
    BINARY_BIGINT_CHANCE.p().construct(
        string_view::of(c"codegen.binary.bigint_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a binary arithmetic operation is on BigInts"),
    );
}

pub static BINARY_MIXED_TYPE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_binary_mixed_type_chance() {
    BINARY_MIXED_TYPE_CHANCE.p().construct(
        string_view::of(c"codegen.binary.mixed_type_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a binary arithmetic operation takes operands of arbitrary type"),
    );
}

impl CodeGen {
    /// Operators.
    pub unsafe fn binary_operation(&self, depth: i32) -> Ptr<Expression> {
        let r = self.rng();
        let mut op = Self::random_arithmetic_op(r);
        let mut type_: JsType =
            if r.chance(BINARY_BIGINT_CHANCE.p().call()) { js_type::BIGINT } else { js_type::NUMBER };
        if r.chance(BINARY_MIXED_TYPE_CHANCE.p().call()) {
            type_ = js_type::UNKNOWN; // mixed-type arithmetic
        }
        let left = self.value(type_, depth);
        let right = self.value(type_, depth);
        // `-a ** b` is a syntax error; the printer parenthesizes unary operands,
        // but avoid the pattern anyway.
        if matches!(op, BinaryOp::Exp) && left.is::<{ UnaryExpression::KIND as u8 }>() {
            op = BinaryOp::Mul;
        }
        binary(self.tree(), op, left, right).cast()
    }

    pub unsafe fn comparison(&self, depth: i32) -> Ptr<Expression> {
        let r = self.rng();
        let type_: JsType = if r.coin() { js_type::NUMBER } else { js_type::UNKNOWN };
        let left = self.value(type_, depth);
        let right = self.value(type_, depth);
        binary(self.tree(), Self::random_comparison_op(r), left, right).cast()
    }
}

pub static UNARY_DELETE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unary_delete_chance() {
    UNARY_DELETE_CHANCE.p().construct(
        string_view::of(c"codegen.unary.delete_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a unary operation is a property delete"),
    );
}

pub static UNARY_UPDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unary_update_chance() {
    UNARY_UPDATE_CHANCE.p().construct(
        string_view::of(c"codegen.unary.update_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a unary operation is ++ or -- on a mutable number variable"),
    );
}

impl CodeGen {
    pub unsafe fn unary_operation(&self, depth: i32) -> Ptr<Expression> {
        let r = self.rng();
        let op = Self::random_unary_op(r);
        if r.chance(UNARY_DELETE_CHANCE.p().call()) {
            // delete obj.prop
            return unary(self.tree(), UnaryOp::Delete, self.property(self.object_like())).cast();
        }
        if r.chance(UNARY_UPDATE_CHANCE.p().call()) {
            let id = self.mutable_variable(js_type::NUMBER);
            if !id.is_null() {
                return update(
                    self.tree(),
                    if r.coin() { UpdateOp::Increment } else { UpdateOp::Decrement },
                    r.coin(),
                    id.cast(),
                )
                .cast();
            }
        }
        let type_: JsType = if matches!(op, UnaryOp::Not) { js_type::UNKNOWN } else { js_type::NUMBER };
        unary(self.tree(), op, self.value(type_, depth)).cast()
    }

    /// A call of a method that returns a boolean, on a visible variable of a
    /// type that has such methods (s.startsWith(x), re.test(s)), or nullptr.
    pub unsafe fn boolean_method_call(&self) -> Ptr<Expression> {
        rt::scoped!(vector<BooleanMethodCallCandidate, allocator<BooleanMethodCallCandidate>>, candidates = vector::<BooleanMethodCallCandidate, allocator<BooleanMethodCallCandidate>>::new());
        for v in rt::each(self.ctx.visible.begin_mut().__i, self.ctx.visible.end_mut().__i) {
            let bt = self.env().for_type(v.type_);
            if bt.is_null() || eq(v.name, string_view::of(c"arguments")) {
                continue;
            }
            for m in rt::each(bt.methods.begin().__i, bt.methods.end().__i) {
                if m.result == js_type::BOOLEAN {
                    candidates.push_back(Ptr::to(&mut BooleanMethodCallCandidate { variable: v.name, method: m }));
                }
            }
        }
        if candidates.empty() {
            return Ptr::null();
        }
        let c = self.rng().pick_mut(candidates.p());
        rt::temp!(t, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
        call_method(self.tree(), id(self.tree(), c.variable).cast(), c.method.name, {
            self.arguments(t.p(), c.method);
            t.live()
        })
        .cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BooleanMethodCallCandidate {
    pub variable: string_view,
    pub method: Ptr<BuiltinFunction>,
}

pub static CONDITION_METHOD_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_condition_method_call_chance() {
    CONDITION_METHOD_CALL_CHANCE.p().construct(string_view::of(c"codegen.condition.method_call_chance"), 0.15, 0.0, 1.0, string_view::of(c"probability that a condition is a call of a method that returns a boolean (s.startsWith(x), re.test(s), m.has(k))"));
}

impl CodeGen {
    /// boolean-ish expression
    pub unsafe fn condition(&self, depth: i32) -> Ptr<Expression> {
        let r = self.rng();
        if r.chance(CONDITION_METHOD_CALL_CHANCE.p().call()) {
            let call = self.boolean_method_call();
            if !call.is_null() {
                return call;
            }
        }
        match r.index(6) {
            0 | 1 => self.comparison(depth),
            2 => {
                let id = self.variable(js_type::BOOLEAN);
                if !id.is_null() {
                    return id.cast();
                }
                self.comparison(depth)
            }
            3 => unary(self.tree(), UnaryOp::Not, self.value(js_type::UNKNOWN, depth)).cast(),
            4 => {
                let object = self.object_like();
                binary(self.tree(), BinaryOp::In, str_(self.tree(), self.property_name()).cast(), object).cast()
            }
            _ => self.value(js_type::UNKNOWN, depth),
        }
    }

    // --- statements
    // ------------------------------------------------------------------

    /// `let name; try { name = init; } catch (e) {}` registering the new
    /// variable: for calls whose signature is unknown (discovered APIs,
    /// methods applied to foreign receivers), where an exception would
    /// otherwise end the program. `name` is undefined if `init` threw.
    pub unsafe fn declare_guarded(
        &self,
        ret: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
        init: Ptr<Expression>,
        type_: JsType,
        prefix: string_view,
    ) {
        let name = self.ctx.builder.fresh_name(prefix);
        *ret.m() = vector::new();
        let _out = rt::guard(ret);
        ret.push_back_move(let_(self.tree(), name, Ptr::null()).cast());
        ret.push_back_move(
            try_(
                self.tree(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[expr_stmt(
                        self.tree(),
                        assign(self.tree(), id(self.tree(), name).cast(), init, AssignOp::Assign).cast(),
                    )
                    .cast()])))
                    .0,
                ),
                string_view::of(c"e"),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                Ptr::null(),
            )
            .cast(),
        );
        self.ctx.declare(name, type_, false);
        record_declared_keys(self.ctx, name, init);
        core::mem::forget(_out);
    }

    /// Declare() or declare_guarded() with the given probability of guarding.
    pub unsafe fn declare_maybe_guarded(
        &self,
        out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
        init: Ptr<Expression>,
        type_: JsType,
        prefix: string_view,
        guard_probability: f64,
    ) {
        if self.rng().chance(guard_probability) {
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                range = self.declare_guarded(init, type_, prefix)
            );
            for s in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                out.push_back_copy(s);
            }
        } else {
            out.push_back_move(self.declare(init, type_, prefix));
        }
    }
}

pub static DECLARE_SHARED_NAME_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_declare_shared_name_chance() {
    DECLARE_SHARED_NAME_CHANCE.p().construct(string_view::of(c"codegen.declare.shared_name_chance"), 0.1, 0.0, 1.0, string_view::of(c"probability that a let or const declaration takes a name of a small shared pool (shadowing) if that is valid at its position"));
}

pub static DECLARE_IMPLICIT_GLOBAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_declare_implicit_global_chance() {
    DECLARE_IMPLICIT_GLOBAL_CHANCE.p().construct(string_view::of(c"codegen.declare.implicit_global_chance"), 0.4, 0.0, 1.0, string_view::of(c"probability that a var statement with a shared name in sloppy code is an assignment to an undeclared name (a new global)"));
}

impl CodeGen {
    // --- statements ------------------------------------------------------------

    /// `let/const/var name = init;` registering the new variable.
    pub unsafe fn declare(&self, init: Ptr<Expression>, type_: JsType, prefix: string_view) -> Ptr<Statement> {
        let r = self.rng();
        let mut name = self.ctx.builder.fresh_name(prefix);
        let mut kind = VariableKind::Let;
        match r.index(10) {
            0 | 1 => {
                kind = VariableKind::Const;
            }
            2 => {
                kind = VariableKind::Var;
            }
            _ => {}
        }
        // Shadowing with a shared name. Only lexical declarations: callers cast
        // the result to a VariableDeclaration, and some turn `const` into `let`.
        if !matches!(kind, VariableKind::Var) && r.chance(DECLARE_SHARED_NAME_CHANCE.p().call()) {
            let shared = self.shared_name(kind, init);
            if !shared.empty() {
                name = shared;
            }
        }
        self.ctx.declare(name, type_, matches!(kind, VariableKind::Const));
        record_declared_keys(self.ctx, name, init);
        declare(self.tree(), kind, name, init).cast()
    }

    /// `var/let/const x = init;` with a name x of a small shared pool, or in
    /// sloppy code `x = init;` for a new global (Fuzzilli's
    /// NamedVariableGenerator). Registers x. nullptr if no such statement is
    /// valid here.
    pub unsafe fn shared_name_statement(&self, init: Ptr<Expression>, type_: JsType) -> Ptr<Statement> {
        let r = self.rng();
        let mut kind = VariableKind::Var;
        match r.index(4) {
            0 => {
                kind = VariableKind::Let;
            }
            1 => {
                kind = VariableKind::Const;
            }
            _ => {}
        }
        if self.ctx.depth > 0 && matches!(kind, VariableKind::Var) {
            kind = if r.coin() { VariableKind::Let } else { VariableKind::Const };
        }
        let name = self.shared_name(kind, init);
        if name.empty() {
            return Ptr::null();
        }
        if matches!(kind, VariableKind::Var)
            && !self.ctx.syntax.strict
            && r.chance(DECLARE_IMPLICIT_GLOBAL_CHANCE.p().call())
            && self.implicit_global_allowed(name)
        {
            // `x = init;` in sloppy code: x becomes a property of the global object.
            self.ctx.declare(name, type_, false);
            return expr_stmt(
                self.tree(),
                assign(self.tree(), id(self.tree(), name).cast(), init, AssignOp::Assign).cast(),
            )
            .cast();
        }
        self.ctx.declare(name, type_, matches!(kind, VariableKind::Const));
        declare(self.tree(), kind, name, init).cast()
    }
}

/// The shared names of Declare(), after Fuzzilli's small pool of custom
/// identifier names (NamedVariableGenerator, CodeGenerators.swift:1650).
pub static SHARED_NAMES: rt::Const<[Ptr<i8>; 6]> = rt::Const::new([
    Ptr::new(c"a".as_ptr()),
    Ptr::new(c"b".as_ptr()),
    Ptr::new(c"c".as_ptr()),
    Ptr::new(c"d".as_ptr()),
    Ptr::new(c"e".as_ptr()),
    Ptr::new(c"f".as_ptr()),
]);

/// True if `node` contains an identifier named `name`.
pub unsafe fn mentions(node: Ptr<Node>, name: string_view) -> bool {
    let mut found = false;
    walk(node, {
        let found = found.p();
        move |n: Ptr<Node>| -> bool {
            let id = n.as_mut::<Identifier, { Identifier::KIND as u8 }>();
            if !id.is_null() && eq(id.name, name) {
                *found.m() = true;
            }
            !*found
        }
    });
    found
}

impl CodeGen {
    /// True if no variable of this mutation and no statement of this block
    /// uses `name`. With `hoists` (a `var`), the statements of the tree block
    /// count even inside nested generated code.
    pub unsafe fn name_is_free_here(&self, name: string_view, hoists: bool) -> bool {
        if self.ctx.body_used || (hoists && self.ctx.depth > 0) {
            return false;
        }
        // A variable of this mutation: it can be in the same block. In a nested
        // block, an outer variable can be used before or after body().
        for v in rt::each(self.ctx.visible.begin_mut().__i, self.ctx.visible.end_mut().__i) {
            if eq(v.name, name) && (self.ctx.depth > 0 || v.binding.is_null()) {
                return false;
            }
        }
        // Earlier statements of this block in this mutation.
        if !self.ctx.out.is_null() {
            let begin = self.ctx.out.begin_mut();
            let end = self.ctx.out.end_mut();
            while !eq_wrap_iter(begin, end) {
                let s = *begin.deref();
                if mentions(s.cast(), name) {
                    return false;
                }
                begin.inc();
            }
        }
        if !self.ctx.slot.valid() || (self.ctx.depth > 0 && !hoists) {
            // A block that this mutation makes: the tree has nothing in it.
            return true;
        }
        // The statements of the tree block, before and after the slot: a new
        // binding would capture their references.
        let begin = self.ctx.slot.list.begin_mut();
        let end = self.ctx.slot.list.end_mut();
        while !eq_wrap_iter(begin, end) {
            let s = *begin.deref();
            if mentions(s.cast(), name) {
                return false;
            }
            begin.inc();
        }
        true
    }

    /// Shared names of Declare(). This function returns a name of the shared
    /// pool for a declaration of `kind` with `init` at this position. It
    /// returns an empty name if such a declaration can be a syntax_error. It
    /// also does so if the declaration can put a reference into a TDZ.
    pub unsafe fn shared_name(&self, kind: VariableKind, init: Ptr<Expression>) -> string_view {
        let name = string_view::from_value(
            *SHARED_NAMES.p().cast::<Ptr<i8>>().add(self.rng().index(rt::len(SHARED_NAMES.p()))),
        );
        let hoists = matches!(kind, VariableKind::Var);
        // The case clauses of a switch share one scope. But each clause has a
        // context of its own, so a sibling clause can declare the name too.
        if self.ctx.syntax.in_switch || mentions(init.cast(), name) || !self.name_is_free_here(name, hoists) {
            return string_view::new();
        }
        if !self.ctx.slot.valid() {
            return name;
        }
        // The tree scopes from the slot. `let x` and `const x` are SyntaxErrors
        // if the scope of the slot declares x (a parameter too). `var x` is a
        // syntax_error if a block between the slot and the var scope declares x.
        // It is also a syntax_error if the var scope has a lexical binding x.
        let analysis = self.ctx.builder.scopes();
        let here = analysis.scope_of(self.ctx.slot.owner);
        if !hoists
            && self.ctx.depth == 0
            && !here.is_null()
            && !here.parent.is_null()
            && (matches!(here.kind, ScopeKind::FunctionBody) || matches!(here.parent.kind, ScopeKind::Catch))
            && raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::contains::<
                string_view,
                map_slot_type<string_view, Ptr<Binding>>,
                (),
            >(&here.parent.by_name, name.p())
        {
            // `function f(x = 1) { let x; }` and `catch (x) { let x; }`.
            return string_view::new();
        }
        let mut scope = here;
        while !scope.is_null() {
            let it = raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::find::<
                string_view,
                map_slot_type<string_view, Ptr<Binding>>,
                StringHash,
            >(&scope.by_name, name.p());
            if ne_const_iterator_2(
                it.p(),
                Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::end::<
                    map_slot_type<string_view, Ptr<Binding>>,
                >(&scope.by_name)),
            ) {
                if !hoists {
                    return if scope == here && self.ctx.depth == 0 { string_view::new() } else { name };
                }
                let b = it.arrow().second;
                let var_like = matches!(b.kind, BindingKind::Var | BindingKind::Parameter | BindingKind::Function);
                return if scope.is_var_scope() && var_like { name } else { string_view::new() };
            }
            if !hoists || scope.is_var_scope() {
                break;
            }
            scope = scope.parent;
        }
        name
    }

    /// True if `x = v;` with this name creates a global property: no binding
    /// of the name is in scope, and no scope is dynamic.
    pub unsafe fn implicit_global_allowed(&self, name: string_view) -> bool {
        // No binding of this name can be in scope. The assignment must create a
        // property of the global object. It must not store to a constant or into
        // the TDZ of a lexical binding.
        for v in rt::each(self.ctx.visible.begin_mut().__i, self.ctx.visible.end_mut().__i) {
            if eq(v.name, name) {
                return false;
            }
        }
        if !self.ctx.slot.valid() {
            return true;
        }
        let analysis = self.ctx.builder.scopes();
        let mut scope = analysis.scope_of(self.ctx.slot.owner);
        while !scope.is_null() {
            if raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::contains::<
                string_view,
                map_slot_type<string_view, Ptr<Binding>>,
                (),
            >(&scope.by_name, name.p())
                || scope.is_dynamic()
            {
                return false;
            }
            scope = scope.parent;
        }
        true
    }

    /// Statements for a nested body (function/loop), via the generator set.
    pub unsafe fn body(
        &self,
        ret: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
        nested: Ptr<GenContext>,
        count: i32,
    ) {
        *ret.m() = vector::new();
        let _body = rt::guard(ret);
        if nested.depth > nested.max_depth {
            core::mem::forget(_body);
            return;
        }
        nested.m().out = ret;
        self.ctx.generators.generate(nested, count, ret);
        nested.m().out = Ptr::null();
        nested.m().body_used = true;
        core::mem::forget(_body);
    }
}

pub static CALL_SPREAD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_call_spread_chance() {
    CALL_SPREAD_CHANCE.p().construct(
        string_view::of(c"codegen.call.spread_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability that a call appends a spread of a visible array variable to its arguments"),
    );
}

pub static CALL_TYPED_ARGUMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_call_typed_argument_chance() {
    CALL_TYPED_ARGUMENT_CHANCE.p().construct(
        string_view::of(c"codegen.call.typed_argument_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that the argument for a typed parameter has the type of the parameter"),
    );
}

impl CodeGen {
    /// Arguments for parameters of the given types: most arguments have the
    /// type of their parameter, the others have any type.
    pub unsafe fn arguments_for(
        &self,
        ret: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
        types: Ptr<vector<u8, allocator<u8>>>,
    ) {
        let r = self.rng();
        *ret.m() = vector::new();
        let _args = rt::guard(ret);
        ret.reserve(types.size());
        for type_ in rt::values(types.begin().__i, types.end().__i) {
            if type_ != js_type::UNKNOWN && r.chance(CALL_TYPED_ARGUMENT_CHANCE.p().call()) {
                // A visible variable of the type first: it gives the same value (and
                // the same map) to each call.
                let id = self.variable(type_);
                ret.push_back_move(if !id.is_null() { id.cast() } else { self.value(type_, 1) });
            } else {
                ret.push_back_move(self.value(js_type::UNKNOWN, 1));
            }
        }
        core::mem::forget(_args);
    }

    /// A call of `callee` with random arguments. If `callee` names a function
    /// with known parameter types (Builder::info_of), the arguments follow them.
    pub unsafe fn call_with_arguments(&self, callee: Ptr<Expression>, max_args: i32) -> Ptr<CallExpression> {
        let mut info: Ptr<BindingInfo> = Ptr::null();
        let id = callee.as_mut::<Identifier, { Identifier::KIND as u8 }>();
        if !id.is_null() {
            info = self.ctx.builder.info_of(id.name);
        }
        let mut args = rt::room!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
        if !info.is_null() && !info.parameters.empty() {
            self.arguments_for(args.p(), info.parameters.p());
        } else {
            self.arguments_i32(args.p(), 0, max_args);
        }
        let _args = rt::guard(args.p());
        if self.rng().chance(CALL_SPREAD_CHANCE.p().call()) {
            let id = self.variable(js_type::ARRAY);
            if !id.is_null() {
                args.push_back_move(spread(self.tree(), id.cast()).cast());
            }
        }
        call(self.tree(), callee, Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0))
    }
}
