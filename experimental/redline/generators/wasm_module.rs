// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/wasm_module.cc, experimental/redline/generators/wasm_module.h

use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::string::{add_str, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::{Place as _, Ptr, Text as _};

/// Value types of the generated modules (their binary encoding).
pub type WasmType = u8;
pub mod wasm_type {
    pub const I32: u8 = 0x7F;
    pub const I64: u8 = 0x7E;
    pub const F32: u8 = 0x7D;
    pub const F64: u8 = 0x7C;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignature {
    pub params: vector<u8, allocator<u8>>,
    /// empty or one value
    pub results: vector<u8, allocator<u8>>,
}

impl WasmSignature {
    #[inline]
    pub unsafe fn new() -> Self { Self { params: vector::new(), results: vector::new() } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { params: vector::new_copy(other.params.p()), results: vector::new_copy(other.results.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { params: vector::new_move(other.params.p()), results: vector::new_move(other.results.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.results.destroy();
        self.params.destroy();
    }
}

rt::forward!(WasmSignature as NewWithZone<Ptr<WasmSignature>, false, (), (), (), false>: new(other: Ptr<WasmSignature>) -> Self = Self::new_copy);

impl rt::Destroy for WasmSignature {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSignature) { WasmSignature::destroy(&*this) }
}

/// A random WebAssembly module, valid by construction, and what the JavaScript
/// side needs to use it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModule {
    pub bytes: vector<u8, allocator<u8>>,
    /// Imported functions "m"."f0", "m"."f1", ... with their signatures.
    pub imports: vector<WasmSignature, allocator<WasmSignature>>,
    /// Exported functions "e0", "e1", ... with their signatures.
    pub functions: vector<WasmSignature, allocator<WasmSignature>>,
    /// Exported mutable globals "g0", "g1", ... with their types.
    pub globals: vector<u8, allocator<u8>>,
    /// exported as "mem"
    pub memory: bool,
    /// exported as "tab"
    pub table: bool,
}

impl WasmModule {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bytes: vector::new(),
            imports: vector::new(),
            functions: vector::new(),
            globals: vector::new(),
            memory: false,
            table: false,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.globals.destroy();
        self.functions.destroy_2();
        self.imports.destroy_2();
        self.bytes.destroy();
    }
}

impl rt::Destroy for WasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmModule) { WasmModule::destroy(&*this) }
}

pub static WASM_MAX_IMPORTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wasm_max_imports() {
    WASM_MAX_IMPORTS.p().construct(
        string_view::of(c"generators.WasmModule.max_imports"),
        5.0,
        0.0,
        2e01,
        string_view::of(c"max imported functions"),
    );
}

pub static WASM_MAX_FUNCTIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wasm_max_functions() {
    WASM_MAX_FUNCTIONS.p().construct(
        string_view::of(c"generators.WasmModule.max_functions"),
        5.0,
        1.0,
        5e01,
        string_view::of(c"max defined functions"),
    );
}

pub static WASM_MAX_GLOBALS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wasm_max_globals() {
    WASM_MAX_GLOBALS.p().construct(
        string_view::of(c"generators.WasmModule.max_globals"),
        1e01,
        0.0,
        5e01,
        string_view::of(c"max globals"),
    );
}

pub static WASM_MAX_MEMORY_PAGES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wasm_max_memory_pages() {
    WASM_MAX_MEMORY_PAGES.p().construct(
        string_view::of(c"generators.WasmModule.max_memory_pages"),
        2.0,
        1.0,
        1e01,
        string_view::of(c"max memory pages"),
    );
}

pub static WASM_MEMORY_PROB: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wasm_memory_prob() {
    WASM_MEMORY_PROB.p().construct(
        string_view::of(c"generators.WasmModule.memory_probability"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of memory"),
    );
}

pub static WASM_TABLE_PROB: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wasm_table_prob() {
    WASM_TABLE_PROB.p().construct(
        string_view::of(c"generators.WasmModule.table_probability"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of table"),
    );
}

pub static WASM_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wasm_max_params() {
    WASM_MAX_PARAMS.p().construct(
        string_view::of(c"generators.WasmModule.max_params"),
        3.0,
        0.0,
        1e01,
        string_view::of(c"max function parameters"),
    );
}

pub static WASM_MAX_LOCALS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wasm_max_locals() {
    WASM_MAX_LOCALS.p().construct(
        string_view::of(c"generators.WasmModule.max_locals"),
        5.0,
        0.0,
        2e01,
        string_view::of(c"max function locals"),
    );
}

pub static WASM_MAX_EXPR_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wasm_max_expr_depth() {
    WASM_MAX_EXPR_DEPTH.p().construct(
        string_view::of(c"generators.WasmModule.max_expr_depth"),
        5.0,
        1.0,
        2e01,
        string_view::of(c"max expression depth"),
    );
}

pub static WASM_MAX_BODY_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wasm_max_body_size() {
    WASM_MAX_BODY_SIZE.p().construct(
        string_view::of(c"generators.WasmModule.max_body_size"),
        2e01,
        1.0,
        2e02,
        string_view::of(c"max body instructions"),
    );
}

pub static WASM_TRAP_MEMORY_PROB: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wasm_trap_memory_prob() {
    WASM_TRAP_MEMORY_PROB.p().construct(
        string_view::of(c"generators.WasmModule.trap_memory_probability"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of unmasked memory access"),
    );
}

pub static WASM_TRAP_DIV_PROB: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wasm_trap_div_prob() {
    WASM_TRAP_DIV_PROB.p().construct(
        string_view::of(c"generators.WasmModule.trap_div_probability"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of non-guarded div/rem"),
    );
}

pub static WASM_TRAP_CONVERT_PROB: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wasm_trap_convert_prob() {
    WASM_TRAP_CONVERT_PROB.p().construct(
        string_view::of(c"generators.WasmModule.trap_convert_probability"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of non-saturating convert"),
    );
}

pub unsafe fn encode_u32(buf: Ptr<vector<u8, allocator<u8>>>, mut value: u32) {
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        buf.push_back_copy(byte);
        if value == 0 {
            break;
        }
    }
}

pub unsafe fn encode_i32(buf: Ptr<vector<u8, allocator<u8>>>, mut value: i32) {
    let mut more = true;
    while more {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        let sign_bit = (byte & 0x40) != 0;
        if (value == 0 && !sign_bit) || (value == -1 && sign_bit) {
            more = false;
        } else {
            byte |= 0x80;
        }
        buf.push_back_copy(byte);
    }
}

pub unsafe fn encode_i64(buf: Ptr<vector<u8, allocator<u8>>>, mut value: isize) {
    let mut more = true;
    while more {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        let sign_bit = (byte & 0x40) != 0;
        if (value == 0 && !sign_bit) || (value == -1 && sign_bit) {
            more = false;
        } else {
            byte |= 0x80;
        }
        buf.push_back_copy(byte);
    }
}

pub unsafe fn encode_f32(buf: Ptr<vector<u8, allocator<u8>>>, value: f32) {
    let bits: u32 = rt::bit_cast(value);
    for i in 0..4usize {
        buf.push_back_move((bits.wrapping_shr((8 * i) as u32) & 0xFF) as u8);
    }
}

pub unsafe fn encode_f64(buf: Ptr<vector<u8, allocator<u8>>>, value: f64) {
    let bits: usize = rt::bit_cast(value);
    for i in 0..8usize {
        buf.push_back_move((bits.wrapping_shr((8 * i) as u32) & 0xFF) as u8);
    }
}

pub unsafe fn encode_string(buf: Ptr<vector<u8, allocator<u8>>>, str_: Ptr<string>) {
    encode_u32(buf, str_.size() as u32);
    for c in rt::values(str_.begin().__i, str_.end().__i) {
        buf.push_back_move(c as u8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBuilder {
    pub r: Ptr<Random>,
    pub sigs: vector<WasmSignature, allocator<WasmSignature>>,
    pub globals: vector<WasmBuilderGlobal, allocator<WasmBuilderGlobal>>,
    pub mem_pages: usize,
}

impl WasmBuilder {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.globals.destroy();
        self.sigs.destroy_2();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBuilderGlobal {
    pub type_: WasmType,
    pub mut_: bool,
}

impl WasmBuilder {
    #[inline]
    pub unsafe fn new(r: Ptr<Random>) -> Self { Self { r, sigs: vector::new(), globals: vector::new(), mem_pages: 0 } }

    #[inline]
    pub unsafe fn build(&self, ret: Ptr<WasmModule>) {
        *ret.m() = WasmModule::new();
        let _m = rt::guard(ret);
        let num_imports = self.r.index((WASM_MAX_IMPORTS.p().as_int() as usize).wrapping_add(1));
        let num_funcs: usize = 1usize.wrapping_add(self.r.index(WASM_MAX_FUNCTIONS.p().as_int() as usize));
        ret.m().memory = self.r.chance(WASM_MEMORY_PROB.p().call());
        ret.m().table = self.r.chance(WASM_TABLE_PROB.p().call());
        let num_globals = self.r.index((WASM_MAX_GLOBALS.p().as_int() as usize).wrapping_add(1));
        for _ in 0..num_imports {
            rt::scoped!(WasmSignature, sig = WasmSignature::new());
            let params = self.r.index((WASM_MAX_PARAMS.p().as_int() as usize).wrapping_add(1));
            for _ in 0..params {
                sig.params.push_back_move(self.random_type_no_i64());
            }
            if self.r.coin() {
                sig.results.push_back_move(self.random_type_no_i64());
            }
            ret.imports.push_back_copy_2(sig.p());
            self.sigs.push_back_copy_2(sig.p());
        }
        for _ in 0..num_funcs {
            rt::scoped!(WasmSignature, sig = WasmSignature::new());
            let params = self.r.index((WASM_MAX_PARAMS.p().as_int() as usize).wrapping_add(1));
            for _ in 0..params {
                sig.params.push_back_move(self.random_type());
            }
            if self.r.coin() {
                sig.results.push_back_move(self.random_type());
            }
            ret.functions.push_back_copy_2(sig.p());
            self.sigs.push_back_copy_2(sig.p());
        }
        for _ in 0..num_globals {
            let type_ = self.random_type();
            let mut_ = self.r.coin();
            self.globals.push_back_move(WasmBuilderGlobal { type_, mut_ });
            if mut_ {
                ret.globals.push_back_copy(type_);
            }
        }
        let b = ret.bytes.p();
        b.insert_str(__wrap_iter::from_ptr(b.end_mut()), initializer_list::<u8>::of(&[0, 0x61, 0x73, 0x6D]));
        b.insert_str(__wrap_iter::from_ptr(b.end_mut()), initializer_list::<u8>::of(&[1, 0, 0, 0]));
        b.push_back_move(1);
        rt::scoped!(vector<u8, allocator<u8>>, sec_types = vector::<u8, allocator<u8>>::new());
        encode_u32(sec_types.p(), self.sigs.size() as u32);
        for sig in rt::each(self.sigs.begin_mut().__i, self.sigs.end_mut().__i) {
            sec_types.push_back_move(0x60);
            encode_u32(sec_types.p(), sig.params.size() as u32);
            for t in rt::values(sig.params.begin().__i, sig.params.end().__i) {
                sec_types.push_back_move(t);
            }
            encode_u32(sec_types.p(), sig.results.size() as u32);
            for t in rt::values(sig.results.begin().__i, sig.results.end().__i) {
                sec_types.push_back_move(t);
            }
        }
        encode_u32(b, sec_types.size() as u32);
        b.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
            __wrap_iter::from_ptr(b.end_mut()),
            sec_types.begin_mut(),
            sec_types.end_mut(),
        );
        if num_imports > 0 {
            b.push_back_move(2);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(sec.p(), num_imports as u32);
            for i in 0..num_imports {
                encode_string(
                    sec.p(),
                    Ptr::to(&mut rt::scoped(string::with_value(c"m".p(), rt::zeroed!(allocator<i8>))).0),
                );
                {
                    rt::temp!(t, string);
                    to_string_usize(t.p().raw(), i);
                    rt::object!(string, t_2 = add_str(c"f".p(), t.live()));
                    encode_string(sec.p(), t_2);
                }
                sec.push_back_move(0);
                encode_u32(sec.p(), i as u32);
            }
            encode_u32(b, sec.size() as u32);
            b.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
                __wrap_iter::from_ptr(b.end_mut()),
                sec.begin_mut(),
                sec.end_mut(),
            );
        }
        if num_funcs > 0 {
            b.push_back_move(3);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(sec.p(), num_funcs as u32);
            for i in 0..num_funcs {
                encode_u32(sec.p(), num_imports.wrapping_add(i) as u32);
            }
            encode_u32(b, sec.size() as u32);
            b.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
                __wrap_iter::from_ptr(b.end_mut()),
                sec.begin_mut(),
                sec.end_mut(),
            );
        }
        if ret.table {
            b.push_back_move(4);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(sec.p(), 1);
            sec.push_back_move(0x70);
            sec.push_back_move(0);
            encode_u32(sec.p(), num_funcs as u32);
            encode_u32(b, sec.size() as u32);
            b.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
                __wrap_iter::from_ptr(b.end_mut()),
                sec.begin_mut(),
                sec.end_mut(),
            );
        }
        if ret.memory {
            b.push_back_move(5);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(sec.p(), 1);
            sec.push_back_move(0);
            self.m().mem_pages = 1usize.wrapping_add(self.r.index(WASM_MAX_MEMORY_PAGES.p().as_int() as usize));
            encode_u32(sec.p(), self.mem_pages as u32);
            encode_u32(b, sec.size() as u32);
            b.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
                __wrap_iter::from_ptr(b.end_mut()),
                sec.begin_mut(),
                sec.end_mut(),
            );
        }
        if num_globals > 0 {
            b.push_back_move(6);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(sec.p(), num_globals as u32);
            for g in rt::each(self.globals.begin_mut().__i, self.globals.end_mut().__i) {
                sec.push_back_move(g.type_);
                sec.push_back_move(if g.mut_ { 1i32 } else { 0i32 } as u8);
                self.emit_const(sec.p(), g.type_);
                sec.push_back_move(0x0B);
            }
            encode_u32(b, sec.size() as u32);
            b.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
                __wrap_iter::from_ptr(b.end_mut()),
                sec.begin_mut(),
                sec.end_mut(),
            );
        }
        {
            b.push_back_move(7);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            let num_exports = num_funcs
                .wrapping_add(if ret.memory { 1i32 } else { 0i32 } as usize)
                .wrapping_add(if ret.table { 1i32 } else { 0i32 } as usize)
                .wrapping_add(ret.globals.size()) as u32;
            encode_u32(sec.p(), num_exports);
            for i in 0..num_funcs {
                {
                    rt::temp!(t, string);
                    to_string_usize(t.p().raw(), i);
                    rt::object!(string, t_2 = add_str(c"e".p(), t.live()));
                    encode_string(sec.p(), t_2);
                }
                sec.push_back_move(0);
                encode_u32(sec.p(), num_imports.wrapping_add(i) as u32);
            }
            if ret.memory {
                encode_string(
                    sec.p(),
                    Ptr::to(&mut rt::scoped(string::with_value(c"mem".p(), rt::zeroed!(allocator<i8>))).0),
                );
                sec.push_back_move(2);
                encode_u32(sec.p(), 0);
            }
            if ret.table {
                encode_string(
                    sec.p(),
                    Ptr::to(&mut rt::scoped(string::with_value(c"tab".p(), rt::zeroed!(allocator<i8>))).0),
                );
                sec.push_back_move(1);
                encode_u32(sec.p(), 0);
            }
            let mut g_idx: usize = 0;
            let mut g_exp: usize = 0;
            for g in rt::each(self.globals.begin_mut().__i, self.globals.end_mut().__i) {
                if g.mut_ {
                    {
                        rt::temp!(t, string);
                        to_string_usize(t.p().raw(), g_exp);
                        rt::object!(string, t_2 = add_str(c"g".p(), t.live()));
                        encode_string(sec.p(), t_2);
                    }
                    g_exp = g_exp.wrapping_add(1);
                    sec.push_back_move(3);
                    encode_u32(sec.p(), g_idx as u32);
                }
                g_idx = g_idx.wrapping_add(1);
            }
            encode_u32(b, sec.size() as u32);
            b.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
                __wrap_iter::from_ptr(b.end_mut()),
                sec.begin_mut(),
                sec.end_mut(),
            );
        }
        if ret.table && num_funcs > 0 {
            b.push_back_move(9);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(sec.p(), 1);
            sec.push_back_move(0);
            sec.push_back_move(0x41);
            encode_i32(sec.p(), 0);
            sec.push_back_move(0x0B);
            encode_u32(sec.p(), num_funcs as u32);
            for i in 0..num_funcs {
                encode_u32(sec.p(), num_imports.wrapping_add(i) as u32);
            }
            encode_u32(b, sec.size() as u32);
            b.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
                __wrap_iter::from_ptr(b.end_mut()),
                sec.begin_mut(),
                sec.end_mut(),
            );
        }
        if num_funcs > 0 {
            b.push_back_move(10);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(sec.p(), num_funcs as u32);
            for i in 0..num_funcs {
                rt::scoped!(vector<u8, allocator<u8>>, code = vector::<u8, allocator<u8>>::new());
                let num_locals = self.r.index((WASM_MAX_LOCALS.p().as_int() as usize).wrapping_add(1));
                rt::scoped!(vector<u8, allocator<u8>>, locals = vector::<u8, allocator<u8>>::new());
                locals.reserve(num_locals);
                for _ in 0..num_locals {
                    locals.push_back_move(self.random_type());
                }
                encode_u32(code.p(), locals.size() as u32);
                for t in rt::values(locals.begin_mut().__i, locals.end_mut().__i) {
                    encode_u32(code.p(), 1);
                    code.push_back_move(t);
                }
                rt::scoped!(vector<u8, allocator<u8>>, all_locals = vector::new_copy(ret.functions.index_mut(i).params.p()));
                all_locals.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
                    __wrap_iter::from_ptr(all_locals.end_mut()),
                    locals.begin_mut(),
                    locals.end_mut(),
                );
                let res: WasmType = if ret.functions.index_mut(i).results.empty() {
                    wasm_type::I32
                } else {
                    *ret.functions.index_mut(i).results.index_mut(0)
                };
                rt::scoped!(vector<u8, allocator<u8>>, block_stack = vector::<u8, allocator<u8>>::new());
                if !ret.functions.index_mut(i).results.empty() {
                    block_stack.push_back_copy(res);
                }
                self.build_expr(
                    code.p(),
                    res,
                    all_locals.p(),
                    WASM_MAX_EXPR_DEPTH.p().as_int(),
                    num_imports.wrapping_add(i),
                    block_stack.p(),
                    ret,
                );
                if ret.functions.index_mut(i).results.empty() {
                    code.push_back_move(0x1A);
                }
                code.push_back_move(0x0B);
                encode_u32(sec.p(), code.size() as u32);
                sec.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
                    __wrap_iter::from_ptr(sec.end_mut()),
                    code.begin_mut(),
                    code.end_mut(),
                );
            }
            encode_u32(b, sec.size() as u32);
            b.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
                __wrap_iter::from_ptr(b.end_mut()),
                sec.begin_mut(),
                sec.end_mut(),
            );
        }
        if ret.memory {
            b.push_back_move(11);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(sec.p(), 1);
            sec.push_back_move(0);
            sec.push_back_move(0x41);
            encode_i32(sec.p(), 0);
            sec.push_back_move(0x0B);
            rt::scoped!(vector<u8, allocator<u8>>, data = vector::<u8, allocator<u8>>::with_n_and_value_2(16, Ptr::to(&mut 0x42)));
            encode_u32(sec.p(), data.size() as u32);
            sec.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
                __wrap_iter::from_ptr(sec.end_mut()),
                data.begin_mut(),
                data.end_mut(),
            );
            encode_u32(b, sec.size() as u32);
            b.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
                __wrap_iter::from_ptr(b.end_mut()),
                sec.begin_mut(),
                sec.end_mut(),
            );
        }
        core::mem::forget(_m);
    }

    #[inline]
    pub unsafe fn random_type(&self) -> WasmType {
        let t = self.r.index(4);
        if t == 0 {
            return wasm_type::I32;
        }
        if t == 1 {
            return wasm_type::I64;
        }
        if t == 2 {
            return wasm_type::F32;
        }
        wasm_type::F64
    }

    #[inline]
    pub unsafe fn random_type_no_i64(&self) -> WasmType {
        let t = self.r.index(3);
        if t == 0 {
            return wasm_type::I32;
        }
        if t == 1 {
            return wasm_type::F32;
        }
        wasm_type::F64
    }

    #[inline]
    pub unsafe fn emit_const(&self, code: Ptr<vector<u8, allocator<u8>>>, type_: WasmType) {
        if type_ == wasm_type::I32 {
            code.push_back_move(0x41);
            encode_i32(code, self.r.range(-1000, 1000) as i32);
        } else if type_ == wasm_type::I64 {
            code.push_back_move(0x42);
            encode_i64(code, self.r.range(-1000, 1000));
        } else if type_ == wasm_type::F32 {
            code.push_back_move(0x43);
            encode_f32(code, (self.r.double() * 100.0) as f32);
        } else {
            code.push_back_move(0x44);
            encode_f64(code, self.r.double() * 100.0);
        }
    }

    #[inline]
    pub unsafe fn build_expr(
        &self,
        code: Ptr<vector<u8, allocator<u8>>>,
        res: WasmType,
        locals: Ptr<vector<u8, allocator<u8>>>,
        depth: i32,
        my_func: usize,
        block_stack: Ptr<vector<u8, allocator<u8>>>,
        m: Ptr<WasmModule>,
    ) {
        if depth <= 0 {
            self.emit_const(code, res);
            return;
        }
        let choice = self.r.index(10);
        match choice {
            1 => {
                rt::scoped!(vector<usize, allocator<usize>>, cands = vector::<usize, allocator<usize>>::new());
                let mut i: usize = 0;
                while i < locals.size() {
                    if *locals.index(i) == res {
                        cands.push_back_copy_usize_2(i);
                    }
                    i = i.wrapping_add(1);
                }
                if !cands.empty() {
                    code.push_back_move(0x20);
                    encode_u32(code, *self.r.pick_mut(cands.p()) as u32);
                    return;
                }
            }
            2 => {
                rt::scoped!(vector<usize, allocator<usize>>, cands = vector::<usize, allocator<usize>>::new());
                let mut i: usize = 0;
                while i < self.globals.size() {
                    if self.globals.index_mut(i).type_ == res {
                        cands.push_back_copy_usize_2(i);
                    }
                    i = i.wrapping_add(1);
                }
                if !cands.empty() {
                    code.push_back_move(0x23);
                    encode_u32(code, *self.r.pick_mut(cands.p()) as u32);
                    return;
                }
            }
            3 => {
                let mut arg_type = res;
                if res == wasm_type::I32 && self.r.coin() {
                    arg_type = self.random_type();
                }
                self.build_expr(code, arg_type, locals, depth - 1, my_func, block_stack, m);
                self.build_expr(code, arg_type, locals, depth - 1, my_func, block_stack, m);
                if res == arg_type && self.r.chance(0.2) {
                    if !self.r.chance(WASM_TRAP_DIV_PROB.p().call()) {
                        if arg_type == wasm_type::I32 {
                            code.push_back_move(0x41);
                            encode_i32(code, 1);
                            code.push_back_move(0x72); // i32.or 1 (never 0)
                            code.push_back_move(0x6E); // i32.div_u
                        } else if arg_type == wasm_type::I64 {
                            code.push_back_move(0x42);
                            encode_i64(code, 1);
                            code.push_back_move(0x84); // i64.or 1 (never 0)
                            code.push_back_move(0x80); // i64.div_u
                        } else if arg_type == wasm_type::F32 {
                            code.push_back_move(0x43);
                            encode_f32(code, 1.0);
                            code.push_back_move(0x92);
                            code.push_back_move(0x95); // f32.div
                        } else {
                            code.push_back_move(0x44);
                            encode_f64(code, 1.0);
                            code.push_back_move(0xA0);
                            code.push_back_move(0xA3); // f64.div
                        }
                    } else if arg_type == wasm_type::I32 {
                        code.push_back_move(0x6D); // i32.div_s
                    } else if arg_type == wasm_type::I64 {
                        code.push_back_move(0x7F); // i64.div_s
                    } else if arg_type == wasm_type::F32 {
                        code.push_back_move(0x95); // f32.div
                    } else {
                        code.push_back_move(0xA3); // f64.div
                    }
                } else if arg_type == wasm_type::I32 {
                    if res == wasm_type::I32 {
                        code.push_back_move(if self.r.coin() { 0x6Ai32 } else { 0x6Bi32 } as u8);
                    } else {
                        code.push_back_move(if self.r.coin() { 0x46i32 } else { 0x47i32 } as u8);
                    }
                } else if arg_type == wasm_type::I64 {
                    if res == wasm_type::I64 {
                        code.push_back_move(if self.r.coin() { 0x7Ci32 } else { 0x7Di32 } as u8);
                    } else {
                        code.push_back_move(if self.r.coin() { 0x51i32 } else { 0x52i32 } as u8);
                    }
                } else if arg_type == wasm_type::F32 {
                    if res == wasm_type::F32 {
                        code.push_back_move(if self.r.coin() { 0x92i32 } else { 0x93i32 } as u8);
                    } else {
                        code.push_back_move(if self.r.coin() { 0x5Bi32 } else { 0x5Ci32 } as u8);
                    }
                } else if res == wasm_type::F64 {
                    code.push_back_move(if self.r.coin() { 0xA0i32 } else { 0xA1i32 } as u8);
                } else {
                    code.push_back_move(if self.r.coin() { 0x61i32 } else { 0x62i32 } as u8);
                }
                return;
            }
            4 => {
                rt::scoped!(vector<usize, allocator<usize>>, cands = vector::<usize, allocator<usize>>::new());
                let mut i: usize = 0;
                while i < self.sigs.size() {
                    if i < my_func
                        && ((self.sigs.index_mut(i).results.empty() && res == wasm_type::I32)
                            || (!self.sigs.index_mut(i).results.empty()
                                && *self.sigs.index_mut(i).results.index_mut(0) == res))
                    {
                        cands.push_back_copy_usize_2(i);
                    }
                    i = i.wrapping_add(1);
                }
                if !cands.empty() {
                    let callee = *self.r.pick_mut(cands.p());
                    let range = self.sigs.index_mut(callee).params.p();
                    for t in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                        self.build_expr(code, t, locals, depth - 1, my_func, block_stack, m);
                    }
                    code.push_back_move(0x10);
                    encode_u32(code, callee as u32);
                    if self.sigs.index_mut(callee).results.empty() {
                        self.emit_const(code, res);
                    }
                    return;
                }
            }
            5 => {
                let mut arg_type = self.random_type();
                self.build_expr(code, arg_type, locals, depth - 1, my_func, block_stack, m);
                if res == wasm_type::I32 && arg_type == wasm_type::I64 {
                    code.push_back_move(0xA7);
                } else if res == wasm_type::I32 && arg_type == wasm_type::F32 {
                    if self.r.chance(WASM_TRAP_CONVERT_PROB.p().call()) {
                        code.push_back_move(0xA8);
                    } else {
                        code.push_back_move(0xFC);
                        encode_u32(code, 0);
                    }
                } else if res == wasm_type::I32 && arg_type == wasm_type::F64 {
                    if self.r.chance(WASM_TRAP_CONVERT_PROB.p().call()) {
                        code.push_back_move(0xAA);
                    } else {
                        code.push_back_move(0xFC);
                        encode_u32(code, 2);
                    }
                } else if res == wasm_type::I64 && arg_type == wasm_type::I32 {
                    code.push_back_move(0xAC);
                } else if res == wasm_type::I64 && arg_type == wasm_type::F32 {
                    if self.r.chance(WASM_TRAP_CONVERT_PROB.p().call()) {
                        code.push_back_move(0xAE);
                    } else {
                        code.push_back_move(0xFC);
                        encode_u32(code, 4);
                    }
                } else if res == wasm_type::I64 && arg_type == wasm_type::F64 {
                    if self.r.chance(WASM_TRAP_CONVERT_PROB.p().call()) {
                        code.push_back_move(0xB0);
                    } else {
                        code.push_back_move(0xFC);
                        encode_u32(code, 6);
                    }
                } else if res == wasm_type::F32 && arg_type == wasm_type::I32 {
                    code.push_back_move(0xB2);
                } else if res == wasm_type::F32 && arg_type == wasm_type::I64 {
                    code.push_back_move(0xB4);
                } else if res == wasm_type::F32 && arg_type == wasm_type::F64 {
                    code.push_back_move(0xB6);
                } else if res == wasm_type::F64 && arg_type == wasm_type::I32 {
                    code.push_back_move(0xB7);
                } else if res == wasm_type::F64 && arg_type == wasm_type::I64 {
                    code.push_back_move(0xB9);
                } else if res == wasm_type::F64 && arg_type == wasm_type::F32 {
                    code.push_back_move(0xBB);
                } else {
                    code.push_back_move(0x1A);
                    self.emit_const(code, res);
                }
                return;
            }
            6 => {
                if m.memory {
                    self.build_expr(code, wasm_type::I32, locals, depth - 1, my_func, block_stack, m);
                    if !self.r.chance(WASM_TRAP_MEMORY_PROB.p().call()) {
                        code.push_back_move(0x41);
                        encode_i32(code, self.mem_pages.wrapping_mul(65536).wrapping_sub(8) as i32);
                        code.push_back_move(0x71);
                    }
                    if res == wasm_type::I32 {
                        code.push_back_move(0x28);
                        encode_u32(code, 2);
                        encode_u32(code, 0);
                    } else if res == wasm_type::I64 {
                        code.push_back_move(0x29);
                        encode_u32(code, 3);
                        encode_u32(code, 0);
                    } else if res == wasm_type::F32 {
                        code.push_back_move(0x2A);
                        encode_u32(code, 2);
                        encode_u32(code, 0);
                    } else {
                        code.push_back_move(0x2B);
                        encode_u32(code, 3);
                        encode_u32(code, 0);
                    }
                    return;
                }
            }
            7 => {
                block_stack.push_back_copy(res);
                code.push_back_move(2);
                code.push_back_move(res);
                self.build_expr(code, res, locals, depth - 1, my_func, block_stack, m);
                code.push_back_move(0x0B);
                block_stack.pop_back();
                return;
            }
            8 => {
                self.build_expr(code, wasm_type::I32, locals, depth - 1, my_func, block_stack, m);
                block_stack.push_back_copy(res);
                code.push_back_move(4);
                code.push_back_move(res);
                self.build_expr(code, res, locals, depth - 1, my_func, block_stack, m);
                code.push_back_move(5);
                self.build_expr(code, res, locals, depth - 1, my_func, block_stack, m);
                code.push_back_move(0x0B);
                block_stack.pop_back();
                return;
            }
            9 => {
                if !block_stack.empty() {
                    rt::scoped!(vector<usize, allocator<usize>>, cands = vector::<usize, allocator<usize>>::new());
                    let mut i: usize = 0;
                    while i < block_stack.size() {
                        if *block_stack.index_mut(block_stack.size().wrapping_sub(1).wrapping_sub(i)) == res {
                            cands.push_back_copy_usize_2(i);
                        }
                        i = i.wrapping_add(1);
                    }
                    if !cands.empty() {
                        self.build_expr(code, res, locals, depth - 1, my_func, block_stack, m);
                        self.build_expr(code, wasm_type::I32, locals, depth - 1, my_func, block_stack, m);
                        code.push_back_move(0x0D);
                        encode_u32(code, *self.r.pick_mut(cands.p()) as u32);
                        return;
                    }
                }
            }
            _ => {}
        }
        self.emit_const(code, res);
    }
}

impl rt::Destroy for WasmBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmBuilder) { WasmBuilder::destroy(&*this) }
}

/// Builds a module from general building blocks: function types, imports,
/// a memory with data, a function table with an element segment, globals and
/// functions whose bodies are typed expression trees (arithmetic,
/// comparisons, conversions, loads and stores, calls, call_indirect, select,
/// blocks, ifs and bounded loops). Calls only go to lower function indices,
/// loops are counted, and memory addresses are masked, so most executions
/// terminate without a trap.
pub unsafe fn random_wasm_module(ret: Ptr<WasmModule>, r: Ptr<Random>) {
    rt::scoped!(WasmBuilder, builder = WasmBuilder::new(r));
    builder.build(ret);
}
