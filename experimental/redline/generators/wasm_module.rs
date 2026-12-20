// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/wasm_module.cc, experimental/redline/generators/wasm_module.h

use crate::include::v8_maybe::Destroy;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::vector;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::random::Random;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::tunable::Tunable;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::NewWithZone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::__wrap_iter;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::add_str;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::libc__::src::src::string::to_string_usize;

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
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn new() -> Self {
        Self { params: vector::<u8, allocator<u8>>::new(), results: vector::<u8, allocator<u8>>::new() }
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            params: vector::<u8, allocator<u8>>::new_copy_vector(&raw const (*other).params),
            results: vector::<u8, allocator<u8>>::new_copy_vector(&raw const (*other).results),
        }
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            params: vector::<u8, allocator<u8>>::new_move(&raw mut (*other).params),
            results: vector::<u8, allocator<u8>>::new_move(&raw mut (*other).results),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<u8, allocator<u8>>::destroy(&raw mut (*this).results);
        vector::<u8, allocator<u8>>::destroy(&raw mut (*this).params);
    }
}

#[cfg(feature = "redline")]
rt::forward!(WasmSignature as NewWithZone<*const WasmSignature, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
#[cfg(feature = "redline")]
rt::forward!(WasmSignature as NewWithZone<*mut WasmSignature, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(WasmSignature as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for WasmSignature {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSignature) { WasmSignature::destroy(this) }
}

/// A random WebAssembly module, valid by construction, and what the JavaScript
/// side needs to use it.
#[cfg(feature = "redline")]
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

#[cfg(feature = "redline")]
impl WasmModule {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bytes: vector::<u8, allocator<u8>>::new(),
            imports: vector::<WasmSignature, allocator<WasmSignature>>::new(),
            functions: vector::<WasmSignature, allocator<WasmSignature>>::new(),
            globals: vector::<u8, allocator<u8>>::new(),
            memory: false,
            table: false,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<u8, allocator<u8>>::destroy(&raw mut (*this).globals);
        vector::<WasmSignature, allocator<WasmSignature>>::destroy_2(&raw mut (*this).functions);
        vector::<WasmSignature, allocator<WasmSignature>>::destroy_2(&raw mut (*this).imports);
        vector::<u8, allocator<u8>>::destroy(&raw mut (*this).bytes);
    }
}

#[cfg(feature = "redline")]
impl rt::Destroy for WasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmModule) { WasmModule::destroy(this) }
}

#[cfg(feature = "redline")]
pub static WASM_MAX_IMPORTS: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_max_imports() {
    Tunable::construct(
        WASM_MAX_IMPORTS.p(),
        string_view::of(c"generators.WasmModule.max_imports"),
        5.0,
        0.0,
        2e01,
        string_view::of(c"max imported functions"),
    );
}

#[cfg(feature = "redline")]
pub static WASM_MAX_FUNCTIONS: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_max_functions() {
    Tunable::construct(
        WASM_MAX_FUNCTIONS.p(),
        string_view::of(c"generators.WasmModule.max_functions"),
        5.0,
        1.0,
        5e01,
        string_view::of(c"max defined functions"),
    );
}

#[cfg(feature = "redline")]
pub static WASM_MAX_GLOBALS: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_max_globals() {
    Tunable::construct(
        WASM_MAX_GLOBALS.p(),
        string_view::of(c"generators.WasmModule.max_globals"),
        1e01,
        0.0,
        5e01,
        string_view::of(c"max globals"),
    );
}

#[cfg(feature = "redline")]
pub static WASM_MAX_MEMORY_PAGES: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_max_memory_pages() {
    Tunable::construct(
        WASM_MAX_MEMORY_PAGES.p(),
        string_view::of(c"generators.WasmModule.max_memory_pages"),
        2.0,
        1.0,
        1e01,
        string_view::of(c"max memory pages"),
    );
}

#[cfg(feature = "redline")]
pub static WASM_MEMORY_PROB: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_memory_prob() {
    Tunable::construct(
        WASM_MEMORY_PROB.p(),
        string_view::of(c"generators.WasmModule.memory_probability"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of memory"),
    );
}

#[cfg(feature = "redline")]
pub static WASM_TABLE_PROB: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_table_prob() {
    Tunable::construct(
        WASM_TABLE_PROB.p(),
        string_view::of(c"generators.WasmModule.table_probability"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of table"),
    );
}

#[cfg(feature = "redline")]
pub static WASM_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_max_params() {
    Tunable::construct(
        WASM_MAX_PARAMS.p(),
        string_view::of(c"generators.WasmModule.max_params"),
        3.0,
        0.0,
        1e01,
        string_view::of(c"max function parameters"),
    );
}

#[cfg(feature = "redline")]
pub static WASM_MAX_LOCALS: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_max_locals() {
    Tunable::construct(
        WASM_MAX_LOCALS.p(),
        string_view::of(c"generators.WasmModule.max_locals"),
        5.0,
        0.0,
        2e01,
        string_view::of(c"max function locals"),
    );
}

#[cfg(feature = "redline")]
pub static WASM_MAX_EXPR_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_max_expr_depth() {
    Tunable::construct(
        WASM_MAX_EXPR_DEPTH.p(),
        string_view::of(c"generators.WasmModule.max_expr_depth"),
        5.0,
        1.0,
        2e01,
        string_view::of(c"max expression depth"),
    );
}

#[cfg(feature = "redline")]
pub static WASM_MAX_BODY_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_max_body_size() {
    Tunable::construct(
        WASM_MAX_BODY_SIZE.p(),
        string_view::of(c"generators.WasmModule.max_body_size"),
        2e01,
        1.0,
        2e02,
        string_view::of(c"max body instructions"),
    );
}

#[cfg(feature = "redline")]
pub static WASM_TRAP_MEMORY_PROB: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_trap_memory_prob() {
    Tunable::construct(
        WASM_TRAP_MEMORY_PROB.p(),
        string_view::of(c"generators.WasmModule.trap_memory_probability"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of unmasked memory access"),
    );
}

#[cfg(feature = "redline")]
pub static WASM_TRAP_DIV_PROB: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_trap_div_prob() {
    Tunable::construct(
        WASM_TRAP_DIV_PROB.p(),
        string_view::of(c"generators.WasmModule.trap_div_probability"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of non-guarded div/rem"),
    );
}

#[cfg(feature = "redline")]
pub static WASM_TRAP_CONVERT_PROB: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_trap_convert_prob() {
    Tunable::construct(
        WASM_TRAP_CONVERT_PROB.p(),
        string_view::of(c"generators.WasmModule.trap_convert_probability"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability of non-saturating convert"),
    );
}

pub unsafe fn encode_u32(buf: *mut vector<u8, allocator<u8>>, mut value: u32) {
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        vector::<u8, allocator<u8>>::push_back_copy_4(buf, byte);
        if value == 0 {
            break;
        }
    }
}

pub unsafe fn encode_i32(buf: *mut vector<u8, allocator<u8>>, mut value: i32) {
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
        vector::<u8, allocator<u8>>::push_back_copy_4(buf, byte);
    }
}

pub unsafe fn encode_i64(buf: *mut vector<u8, allocator<u8>>, mut value: isize) {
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
        vector::<u8, allocator<u8>>::push_back_copy_4(buf, byte);
    }
}

pub unsafe fn encode_f32(buf: *mut vector<u8, allocator<u8>>, value: f32) {
    let bits: u32 = rt::bit_cast(value);
    for i in 0..4usize {
        vector::<u8, allocator<u8>>::push_back_move_3(buf, (bits.wrapping_shr((8 * i) as u32) & 0xFF) as u8);
    }
}

pub unsafe fn encode_f64(buf: *mut vector<u8, allocator<u8>>, value: f64) {
    let bits: usize = rt::bit_cast(value);
    for i in 0..8usize {
        vector::<u8, allocator<u8>>::push_back_move_3(buf, (bits.wrapping_shr((8 * i) as u32) & 0xFF) as u8);
    }
}

pub unsafe fn encode_string(buf: *mut vector<u8, allocator<u8>>, str_: *const string) {
    encode_u32(buf, string::size(str_) as u32);
    for c in rt::values(string::begin(str_).__i, string::end(str_).__i) {
        vector::<u8, allocator<u8>>::push_back_move_3(buf, c as u8);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBuilder {
    pub r: *mut Random,
    pub sigs: vector<WasmSignature, allocator<WasmSignature>>,
    pub globals: vector<WasmBuilderGlobal, allocator<WasmBuilderGlobal>>,
    pub mem_pages: usize,
}

#[cfg(feature = "redline")]
impl WasmBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<WasmBuilderGlobal, allocator<WasmBuilderGlobal>>::destroy(&raw mut (*this).globals);
        vector::<WasmSignature, allocator<WasmSignature>>::destroy_2(&raw mut (*this).sigs);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBuilderGlobal {
    pub type_: WasmType,
    pub mut_: bool,
}

#[cfg(feature = "redline")]
impl WasmBuilder {
    #[inline]
    pub unsafe fn new(r: *mut Random) -> Self {
        Self {
            r,
            sigs: vector::<WasmSignature, allocator<WasmSignature>>::new(),
            globals: vector::<WasmBuilderGlobal, allocator<WasmBuilderGlobal>>::new(),
            mem_pages: 0,
        }
    }

    #[inline]
    pub unsafe fn build(ret: *mut WasmModule, this: *mut Self) {
        *ret = WasmModule::new();
        let _m = rt::guard(ret);
        let num_imports = Random::index((*this).r, (Tunable::as_int(WASM_MAX_IMPORTS.p()) as usize).wrapping_add(1));
        let num_funcs: usize =
            1usize.wrapping_add(Random::index((*this).r, Tunable::as_int(WASM_MAX_FUNCTIONS.p()) as usize));
        (*ret).memory = Random::chance((*this).r, Tunable::call(WASM_MEMORY_PROB.p()));
        (*ret).table = Random::chance((*this).r, Tunable::call(WASM_TABLE_PROB.p()));
        let num_globals = Random::index((*this).r, (Tunable::as_int(WASM_MAX_GLOBALS.p()) as usize).wrapping_add(1));
        for _ in 0..num_imports {
            rt::scoped!(WasmSignature, sig = WasmSignature::new());
            let params = Random::index((*this).r, (Tunable::as_int(WASM_MAX_PARAMS.p()) as usize).wrapping_add(1));
            for _ in 0..params {
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sig.params, Self::random_type_no_i64(this));
            }
            if Random::coin((*this).r) {
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sig.results, Self::random_type_no_i64(this));
            }
            vector::<WasmSignature, allocator<WasmSignature>>::push_back_copy_3(
                &raw mut (*ret).imports,
                &raw const sig,
            );
            vector::<WasmSignature, allocator<WasmSignature>>::push_back_copy_3(&raw mut (*this).sigs, &raw const sig);
        }
        for _ in 0..num_funcs {
            rt::scoped!(WasmSignature, sig = WasmSignature::new());
            let params = Random::index((*this).r, (Tunable::as_int(WASM_MAX_PARAMS.p()) as usize).wrapping_add(1));
            for _ in 0..params {
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sig.params, Self::random_type(this));
            }
            if Random::coin((*this).r) {
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sig.results, Self::random_type(this));
            }
            vector::<WasmSignature, allocator<WasmSignature>>::push_back_copy_3(
                &raw mut (*ret).functions,
                &raw const sig,
            );
            vector::<WasmSignature, allocator<WasmSignature>>::push_back_copy_3(&raw mut (*this).sigs, &raw const sig);
        }
        for _ in 0..num_globals {
            let type_ = Self::random_type(this);
            let mut_ = Random::coin((*this).r);
            vector::<WasmBuilderGlobal, allocator<WasmBuilderGlobal>>::push_back_move(
                &raw mut (*this).globals,
                WasmBuilderGlobal { type_, mut_ },
            );
            if mut_ {
                vector::<u8, allocator<u8>>::push_back_copy_4(&raw mut (*ret).globals, type_);
            }
        }
        let b = &raw mut (*ret).bytes;
        vector::<u8, allocator<u8>>::insert_str(
            b,
            __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(b)),
            initializer_list::<u8>::of(&[0, 0x61, 0x73, 0x6D]),
        );
        vector::<u8, allocator<u8>>::insert_str(
            b,
            __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(b)),
            initializer_list::<u8>::of(&[1, 0, 0, 0]),
        );
        vector::<u8, allocator<u8>>::push_back_move_3(b, 1);
        rt::scoped!(vector<u8, allocator<u8>>, sec_types = vector::<u8, allocator<u8>>::new());
        encode_u32(
            &raw mut sec_types,
            vector::<WasmSignature, allocator<WasmSignature>>::size(&raw const (*this).sigs) as u32,
        );
        for sig in rt::each(
            vector::<WasmSignature, allocator<WasmSignature>>::begin_mut(&raw mut (*this).sigs).__i,
            vector::<WasmSignature, allocator<WasmSignature>>::end_mut(&raw mut (*this).sigs).__i,
        ) {
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec_types, 0x60);
            encode_u32(&raw mut sec_types, vector::<u8, allocator<u8>>::size(&raw const (*sig).params) as u32);
            for t in rt::values(
                vector::<u8, allocator<u8>>::begin(&raw const (*sig).params).__i,
                vector::<u8, allocator<u8>>::end(&raw const (*sig).params).__i,
            ) {
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec_types, t);
            }
            encode_u32(&raw mut sec_types, vector::<u8, allocator<u8>>::size(&raw const (*sig).results) as u32);
            for t in rt::values(
                vector::<u8, allocator<u8>>::begin(&raw const (*sig).results).__i,
                vector::<u8, allocator<u8>>::end(&raw const (*sig).results).__i,
            ) {
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec_types, t);
            }
        }
        encode_u32(b, vector::<u8, allocator<u8>>::size(&raw const sec_types) as u32);
        vector::<u8, allocator<u8>>::insert_copy_with_last_wrap_iter_wrap_iter(
            b,
            __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(b)),
            vector::<u8, allocator<u8>>::begin_mut(&raw mut sec_types),
            vector::<u8, allocator<u8>>::end_mut(&raw mut sec_types),
        );
        if num_imports > 0 {
            vector::<u8, allocator<u8>>::push_back_move_3(b, 2);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(&raw mut sec, num_imports as u32);
            for i in 0..num_imports {
                encode_string(&raw mut sec, &rt::scoped(string::with_s(c"m".as_ptr(), rt::zeroed!(allocator<i8>))).0);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"f".as_ptr(), {
                        to_string_usize(t.p(), i);
                        t.live()
                    });
                    encode_string(&raw mut sec, t_2.live());
                }
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, 0);
                encode_u32(&raw mut sec, i as u32);
            }
            encode_u32(b, vector::<u8, allocator<u8>>::size(&raw const sec) as u32);
            vector::<u8, allocator<u8>>::insert_copy_with_last_wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(b)),
                vector::<u8, allocator<u8>>::begin_mut(&raw mut sec),
                vector::<u8, allocator<u8>>::end_mut(&raw mut sec),
            );
        }
        if num_funcs > 0 {
            vector::<u8, allocator<u8>>::push_back_move_3(b, 3);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(&raw mut sec, num_funcs as u32);
            for i in 0..num_funcs {
                encode_u32(&raw mut sec, num_imports.wrapping_add(i) as u32);
            }
            encode_u32(b, vector::<u8, allocator<u8>>::size(&raw const sec) as u32);
            vector::<u8, allocator<u8>>::insert_copy_with_last_wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(b)),
                vector::<u8, allocator<u8>>::begin_mut(&raw mut sec),
                vector::<u8, allocator<u8>>::end_mut(&raw mut sec),
            );
        }
        if (*ret).table {
            vector::<u8, allocator<u8>>::push_back_move_3(b, 4);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(&raw mut sec, 1);
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, 0x70);
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, 0);
            encode_u32(&raw mut sec, num_funcs as u32);
            encode_u32(b, vector::<u8, allocator<u8>>::size(&raw const sec) as u32);
            vector::<u8, allocator<u8>>::insert_copy_with_last_wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(b)),
                vector::<u8, allocator<u8>>::begin_mut(&raw mut sec),
                vector::<u8, allocator<u8>>::end_mut(&raw mut sec),
            );
        }
        if (*ret).memory {
            vector::<u8, allocator<u8>>::push_back_move_3(b, 5);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(&raw mut sec, 1);
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, 0);
            (*this).mem_pages =
                1usize.wrapping_add(Random::index((*this).r, Tunable::as_int(WASM_MAX_MEMORY_PAGES.p()) as usize));
            encode_u32(&raw mut sec, (*this).mem_pages as u32);
            encode_u32(b, vector::<u8, allocator<u8>>::size(&raw const sec) as u32);
            vector::<u8, allocator<u8>>::insert_copy_with_last_wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(b)),
                vector::<u8, allocator<u8>>::begin_mut(&raw mut sec),
                vector::<u8, allocator<u8>>::end_mut(&raw mut sec),
            );
        }
        if num_globals > 0 {
            vector::<u8, allocator<u8>>::push_back_move_3(b, 6);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(&raw mut sec, num_globals as u32);
            for g in rt::each(
                vector::<WasmBuilderGlobal, allocator<WasmBuilderGlobal>>::begin_mut(&raw mut (*this).globals).__i,
                vector::<WasmBuilderGlobal, allocator<WasmBuilderGlobal>>::end_mut(&raw mut (*this).globals).__i,
            ) {
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, (*g).type_);
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, if (*g).mut_ { 1i32 } else { 0i32 } as u8);
                Self::emit_const(this, &raw mut sec, (*g).type_);
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, 0x0B);
            }
            encode_u32(b, vector::<u8, allocator<u8>>::size(&raw const sec) as u32);
            vector::<u8, allocator<u8>>::insert_copy_with_last_wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(b)),
                vector::<u8, allocator<u8>>::begin_mut(&raw mut sec),
                vector::<u8, allocator<u8>>::end_mut(&raw mut sec),
            );
        }
        {
            vector::<u8, allocator<u8>>::push_back_move_3(b, 7);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            let num_exports = num_funcs
                .wrapping_add(if (*ret).memory { 1i32 } else { 0i32 } as usize)
                .wrapping_add(if (*ret).table { 1i32 } else { 0i32 } as usize)
                .wrapping_add(vector::<u8, allocator<u8>>::size(&raw const (*ret).globals))
                as u32;
            encode_u32(&raw mut sec, num_exports);
            for i in 0..num_funcs {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"e".as_ptr(), {
                        to_string_usize(t.p(), i);
                        t.live()
                    });
                    encode_string(&raw mut sec, t_2.live());
                }
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, 0);
                encode_u32(&raw mut sec, num_imports.wrapping_add(i) as u32);
            }
            if (*ret).memory {
                encode_string(&raw mut sec, &rt::scoped(string::with_s(c"mem".as_ptr(), rt::zeroed!(allocator<i8>))).0);
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, 2);
                encode_u32(&raw mut sec, 0);
            }
            if (*ret).table {
                encode_string(&raw mut sec, &rt::scoped(string::with_s(c"tab".as_ptr(), rt::zeroed!(allocator<i8>))).0);
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, 1);
                encode_u32(&raw mut sec, 0);
            }
            let mut g_idx: usize = 0;
            let mut g_exp: usize = 0;
            for g in rt::each(
                vector::<WasmBuilderGlobal, allocator<WasmBuilderGlobal>>::begin_mut(&raw mut (*this).globals).__i,
                vector::<WasmBuilderGlobal, allocator<WasmBuilderGlobal>>::end_mut(&raw mut (*this).globals).__i,
            ) {
                if (*g).mut_ {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        add_str(t_2.p(), c"g".as_ptr(), {
                            to_string_usize(t.p(), g_exp);
                            t.live()
                        });
                        encode_string(&raw mut sec, t_2.live());
                    }
                    g_exp = g_exp.wrapping_add(1);
                    vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, 3);
                    encode_u32(&raw mut sec, g_idx as u32);
                }
                g_idx = g_idx.wrapping_add(1);
            }
            encode_u32(b, vector::<u8, allocator<u8>>::size(&raw const sec) as u32);
            vector::<u8, allocator<u8>>::insert_copy_with_last_wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(b)),
                vector::<u8, allocator<u8>>::begin_mut(&raw mut sec),
                vector::<u8, allocator<u8>>::end_mut(&raw mut sec),
            );
        }
        if (*ret).table && num_funcs > 0 {
            vector::<u8, allocator<u8>>::push_back_move_3(b, 9);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(&raw mut sec, 1);
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, 0);
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, 0x41);
            encode_i32(&raw mut sec, 0);
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, 0x0B);
            encode_u32(&raw mut sec, num_funcs as u32);
            for i in 0..num_funcs {
                encode_u32(&raw mut sec, num_imports.wrapping_add(i) as u32);
            }
            encode_u32(b, vector::<u8, allocator<u8>>::size(&raw const sec) as u32);
            vector::<u8, allocator<u8>>::insert_copy_with_last_wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(b)),
                vector::<u8, allocator<u8>>::begin_mut(&raw mut sec),
                vector::<u8, allocator<u8>>::end_mut(&raw mut sec),
            );
        }
        if num_funcs > 0 {
            vector::<u8, allocator<u8>>::push_back_move_3(b, 10);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(&raw mut sec, num_funcs as u32);
            for i in 0..num_funcs {
                rt::scoped!(vector<u8, allocator<u8>>, code = vector::<u8, allocator<u8>>::new());
                let num_locals =
                    Random::index((*this).r, (Tunable::as_int(WASM_MAX_LOCALS.p()) as usize).wrapping_add(1));
                rt::scoped!(vector<u8, allocator<u8>>, locals = vector::<u8, allocator<u8>>::new());
                vector::<u8, allocator<u8>>::reserve_4(&raw mut locals, num_locals);
                for _ in 0..num_locals {
                    vector::<u8, allocator<u8>>::push_back_move_3(&raw mut locals, Self::random_type(this));
                }
                encode_u32(&raw mut code, vector::<u8, allocator<u8>>::size(&raw const locals) as u32);
                for t in rt::values(
                    vector::<u8, allocator<u8>>::begin_mut(&raw mut locals).__i,
                    vector::<u8, allocator<u8>>::end_mut(&raw mut locals).__i,
                ) {
                    encode_u32(&raw mut code, 1);
                    vector::<u8, allocator<u8>>::push_back_move_3(&raw mut code, t);
                }
                rt::scoped!(vector<u8, allocator<u8>>, all_locals = vector::<u8, allocator<u8>>::new_copy_vector(&raw const (*vector::<WasmSignature, allocator<WasmSignature>>::index_mut(&raw mut (*ret).functions, i)).params));
                vector::<u8, allocator<u8>>::insert_copy_with_last_wrap_iter_wrap_iter(
                    &raw mut all_locals,
                    __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(&raw mut all_locals)),
                    vector::<u8, allocator<u8>>::begin_mut(&raw mut locals),
                    vector::<u8, allocator<u8>>::end_mut(&raw mut locals),
                );
                let res: WasmType = if vector::<u8, allocator<u8>>::empty(
                    &raw const (*vector::<WasmSignature, allocator<WasmSignature>>::index_mut(
                        &raw mut (*ret).functions,
                        i,
                    ))
                    .results,
                ) {
                    wasm_type::I32
                } else {
                    *vector::<u8, allocator<u8>>::index_mut(
                        &raw mut (*vector::<WasmSignature, allocator<WasmSignature>>::index_mut(
                            &raw mut (*ret).functions,
                            i,
                        ))
                        .results,
                        0,
                    )
                };
                rt::scoped!(vector<u8, allocator<u8>>, block_stack = vector::<u8, allocator<u8>>::new());
                if !vector::<u8, allocator<u8>>::empty(
                    &raw const (*vector::<WasmSignature, allocator<WasmSignature>>::index_mut(
                        &raw mut (*ret).functions,
                        i,
                    ))
                    .results,
                ) {
                    vector::<u8, allocator<u8>>::push_back_copy_4(&raw mut block_stack, res);
                }
                Self::build_expr(
                    this,
                    &raw mut code,
                    res,
                    &raw const all_locals,
                    Tunable::as_int(WASM_MAX_EXPR_DEPTH.p()),
                    num_imports.wrapping_add(i),
                    &raw mut block_stack,
                    ret,
                );
                if vector::<u8, allocator<u8>>::empty(
                    &raw const (*vector::<WasmSignature, allocator<WasmSignature>>::index_mut(
                        &raw mut (*ret).functions,
                        i,
                    ))
                    .results,
                ) {
                    vector::<u8, allocator<u8>>::push_back_move_3(&raw mut code, 0x1A);
                }
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut code, 0x0B);
                encode_u32(&raw mut sec, vector::<u8, allocator<u8>>::size(&raw const code) as u32);
                vector::<u8, allocator<u8>>::insert_copy_with_last_wrap_iter_wrap_iter(
                    &raw mut sec,
                    __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(&raw mut sec)),
                    vector::<u8, allocator<u8>>::begin_mut(&raw mut code),
                    vector::<u8, allocator<u8>>::end_mut(&raw mut code),
                );
            }
            encode_u32(b, vector::<u8, allocator<u8>>::size(&raw const sec) as u32);
            vector::<u8, allocator<u8>>::insert_copy_with_last_wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(b)),
                vector::<u8, allocator<u8>>::begin_mut(&raw mut sec),
                vector::<u8, allocator<u8>>::end_mut(&raw mut sec),
            );
        }
        if (*ret).memory {
            vector::<u8, allocator<u8>>::push_back_move_3(b, 11);
            rt::scoped!(vector<u8, allocator<u8>>, sec = vector::<u8, allocator<u8>>::new());
            encode_u32(&raw mut sec, 1);
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, 0);
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, 0x41);
            encode_i32(&raw mut sec, 0);
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut sec, 0x0B);
            rt::scoped!(vector<u8, allocator<u8>>, data = vector::<u8, allocator<u8>>::with_n_and_x_2(16, &0x42));
            encode_u32(&raw mut sec, vector::<u8, allocator<u8>>::size(&raw const data) as u32);
            vector::<u8, allocator<u8>>::insert_copy_with_last_wrap_iter_wrap_iter(
                &raw mut sec,
                __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(&raw mut sec)),
                vector::<u8, allocator<u8>>::begin_mut(&raw mut data),
                vector::<u8, allocator<u8>>::end_mut(&raw mut data),
            );
            encode_u32(b, vector::<u8, allocator<u8>>::size(&raw const sec) as u32);
            vector::<u8, allocator<u8>>::insert_copy_with_last_wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(b)),
                vector::<u8, allocator<u8>>::begin_mut(&raw mut sec),
                vector::<u8, allocator<u8>>::end_mut(&raw mut sec),
            );
        }
        core::mem::forget(_m);
    }

    #[inline]
    pub unsafe fn random_type(this: *mut Self) -> WasmType {
        let t = Random::index((*this).r, 4);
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
    pub unsafe fn random_type_no_i64(this: *mut Self) -> WasmType {
        let t = Random::index((*this).r, 3);
        if t == 0 {
            return wasm_type::I32;
        }
        if t == 1 {
            return wasm_type::F32;
        }
        wasm_type::F64
    }

    #[inline]
    pub unsafe fn emit_const(this: *mut Self, code: *mut vector<u8, allocator<u8>>, type_: WasmType) {
        if type_ == wasm_type::I32 {
            vector::<u8, allocator<u8>>::push_back_move_3(code, 0x41);
            encode_i32(code, Random::range((*this).r, -1000, 1000) as i32);
        } else if type_ == wasm_type::I64 {
            vector::<u8, allocator<u8>>::push_back_move_3(code, 0x42);
            encode_i64(code, Random::range((*this).r, -1000, 1000));
        } else if type_ == wasm_type::F32 {
            vector::<u8, allocator<u8>>::push_back_move_3(code, 0x43);
            encode_f32(code, (Random::double((*this).r) * 100.0) as f32);
        } else {
            vector::<u8, allocator<u8>>::push_back_move_3(code, 0x44);
            encode_f64(code, Random::double((*this).r) * 100.0);
        }
    }

    #[inline]
    pub unsafe fn build_expr(
        this: *mut Self,
        code: *mut vector<u8, allocator<u8>>,
        res: WasmType,
        locals: *const vector<u8, allocator<u8>>,
        depth: i32,
        my_func: usize,
        block_stack: *mut vector<u8, allocator<u8>>,
        m: *const WasmModule,
    ) {
        if depth <= 0 {
            Self::emit_const(this, code, res);
            return;
        }
        let choice = Random::index((*this).r, 10);
        match choice {
            1 => {
                rt::scoped!(vector<usize, allocator<usize>>, cands = vector::<usize, allocator<usize>>::new());
                let mut i: usize = 0;
                while i < vector::<u8, allocator<u8>>::size(locals) {
                    if *vector::<u8, allocator<u8>>::index(locals, i) == res {
                        vector::<usize, allocator<usize>>::push_back_copy_usize_2(&raw mut cands, i);
                    }
                    i = i.wrapping_add(1);
                }
                if !vector::<usize, allocator<usize>>::empty(&raw const cands) {
                    vector::<u8, allocator<u8>>::push_back_move_3(code, 0x20);
                    encode_u32(code, *Random::pick_mut::<usize>((*this).r, &raw mut cands) as u32);
                    return;
                }
            }
            2 => {
                rt::scoped!(vector<usize, allocator<usize>>, cands = vector::<usize, allocator<usize>>::new());
                let mut i: usize = 0;
                while i < vector::<WasmBuilderGlobal, allocator<WasmBuilderGlobal>>::size(&raw const (*this).globals) {
                    if (*vector::<WasmBuilderGlobal, allocator<WasmBuilderGlobal>>::index_mut(
                        &raw mut (*this).globals,
                        i,
                    ))
                    .type_
                        == res
                    {
                        vector::<usize, allocator<usize>>::push_back_copy_usize_2(&raw mut cands, i);
                    }
                    i = i.wrapping_add(1);
                }
                if !vector::<usize, allocator<usize>>::empty(&raw const cands) {
                    vector::<u8, allocator<u8>>::push_back_move_3(code, 0x23);
                    encode_u32(code, *Random::pick_mut::<usize>((*this).r, &raw mut cands) as u32);
                    return;
                }
            }
            3 => {
                let mut arg_type = res;
                if res == wasm_type::I32 && Random::coin((*this).r) {
                    arg_type = Self::random_type(this);
                }
                Self::build_expr(this, code, arg_type, locals, depth - 1, my_func, block_stack, m);
                Self::build_expr(this, code, arg_type, locals, depth - 1, my_func, block_stack, m);
                if res == arg_type && Random::chance((*this).r, 0.2) {
                    if !Random::chance((*this).r, Tunable::call(WASM_TRAP_DIV_PROB.p())) {
                        if arg_type == wasm_type::I32 {
                            vector::<u8, allocator<u8>>::push_back_move_3(code, 0x41);
                            encode_i32(code, 1);
                            vector::<u8, allocator<u8>>::push_back_move_3(code, 0x72); // i32.or 1 (never 0)
                            vector::<u8, allocator<u8>>::push_back_move_3(code, 0x6E); // i32.div_u
                        } else if arg_type == wasm_type::I64 {
                            vector::<u8, allocator<u8>>::push_back_move_3(code, 0x42);
                            encode_i64(code, 1);
                            vector::<u8, allocator<u8>>::push_back_move_3(code, 0x84); // i64.or 1 (never 0)
                            vector::<u8, allocator<u8>>::push_back_move_3(code, 0x80); // i64.div_u
                        } else if arg_type == wasm_type::F32 {
                            vector::<u8, allocator<u8>>::push_back_move_3(code, 0x43);
                            encode_f32(code, 1.0);
                            vector::<u8, allocator<u8>>::push_back_move_3(code, 0x92);
                            vector::<u8, allocator<u8>>::push_back_move_3(code, 0x95); // f32.div
                        } else {
                            vector::<u8, allocator<u8>>::push_back_move_3(code, 0x44);
                            encode_f64(code, 1.0);
                            vector::<u8, allocator<u8>>::push_back_move_3(code, 0xA0);
                            vector::<u8, allocator<u8>>::push_back_move_3(code, 0xA3); // f64.div
                        }
                    } else if arg_type == wasm_type::I32 {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0x6D); // i32.div_s
                    } else if arg_type == wasm_type::I64 {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0x7F); // i64.div_s
                    } else if arg_type == wasm_type::F32 {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0x95); // f32.div
                    } else {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0xA3); // f64.div
                    }
                } else if arg_type == wasm_type::I32 {
                    if res == wasm_type::I32 {
                        vector::<u8, allocator<u8>>::push_back_move_3(
                            code,
                            if Random::coin((*this).r) { 0x6Ai32 } else { 0x6Bi32 } as u8,
                        );
                    } else {
                        vector::<u8, allocator<u8>>::push_back_move_3(
                            code,
                            if Random::coin((*this).r) { 0x46i32 } else { 0x47i32 } as u8,
                        );
                    }
                } else if arg_type == wasm_type::I64 {
                    if res == wasm_type::I64 {
                        vector::<u8, allocator<u8>>::push_back_move_3(
                            code,
                            if Random::coin((*this).r) { 0x7Ci32 } else { 0x7Di32 } as u8,
                        );
                    } else {
                        vector::<u8, allocator<u8>>::push_back_move_3(
                            code,
                            if Random::coin((*this).r) { 0x51i32 } else { 0x52i32 } as u8,
                        );
                    }
                } else if arg_type == wasm_type::F32 {
                    if res == wasm_type::F32 {
                        vector::<u8, allocator<u8>>::push_back_move_3(
                            code,
                            if Random::coin((*this).r) { 0x92i32 } else { 0x93i32 } as u8,
                        );
                    } else {
                        vector::<u8, allocator<u8>>::push_back_move_3(
                            code,
                            if Random::coin((*this).r) { 0x5Bi32 } else { 0x5Ci32 } as u8,
                        );
                    }
                } else if res == wasm_type::F64 {
                    vector::<u8, allocator<u8>>::push_back_move_3(
                        code,
                        if Random::coin((*this).r) { 0xA0i32 } else { 0xA1i32 } as u8,
                    );
                } else {
                    vector::<u8, allocator<u8>>::push_back_move_3(
                        code,
                        if Random::coin((*this).r) { 0x61i32 } else { 0x62i32 } as u8,
                    );
                }
                return;
            }
            4 => {
                rt::scoped!(vector<usize, allocator<usize>>, cands = vector::<usize, allocator<usize>>::new());
                let mut i: usize = 0;
                while i < vector::<WasmSignature, allocator<WasmSignature>>::size(&raw const (*this).sigs) {
                    if i < my_func
                        && ((vector::<u8, allocator<u8>>::empty(
                            &raw const (*vector::<WasmSignature, allocator<WasmSignature>>::index_mut(
                                &raw mut (*this).sigs,
                                i,
                            ))
                            .results,
                        ) && res == wasm_type::I32)
                            || (!vector::<u8, allocator<u8>>::empty(
                                &raw const (*vector::<WasmSignature, allocator<WasmSignature>>::index_mut(
                                    &raw mut (*this).sigs,
                                    i,
                                ))
                                .results,
                            ) && *vector::<u8, allocator<u8>>::index_mut(
                                &raw mut (*vector::<WasmSignature, allocator<WasmSignature>>::index_mut(
                                    &raw mut (*this).sigs,
                                    i,
                                ))
                                .results,
                                0,
                            ) == res))
                    {
                        vector::<usize, allocator<usize>>::push_back_copy_usize_2(&raw mut cands, i);
                    }
                    i = i.wrapping_add(1);
                }
                if !vector::<usize, allocator<usize>>::empty(&raw const cands) {
                    let callee = *Random::pick_mut::<usize>((*this).r, &raw mut cands);
                    let range = &raw mut (*vector::<WasmSignature, allocator<WasmSignature>>::index_mut(
                        &raw mut (*this).sigs,
                        callee,
                    ))
                    .params;
                    for t in rt::values(
                        vector::<u8, allocator<u8>>::begin_mut(range).__i,
                        vector::<u8, allocator<u8>>::end_mut(range).__i,
                    ) {
                        Self::build_expr(this, code, t, locals, depth - 1, my_func, block_stack, m);
                    }
                    vector::<u8, allocator<u8>>::push_back_move_3(code, 0x10);
                    encode_u32(code, callee as u32);
                    if vector::<u8, allocator<u8>>::empty(
                        &raw const (*vector::<WasmSignature, allocator<WasmSignature>>::index_mut(
                            &raw mut (*this).sigs,
                            callee,
                        ))
                        .results,
                    ) {
                        Self::emit_const(this, code, res);
                    }
                    return;
                }
            }
            5 => {
                let mut arg_type = Self::random_type(this);
                Self::build_expr(this, code, arg_type, locals, depth - 1, my_func, block_stack, m);
                if res == wasm_type::I32 && arg_type == wasm_type::I64 {
                    vector::<u8, allocator<u8>>::push_back_move_3(code, 0xA7);
                } else if res == wasm_type::I32 && arg_type == wasm_type::F32 {
                    if Random::chance((*this).r, Tunable::call(WASM_TRAP_CONVERT_PROB.p())) {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0xA8);
                    } else {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0xFC);
                        encode_u32(code, 0);
                    }
                } else if res == wasm_type::I32 && arg_type == wasm_type::F64 {
                    if Random::chance((*this).r, Tunable::call(WASM_TRAP_CONVERT_PROB.p())) {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0xAA);
                    } else {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0xFC);
                        encode_u32(code, 2);
                    }
                } else if res == wasm_type::I64 && arg_type == wasm_type::I32 {
                    vector::<u8, allocator<u8>>::push_back_move_3(code, 0xAC);
                } else if res == wasm_type::I64 && arg_type == wasm_type::F32 {
                    if Random::chance((*this).r, Tunable::call(WASM_TRAP_CONVERT_PROB.p())) {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0xAE);
                    } else {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0xFC);
                        encode_u32(code, 4);
                    }
                } else if res == wasm_type::I64 && arg_type == wasm_type::F64 {
                    if Random::chance((*this).r, Tunable::call(WASM_TRAP_CONVERT_PROB.p())) {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0xB0);
                    } else {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0xFC);
                        encode_u32(code, 6);
                    }
                } else if res == wasm_type::F32 && arg_type == wasm_type::I32 {
                    vector::<u8, allocator<u8>>::push_back_move_3(code, 0xB2);
                } else if res == wasm_type::F32 && arg_type == wasm_type::I64 {
                    vector::<u8, allocator<u8>>::push_back_move_3(code, 0xB4);
                } else if res == wasm_type::F32 && arg_type == wasm_type::F64 {
                    vector::<u8, allocator<u8>>::push_back_move_3(code, 0xB6);
                } else if res == wasm_type::F64 && arg_type == wasm_type::I32 {
                    vector::<u8, allocator<u8>>::push_back_move_3(code, 0xB7);
                } else if res == wasm_type::F64 && arg_type == wasm_type::I64 {
                    vector::<u8, allocator<u8>>::push_back_move_3(code, 0xB9);
                } else if res == wasm_type::F64 && arg_type == wasm_type::F32 {
                    vector::<u8, allocator<u8>>::push_back_move_3(code, 0xBB);
                } else {
                    vector::<u8, allocator<u8>>::push_back_move_3(code, 0x1A);
                    Self::emit_const(this, code, res);
                }
                return;
            }
            6 => {
                if (*m).memory {
                    Self::build_expr(this, code, wasm_type::I32, locals, depth - 1, my_func, block_stack, m);
                    if !Random::chance((*this).r, Tunable::call(WASM_TRAP_MEMORY_PROB.p())) {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0x41);
                        encode_i32(code, (*this).mem_pages.wrapping_mul(65536).wrapping_sub(8) as i32);
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0x71);
                    }
                    if res == wasm_type::I32 {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0x28);
                        encode_u32(code, 2);
                        encode_u32(code, 0);
                    } else if res == wasm_type::I64 {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0x29);
                        encode_u32(code, 3);
                        encode_u32(code, 0);
                    } else if res == wasm_type::F32 {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0x2A);
                        encode_u32(code, 2);
                        encode_u32(code, 0);
                    } else {
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0x2B);
                        encode_u32(code, 3);
                        encode_u32(code, 0);
                    }
                    return;
                }
            }
            7 => {
                vector::<u8, allocator<u8>>::push_back_copy_4(block_stack, res);
                vector::<u8, allocator<u8>>::push_back_move_3(code, 2);
                vector::<u8, allocator<u8>>::push_back_move_3(code, res);
                Self::build_expr(this, code, res, locals, depth - 1, my_func, block_stack, m);
                vector::<u8, allocator<u8>>::push_back_move_3(code, 0x0B);
                vector::<u8, allocator<u8>>::pop_back(block_stack);
                return;
            }
            8 => {
                Self::build_expr(this, code, wasm_type::I32, locals, depth - 1, my_func, block_stack, m);
                vector::<u8, allocator<u8>>::push_back_copy_4(block_stack, res);
                vector::<u8, allocator<u8>>::push_back_move_3(code, 4);
                vector::<u8, allocator<u8>>::push_back_move_3(code, res);
                Self::build_expr(this, code, res, locals, depth - 1, my_func, block_stack, m);
                vector::<u8, allocator<u8>>::push_back_move_3(code, 5);
                Self::build_expr(this, code, res, locals, depth - 1, my_func, block_stack, m);
                vector::<u8, allocator<u8>>::push_back_move_3(code, 0x0B);
                vector::<u8, allocator<u8>>::pop_back(block_stack);
                return;
            }
            9 => {
                if !vector::<u8, allocator<u8>>::empty(block_stack) {
                    rt::scoped!(vector<usize, allocator<usize>>, cands = vector::<usize, allocator<usize>>::new());
                    let mut i: usize = 0;
                    while i < vector::<u8, allocator<u8>>::size(block_stack) {
                        if *vector::<u8, allocator<u8>>::index_mut(
                            block_stack,
                            vector::<u8, allocator<u8>>::size(block_stack).wrapping_sub(1).wrapping_sub(i),
                        ) == res
                        {
                            vector::<usize, allocator<usize>>::push_back_copy_usize_2(&raw mut cands, i);
                        }
                        i = i.wrapping_add(1);
                    }
                    if !vector::<usize, allocator<usize>>::empty(&raw const cands) {
                        Self::build_expr(this, code, res, locals, depth - 1, my_func, block_stack, m);
                        Self::build_expr(this, code, wasm_type::I32, locals, depth - 1, my_func, block_stack, m);
                        vector::<u8, allocator<u8>>::push_back_move_3(code, 0x0D);
                        encode_u32(code, *Random::pick_mut::<usize>((*this).r, &raw mut cands) as u32);
                        return;
                    }
                }
            }
            _ => {}
        }
        Self::emit_const(this, code, res);
    }
}

#[cfg(feature = "redline")]
impl rt::Destroy for WasmBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmBuilder) { WasmBuilder::destroy(this) }
}

/// Builds a module from general building blocks: function types, imports,
/// a memory with data, a function table with an element segment, globals and
/// functions whose bodies are typed expression trees (arithmetic,
/// comparisons, conversions, loads and stores, calls, call_indirect, select,
/// blocks, ifs and bounded loops). Calls only go to lower function indices,
/// loops are counted, and memory addresses are masked, so most executions
/// terminate without a trap.
#[cfg(feature = "redline")]
pub unsafe fn random_wasm_module(ret: *mut WasmModule, r: *mut Random) {
    rt::scoped!(WasmBuilder, builder = WasmBuilder::new(r));
    WasmBuilder::build(ret, &raw mut builder);
}
