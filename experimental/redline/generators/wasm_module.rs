// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/wasm_module.cc, experimental/redline/generators/wasm_module.h

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, add_str_move, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorElementOfImplCorpusTypeAllocator, VectorWasmType};
use crate::third_party::libc__::src::src::string::to_string_usize;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::random::Random;
#[cfg(feature = "redline")]
use crate::lib::vector::{VectorWasmBuilderGlobal, VectorWasmSignature};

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
    pub params: VectorWasmType,
    /// empty or one value
    pub results: VectorWasmType,
}

impl WasmSignature {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn new() -> Self { Self { params: VectorWasmType::new(), results: VectorWasmType::new() } }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            params: VectorWasmType::new_move(&raw mut (*p1).params),
            results: VectorWasmType::new_move(&raw mut (*p1).results),
        }
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorWasmType::construct_copy_vector(&raw mut (*this).params, &raw const (*p1).params);
        VectorWasmType::construct_copy_vector(&raw mut (*this).results, &raw const (*p1).results);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorWasmType::destroy(&raw mut (*this).results);
        VectorWasmType::destroy(&raw mut (*this).params);
    }
}

#[cfg(feature = "redline")]
impl New<*mut WasmSignature, false, (), (), (), false> for WasmSignature {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { WasmSignature::new_move(p1) }
}

#[cfg(feature = "redline")]
impl ConstructCopy<*const WasmSignature, 0, (), (), (), (), (), (), (), (), (), (), 0> for WasmSignature {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { WasmSignature::construct_copy(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for WasmSignature {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmSignature::destroy(this) }
}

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
    pub bytes: VectorWasmType,
    /// Imported functions "m"."f0", "m"."f1", ... with their signatures.
    pub imports: VectorWasmSignature,
    /// Exported functions "e0", "e1", ... with their signatures.
    pub functions: VectorWasmSignature,
    /// Exported mutable globals "g0", "g1", ... with their types.
    pub globals: VectorWasmType,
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
            bytes: VectorWasmType::new(),
            imports: VectorWasmSignature::new(),
            functions: VectorWasmSignature::new(),
            globals: VectorWasmType::new(),
            memory: false,
            table: false,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorWasmType::destroy(&raw mut (*this).globals);
        VectorWasmSignature::destroy_2(&raw mut (*this).functions);
        VectorWasmSignature::destroy_2(&raw mut (*this).imports);
        VectorWasmType::destroy(&raw mut (*this).bytes);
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WasmModule.max_imports".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        5.0,
        0.0,
        2e01,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max imported functions".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        },
    );
}

#[cfg(feature = "redline")]
pub static WASM_MAX_FUNCTIONS: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_max_functions() {
    Tunable::construct(
        WASM_MAX_FUNCTIONS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WasmModule.max_functions".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        5e01,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max defined functions".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
    );
}

#[cfg(feature = "redline")]
pub static WASM_MAX_GLOBALS: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_max_globals() {
    Tunable::construct(
        WASM_MAX_GLOBALS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WasmModule.max_globals".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        1e01,
        0.0,
        5e01,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max globals".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    );
}

#[cfg(feature = "redline")]
pub static WASM_MAX_MEMORY_PAGES: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_max_memory_pages() {
    Tunable::construct(
        WASM_MAX_MEMORY_PAGES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WasmModule.max_memory_pages".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        1e01,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max memory pages".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
    );
}

#[cfg(feature = "redline")]
pub static WASM_MEMORY_PROB: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_memory_prob() {
    Tunable::construct(
        WASM_MEMORY_PROB.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WasmModule.memory_probability".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of memory".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
    );
}

#[cfg(feature = "redline")]
pub static WASM_TABLE_PROB: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_table_prob() {
    Tunable::construct(
        WASM_TABLE_PROB.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WasmModule.table_probability".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of table".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
    );
}

#[cfg(feature = "redline")]
pub static WASM_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_max_params() {
    Tunable::construct(
        WASM_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WasmModule.max_params".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        1e01,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max function parameters".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        },
    );
}

#[cfg(feature = "redline")]
pub static WASM_MAX_LOCALS: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_max_locals() {
    Tunable::construct(
        WASM_MAX_LOCALS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WasmModule.max_locals".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        5.0,
        0.0,
        2e01,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max function locals".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
    );
}

#[cfg(feature = "redline")]
pub static WASM_MAX_EXPR_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_max_expr_depth() {
    Tunable::construct(
        WASM_MAX_EXPR_DEPTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WasmModule.max_expr_depth".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        2e01,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max expression depth".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
    );
}

#[cfg(feature = "redline")]
pub static WASM_MAX_BODY_SIZE: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_max_body_size() {
    Tunable::construct(
        WASM_MAX_BODY_SIZE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WasmModule.max_body_size".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        2e01,
        1.0,
        2e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max body instructions".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
    );
}

#[cfg(feature = "redline")]
pub static WASM_TRAP_MEMORY_PROB: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_trap_memory_prob() {
    Tunable::construct(
        WASM_TRAP_MEMORY_PROB.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WasmModule.trap_memory_probability".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of unmasked memory access".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

#[cfg(feature = "redline")]
pub static WASM_TRAP_DIV_PROB: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_trap_div_prob() {
    Tunable::construct(
        WASM_TRAP_DIV_PROB.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WasmModule.trap_div_probability".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of non-guarded div/rem".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
    );
}

#[cfg(feature = "redline")]
pub static WASM_TRAP_CONVERT_PROB: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_wasm_trap_convert_prob() {
    Tunable::construct(
        WASM_TRAP_CONVERT_PROB.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WasmModule.trap_convert_probability".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of non-saturating convert".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn encode_u32(buf: *mut VectorWasmType, mut value: u32) {
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        VectorWasmType::push_back_3(buf, byte);
        if value == 0 {
            break;
        }
    }
}

pub unsafe fn encode_i32(buf: *mut VectorWasmType, mut value: i32) {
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
        VectorWasmType::push_back_3(buf, byte);
    }
}

pub unsafe fn encode_i64(buf: *mut VectorWasmType, mut value: isize) {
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
        VectorWasmType::push_back_3(buf, byte);
    }
}

pub unsafe fn encode_f32(buf: *mut VectorWasmType, value: f32) {
    let bits: u32 = rt::bit_cast(value);
    for i in 0..4usize {
        VectorWasmType::push_back_move_move_4(buf, (bits.wrapping_shr((8 * i) as u32) & 0xFF) as u8);
    }
}

pub unsafe fn encode_f64(buf: *mut VectorWasmType, value: f64) {
    let bits: usize = rt::bit_cast(value);
    for i in 0..8usize {
        VectorWasmType::push_back_move_move_4(buf, (bits.wrapping_shr((8 * i) as u32) & 0xFF) as u8);
    }
}

pub unsafe fn encode_string(buf: *mut VectorWasmType, str_: *const basic_string<i8>) {
    encode_u32(buf, <basic_string<i8>>::size(str_) as u32);
    for c in rt::values(<basic_string<i8>>::begin_const(str_).__i, <basic_string<i8>>::end_const(str_).__i) {
        VectorWasmType::push_back_move_move_4(buf, c as u8);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBuilder {
    pub r: *mut Random,
    pub sigs: VectorWasmSignature,
    pub globals: VectorWasmBuilderGlobal,
    pub mem_pages: usize,
}

#[cfg(feature = "redline")]
impl WasmBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorWasmBuilderGlobal::destroy(&raw mut (*this).globals);
        VectorWasmSignature::destroy_2(&raw mut (*this).sigs);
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
        Self { r, sigs: VectorWasmSignature::new(), globals: VectorWasmBuilderGlobal::new(), mem_pages: 0 }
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
                VectorWasmType::push_back_move_move_4(&raw mut sig.params, Self::random_type_no_i64(this));
            }
            if Random::coin((*this).r) {
                VectorWasmType::push_back_move_move_4(&raw mut sig.results, Self::random_type_no_i64(this));
            }
            VectorWasmSignature::push_back_6(&raw mut (*ret).imports, &raw const sig);
            VectorWasmSignature::push_back_6(&raw mut (*this).sigs, &raw const sig);
        }
        for _ in 0..num_funcs {
            rt::scoped!(WasmSignature, sig = WasmSignature::new());
            let params = Random::index((*this).r, (Tunable::as_int(WASM_MAX_PARAMS.p()) as usize).wrapping_add(1));
            for _ in 0..params {
                VectorWasmType::push_back_move_move_4(&raw mut sig.params, Self::random_type(this));
            }
            if Random::coin((*this).r) {
                VectorWasmType::push_back_move_move_4(&raw mut sig.results, Self::random_type(this));
            }
            VectorWasmSignature::push_back_6(&raw mut (*ret).functions, &raw const sig);
            VectorWasmSignature::push_back_6(&raw mut (*this).sigs, &raw const sig);
        }
        for _ in 0..num_globals {
            let type_ = Self::random_type(this);
            let mut_ = Random::coin((*this).r);
            VectorWasmBuilderGlobal::push_back_move_move(&raw mut (*this).globals, WasmBuilderGlobal { type_, mut_ });
            if mut_ {
                VectorWasmType::push_back_3(&raw mut (*ret).globals, type_);
            }
        }
        let b = &raw mut (*ret).bytes;
        VectorWasmType::insert_str(
            b,
            __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(b)),
            initializer_list::<u8> { __begin: &[0u8, 0x61, 0x73, 0x6D] as *const [u8; 4] as *const u8, __size: 4 },
        );
        VectorWasmType::insert_str(
            b,
            __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(b)),
            initializer_list::<u8> { __begin: &[1u8, 0, 0, 0] as *const [u8; 4] as *const u8, __size: 4 },
        );
        VectorWasmType::push_back_move_move_4(b, 1);
        rt::scoped!(VectorWasmType, sec_types = VectorWasmType::new());
        encode_u32(&raw mut sec_types, VectorWasmSignature::size(&raw const (*this).sigs) as u32);
        for sig in rt::each(
            VectorWasmSignature::begin(&raw mut (*this).sigs).__i,
            VectorWasmSignature::end(&raw mut (*this).sigs).__i,
        ) {
            VectorWasmType::push_back_move_move_4(&raw mut sec_types, 0x60);
            encode_u32(&raw mut sec_types, VectorWasmType::size(&raw const (*sig).params) as u32);
            for t in rt::values(
                VectorWasmType::begin_const(&raw const (*sig).params).__i,
                VectorWasmType::end_const(&raw const (*sig).params).__i,
            ) {
                VectorWasmType::push_back_move_move_4(&raw mut sec_types, t);
            }
            encode_u32(&raw mut sec_types, VectorWasmType::size(&raw const (*sig).results) as u32);
            for t in rt::values(
                VectorWasmType::begin_const(&raw const (*sig).results).__i,
                VectorWasmType::end_const(&raw const (*sig).results).__i,
            ) {
                VectorWasmType::push_back_move_move_4(&raw mut sec_types, t);
            }
        }
        encode_u32(b, VectorWasmType::size(&raw const sec_types) as u32);
        VectorWasmType::insert_with_last_ptr___wrap_iter_wrap_iter(
            b,
            __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(b)),
            VectorWasmType::begin(&raw mut sec_types),
            VectorWasmType::end(&raw mut sec_types),
        );
        if num_imports > 0 {
            VectorWasmType::push_back_move_move_4(b, 2);
            rt::scoped!(VectorWasmType, sec = VectorWasmType::new());
            encode_u32(&raw mut sec, num_imports as u32);
            for i in 0..num_imports {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"m".as_ptr(), rt::zeroed!(allocator<i8>));
                    encode_string(&raw mut sec, t.live());
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"f".as_ptr(), {
                        to_string_usize(t.p(), i);
                        t.live()
                    });
                    encode_string(&raw mut sec, t_2.live());
                }
                VectorWasmType::push_back_move_move_4(&raw mut sec, 0);
                encode_u32(&raw mut sec, i as u32);
            }
            encode_u32(b, VectorWasmType::size(&raw const sec) as u32);
            VectorWasmType::insert_with_last_ptr___wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(b)),
                VectorWasmType::begin(&raw mut sec),
                VectorWasmType::end(&raw mut sec),
            );
        }
        if num_funcs > 0 {
            VectorWasmType::push_back_move_move_4(b, 3);
            rt::scoped!(VectorWasmType, sec = VectorWasmType::new());
            encode_u32(&raw mut sec, num_funcs as u32);
            for i in 0..num_funcs {
                encode_u32(&raw mut sec, num_imports.wrapping_add(i) as u32);
            }
            encode_u32(b, VectorWasmType::size(&raw const sec) as u32);
            VectorWasmType::insert_with_last_ptr___wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(b)),
                VectorWasmType::begin(&raw mut sec),
                VectorWasmType::end(&raw mut sec),
            );
        }
        if (*ret).table {
            VectorWasmType::push_back_move_move_4(b, 4);
            rt::scoped!(VectorWasmType, sec = VectorWasmType::new());
            encode_u32(&raw mut sec, 1);
            VectorWasmType::push_back_move_move_4(&raw mut sec, 0x70);
            VectorWasmType::push_back_move_move_4(&raw mut sec, 0);
            encode_u32(&raw mut sec, num_funcs as u32);
            encode_u32(b, VectorWasmType::size(&raw const sec) as u32);
            VectorWasmType::insert_with_last_ptr___wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(b)),
                VectorWasmType::begin(&raw mut sec),
                VectorWasmType::end(&raw mut sec),
            );
        }
        if (*ret).memory {
            VectorWasmType::push_back_move_move_4(b, 5);
            rt::scoped!(VectorWasmType, sec = VectorWasmType::new());
            encode_u32(&raw mut sec, 1);
            VectorWasmType::push_back_move_move_4(&raw mut sec, 0);
            (*this).mem_pages =
                1usize.wrapping_add(Random::index((*this).r, Tunable::as_int(WASM_MAX_MEMORY_PAGES.p()) as usize));
            encode_u32(&raw mut sec, (*this).mem_pages as u32);
            encode_u32(b, VectorWasmType::size(&raw const sec) as u32);
            VectorWasmType::insert_with_last_ptr___wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(b)),
                VectorWasmType::begin(&raw mut sec),
                VectorWasmType::end(&raw mut sec),
            );
        }
        if num_globals > 0 {
            VectorWasmType::push_back_move_move_4(b, 6);
            rt::scoped!(VectorWasmType, sec = VectorWasmType::new());
            encode_u32(&raw mut sec, num_globals as u32);
            for g in rt::each(
                VectorWasmBuilderGlobal::begin(&raw mut (*this).globals).__i,
                VectorWasmBuilderGlobal::end(&raw mut (*this).globals).__i,
            ) {
                VectorWasmType::push_back_move_move_4(&raw mut sec, (*g).type_);
                VectorWasmType::push_back_move_move_4(&raw mut sec, if (*g).mut_ { 1i32 } else { 0i32 } as u8);
                Self::emit_const(this, &raw mut sec, (*g).type_);
                VectorWasmType::push_back_move_move_4(&raw mut sec, 0x0B);
            }
            encode_u32(b, VectorWasmType::size(&raw const sec) as u32);
            VectorWasmType::insert_with_last_ptr___wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(b)),
                VectorWasmType::begin(&raw mut sec),
                VectorWasmType::end(&raw mut sec),
            );
        }
        {
            VectorWasmType::push_back_move_move_4(b, 7);
            rt::scoped!(VectorWasmType, sec = VectorWasmType::new());
            let num_exports = num_funcs
                .wrapping_add(if (*ret).memory { 1i32 } else { 0i32 } as usize)
                .wrapping_add(if (*ret).table { 1i32 } else { 0i32 } as usize)
                .wrapping_add(VectorWasmType::size(&raw const (*ret).globals)) as u32;
            encode_u32(&raw mut sec, num_exports);
            for i in 0..num_funcs {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"e".as_ptr(), {
                        to_string_usize(t.p(), i);
                        t.live()
                    });
                    encode_string(&raw mut sec, t_2.live());
                }
                VectorWasmType::push_back_move_move_4(&raw mut sec, 0);
                encode_u32(&raw mut sec, num_imports.wrapping_add(i) as u32);
            }
            if (*ret).memory {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"mem".as_ptr(), rt::zeroed!(allocator<i8>));
                    encode_string(&raw mut sec, t.live());
                }
                VectorWasmType::push_back_move_move_4(&raw mut sec, 2);
                encode_u32(&raw mut sec, 0);
            }
            if (*ret).table {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"tab".as_ptr(), rt::zeroed!(allocator<i8>));
                    encode_string(&raw mut sec, t.live());
                }
                VectorWasmType::push_back_move_move_4(&raw mut sec, 1);
                encode_u32(&raw mut sec, 0);
            }
            let mut g_idx: usize = 0;
            let mut g_exp: usize = 0;
            for g in rt::each(
                VectorWasmBuilderGlobal::begin(&raw mut (*this).globals).__i,
                VectorWasmBuilderGlobal::end(&raw mut (*this).globals).__i,
            ) {
                if (*g).mut_ {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        add_str_move(t_2.p(), c"g".as_ptr(), {
                            to_string_usize(t.p(), g_exp);
                            t.live()
                        });
                        encode_string(&raw mut sec, t_2.live());
                    }
                    g_exp = g_exp.wrapping_add(1);
                    VectorWasmType::push_back_move_move_4(&raw mut sec, 3);
                    encode_u32(&raw mut sec, g_idx as u32);
                }
                g_idx = g_idx.wrapping_add(1);
            }
            encode_u32(b, VectorWasmType::size(&raw const sec) as u32);
            VectorWasmType::insert_with_last_ptr___wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(b)),
                VectorWasmType::begin(&raw mut sec),
                VectorWasmType::end(&raw mut sec),
            );
        }
        if (*ret).table && num_funcs > 0 {
            VectorWasmType::push_back_move_move_4(b, 9);
            rt::scoped!(VectorWasmType, sec = VectorWasmType::new());
            encode_u32(&raw mut sec, 1);
            VectorWasmType::push_back_move_move_4(&raw mut sec, 0);
            VectorWasmType::push_back_move_move_4(&raw mut sec, 0x41);
            encode_i32(&raw mut sec, 0);
            VectorWasmType::push_back_move_move_4(&raw mut sec, 0x0B);
            encode_u32(&raw mut sec, num_funcs as u32);
            for i in 0..num_funcs {
                encode_u32(&raw mut sec, num_imports.wrapping_add(i) as u32);
            }
            encode_u32(b, VectorWasmType::size(&raw const sec) as u32);
            VectorWasmType::insert_with_last_ptr___wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(b)),
                VectorWasmType::begin(&raw mut sec),
                VectorWasmType::end(&raw mut sec),
            );
        }
        if num_funcs > 0 {
            VectorWasmType::push_back_move_move_4(b, 10);
            rt::scoped!(VectorWasmType, sec = VectorWasmType::new());
            encode_u32(&raw mut sec, num_funcs as u32);
            for i in 0..num_funcs {
                rt::scoped!(VectorWasmType, code = VectorWasmType::new());
                let num_locals =
                    Random::index((*this).r, (Tunable::as_int(WASM_MAX_LOCALS.p()) as usize).wrapping_add(1));
                rt::scoped!(VectorWasmType, locals = VectorWasmType::new());
                VectorWasmType::reserve_3(&raw mut locals, num_locals);
                for _ in 0..num_locals {
                    VectorWasmType::push_back_move_move_4(&raw mut locals, Self::random_type(this));
                }
                encode_u32(&raw mut code, VectorWasmType::size(&raw const locals) as u32);
                for t in
                    rt::values(VectorWasmType::begin(&raw mut locals).__i, VectorWasmType::end(&raw mut locals).__i)
                {
                    encode_u32(&raw mut code, 1);
                    VectorWasmType::push_back_move_move_4(&raw mut code, t);
                }
                rt::object!(
                    all_locals = VectorWasmType::construct_copy_vector(
                        &raw const (*VectorWasmSignature::index(&raw mut (*ret).functions, i)).params
                    )
                );
                VectorWasmType::insert_with_last_ptr___wrap_iter_wrap_iter(
                    all_locals,
                    __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(all_locals)),
                    VectorWasmType::begin(&raw mut locals),
                    VectorWasmType::end(&raw mut locals),
                );
                let res: WasmType = if VectorWasmType::empty(
                    &raw const (*VectorWasmSignature::index(&raw mut (*ret).functions, i)).results,
                ) {
                    wasm_type::I32
                } else {
                    *VectorWasmType::index(
                        &raw mut (*VectorWasmSignature::index(&raw mut (*ret).functions, i)).results,
                        0,
                    )
                };
                rt::scoped!(VectorWasmType, block_stack = VectorWasmType::new());
                if !VectorWasmType::empty(
                    &raw const (*VectorWasmSignature::index(&raw mut (*ret).functions, i)).results,
                ) {
                    VectorWasmType::push_back_3(&raw mut block_stack, res);
                }
                Self::build_expr(
                    this,
                    &raw mut code,
                    res,
                    all_locals,
                    Tunable::as_int(WASM_MAX_EXPR_DEPTH.p()),
                    num_imports.wrapping_add(i),
                    &raw mut block_stack,
                    ret,
                );
                if VectorWasmType::empty(&raw const (*VectorWasmSignature::index(&raw mut (*ret).functions, i)).results)
                {
                    VectorWasmType::push_back_move_move_4(&raw mut code, 0x1A);
                }
                VectorWasmType::push_back_move_move_4(&raw mut code, 0x0B);
                encode_u32(&raw mut sec, VectorWasmType::size(&raw const code) as u32);
                VectorWasmType::insert_with_last_ptr___wrap_iter_wrap_iter(
                    &raw mut sec,
                    __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(&raw mut sec)),
                    VectorWasmType::begin(&raw mut code),
                    VectorWasmType::end(&raw mut code),
                );
            }
            encode_u32(b, VectorWasmType::size(&raw const sec) as u32);
            VectorWasmType::insert_with_last_ptr___wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(b)),
                VectorWasmType::begin(&raw mut sec),
                VectorWasmType::end(&raw mut sec),
            );
        }
        if (*ret).memory {
            VectorWasmType::push_back_move_move_4(b, 11);
            rt::scoped!(VectorWasmType, sec = VectorWasmType::new());
            encode_u32(&raw mut sec, 1);
            VectorWasmType::push_back_move_move_4(&raw mut sec, 0);
            VectorWasmType::push_back_move_move_4(&raw mut sec, 0x41);
            encode_i32(&raw mut sec, 0);
            VectorWasmType::push_back_move_move_4(&raw mut sec, 0x0B);
            rt::object!(data = VectorWasmType::construct_with_x_2(16, &0x42));
            encode_u32(&raw mut sec, VectorWasmType::size(data) as u32);
            VectorWasmType::insert_with_last_ptr___wrap_iter_wrap_iter(
                &raw mut sec,
                __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(&raw mut sec)),
                VectorWasmType::begin(data),
                VectorWasmType::end(data),
            );
            encode_u32(b, VectorWasmType::size(&raw const sec) as u32);
            VectorWasmType::insert_with_last_ptr___wrap_iter_wrap_iter(
                b,
                __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(b)),
                VectorWasmType::begin(&raw mut sec),
                VectorWasmType::end(&raw mut sec),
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
    pub unsafe fn emit_const(this: *mut Self, code: *mut VectorWasmType, type_: WasmType) {
        if type_ == wasm_type::I32 {
            VectorWasmType::push_back_move_move_4(code, 0x41);
            encode_i32(code, Random::range((*this).r, -1000, 1000) as i32);
        } else if type_ == wasm_type::I64 {
            VectorWasmType::push_back_move_move_4(code, 0x42);
            encode_i64(code, Random::range((*this).r, -1000, 1000));
        } else if type_ == wasm_type::F32 {
            VectorWasmType::push_back_move_move_4(code, 0x43);
            encode_f32(code, (Random::double((*this).r) * 100.0) as f32);
        } else {
            VectorWasmType::push_back_move_move_4(code, 0x44);
            encode_f64(code, Random::double((*this).r) * 100.0);
        }
    }

    #[inline]
    pub unsafe fn build_expr(
        this: *mut Self,
        code: *mut VectorWasmType,
        res: WasmType,
        locals: *const VectorWasmType,
        depth: i32,
        my_func: usize,
        block_stack: *mut VectorWasmType,
        m: *const WasmModule,
    ) {
        if depth <= 0 {
            Self::emit_const(this, code, res);
            return;
        }
        let choice = Random::index((*this).r, 10);
        match choice {
            1 => {
                rt::scoped!(
                    VectorElementOfImplCorpusTypeAllocator,
                    cands = VectorElementOfImplCorpusTypeAllocator::new()
                );
                let mut i: usize = 0;
                while i < VectorWasmType::size(locals) {
                    if *VectorWasmType::index_const(locals, i) == res {
                        VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(&raw mut cands, i);
                    }
                    i = i.wrapping_add(1);
                }
                if !VectorElementOfImplCorpusTypeAllocator::empty(&raw const cands) {
                    VectorWasmType::push_back_move_move_4(code, 0x20);
                    encode_u32(code, *Random::pick_ref::<usize>((*this).r, &raw mut cands) as u32);
                    return;
                }
            }
            2 => {
                rt::scoped!(
                    VectorElementOfImplCorpusTypeAllocator,
                    cands = VectorElementOfImplCorpusTypeAllocator::new()
                );
                let mut i: usize = 0;
                while i < VectorWasmBuilderGlobal::size(&raw const (*this).globals) {
                    if (*VectorWasmBuilderGlobal::index(&raw mut (*this).globals, i)).type_ == res {
                        VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(&raw mut cands, i);
                    }
                    i = i.wrapping_add(1);
                }
                if !VectorElementOfImplCorpusTypeAllocator::empty(&raw const cands) {
                    VectorWasmType::push_back_move_move_4(code, 0x23);
                    encode_u32(code, *Random::pick_ref::<usize>((*this).r, &raw mut cands) as u32);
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
                            VectorWasmType::push_back_move_move_4(code, 0x41);
                            encode_i32(code, 1);
                            VectorWasmType::push_back_move_move_4(code, 0x72); // i32.or 1 (never 0)
                            VectorWasmType::push_back_move_move_4(code, 0x6E); // i32.div_u
                        } else if arg_type == wasm_type::I64 {
                            VectorWasmType::push_back_move_move_4(code, 0x42);
                            encode_i64(code, 1);
                            VectorWasmType::push_back_move_move_4(code, 0x84); // i64.or 1 (never 0)
                            VectorWasmType::push_back_move_move_4(code, 0x80); // i64.div_u
                        } else if arg_type == wasm_type::F32 {
                            VectorWasmType::push_back_move_move_4(code, 0x43);
                            encode_f32(code, 1.0);
                            VectorWasmType::push_back_move_move_4(code, 0x92);
                            VectorWasmType::push_back_move_move_4(code, 0x95); // f32.div
                        } else {
                            VectorWasmType::push_back_move_move_4(code, 0x44);
                            encode_f64(code, 1.0);
                            VectorWasmType::push_back_move_move_4(code, 0xA0);
                            VectorWasmType::push_back_move_move_4(code, 0xA3); // f64.div
                        }
                    } else if arg_type == wasm_type::I32 {
                        VectorWasmType::push_back_move_move_4(code, 0x6D); // i32.div_s
                    } else if arg_type == wasm_type::I64 {
                        VectorWasmType::push_back_move_move_4(code, 0x7F); // i64.div_s
                    } else if arg_type == wasm_type::F32 {
                        VectorWasmType::push_back_move_move_4(code, 0x95); // f32.div
                    } else {
                        VectorWasmType::push_back_move_move_4(code, 0xA3); // f64.div
                    }
                } else if arg_type == wasm_type::I32 {
                    if res == wasm_type::I32 {
                        VectorWasmType::push_back_move_move_4(
                            code,
                            if Random::coin((*this).r) { 0x6Ai32 } else { 0x6Bi32 } as u8,
                        );
                    } else {
                        VectorWasmType::push_back_move_move_4(
                            code,
                            if Random::coin((*this).r) { 0x46i32 } else { 0x47i32 } as u8,
                        );
                    }
                } else if arg_type == wasm_type::I64 {
                    if res == wasm_type::I64 {
                        VectorWasmType::push_back_move_move_4(
                            code,
                            if Random::coin((*this).r) { 0x7Ci32 } else { 0x7Di32 } as u8,
                        );
                    } else {
                        VectorWasmType::push_back_move_move_4(
                            code,
                            if Random::coin((*this).r) { 0x51i32 } else { 0x52i32 } as u8,
                        );
                    }
                } else if arg_type == wasm_type::F32 {
                    if res == wasm_type::F32 {
                        VectorWasmType::push_back_move_move_4(
                            code,
                            if Random::coin((*this).r) { 0x92i32 } else { 0x93i32 } as u8,
                        );
                    } else {
                        VectorWasmType::push_back_move_move_4(
                            code,
                            if Random::coin((*this).r) { 0x5Bi32 } else { 0x5Ci32 } as u8,
                        );
                    }
                } else if res == wasm_type::F64 {
                    VectorWasmType::push_back_move_move_4(
                        code,
                        if Random::coin((*this).r) { 0xA0i32 } else { 0xA1i32 } as u8,
                    );
                } else {
                    VectorWasmType::push_back_move_move_4(
                        code,
                        if Random::coin((*this).r) { 0x61i32 } else { 0x62i32 } as u8,
                    );
                }
                return;
            }
            4 => {
                rt::scoped!(
                    VectorElementOfImplCorpusTypeAllocator,
                    cands = VectorElementOfImplCorpusTypeAllocator::new()
                );
                let mut i: usize = 0;
                while i < VectorWasmSignature::size(&raw const (*this).sigs) {
                    if i < my_func
                        && ((VectorWasmType::empty(
                            &raw const (*VectorWasmSignature::index(&raw mut (*this).sigs, i)).results,
                        ) && res == wasm_type::I32)
                            || (!VectorWasmType::empty(
                                &raw const (*VectorWasmSignature::index(&raw mut (*this).sigs, i)).results,
                            ) && *VectorWasmType::index(
                                &raw mut (*VectorWasmSignature::index(&raw mut (*this).sigs, i)).results,
                                0,
                            ) == res))
                    {
                        VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(&raw mut cands, i);
                    }
                    i = i.wrapping_add(1);
                }
                if !VectorElementOfImplCorpusTypeAllocator::empty(&raw const cands) {
                    let callee = *Random::pick_ref::<usize>((*this).r, &raw mut cands);
                    let range = &raw mut (*VectorWasmSignature::index(&raw mut (*this).sigs, callee)).params;
                    for t in rt::values(VectorWasmType::begin(range).__i, VectorWasmType::end(range).__i) {
                        Self::build_expr(this, code, t, locals, depth - 1, my_func, block_stack, m);
                    }
                    VectorWasmType::push_back_move_move_4(code, 0x10);
                    encode_u32(code, callee as u32);
                    if VectorWasmType::empty(
                        &raw const (*VectorWasmSignature::index(&raw mut (*this).sigs, callee)).results,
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
                    VectorWasmType::push_back_move_move_4(code, 0xA7);
                } else if res == wasm_type::I32 && arg_type == wasm_type::F32 {
                    if Random::chance((*this).r, Tunable::call(WASM_TRAP_CONVERT_PROB.p())) {
                        VectorWasmType::push_back_move_move_4(code, 0xA8);
                    } else {
                        VectorWasmType::push_back_move_move_4(code, 0xFC);
                        encode_u32(code, 0);
                    }
                } else if res == wasm_type::I32 && arg_type == wasm_type::F64 {
                    if Random::chance((*this).r, Tunable::call(WASM_TRAP_CONVERT_PROB.p())) {
                        VectorWasmType::push_back_move_move_4(code, 0xAA);
                    } else {
                        VectorWasmType::push_back_move_move_4(code, 0xFC);
                        encode_u32(code, 2);
                    }
                } else if res == wasm_type::I64 && arg_type == wasm_type::I32 {
                    VectorWasmType::push_back_move_move_4(code, 0xAC);
                } else if res == wasm_type::I64 && arg_type == wasm_type::F32 {
                    if Random::chance((*this).r, Tunable::call(WASM_TRAP_CONVERT_PROB.p())) {
                        VectorWasmType::push_back_move_move_4(code, 0xAE);
                    } else {
                        VectorWasmType::push_back_move_move_4(code, 0xFC);
                        encode_u32(code, 4);
                    }
                } else if res == wasm_type::I64 && arg_type == wasm_type::F64 {
                    if Random::chance((*this).r, Tunable::call(WASM_TRAP_CONVERT_PROB.p())) {
                        VectorWasmType::push_back_move_move_4(code, 0xB0);
                    } else {
                        VectorWasmType::push_back_move_move_4(code, 0xFC);
                        encode_u32(code, 6);
                    }
                } else if res == wasm_type::F32 && arg_type == wasm_type::I32 {
                    VectorWasmType::push_back_move_move_4(code, 0xB2);
                } else if res == wasm_type::F32 && arg_type == wasm_type::I64 {
                    VectorWasmType::push_back_move_move_4(code, 0xB4);
                } else if res == wasm_type::F32 && arg_type == wasm_type::F64 {
                    VectorWasmType::push_back_move_move_4(code, 0xB6);
                } else if res == wasm_type::F64 && arg_type == wasm_type::I32 {
                    VectorWasmType::push_back_move_move_4(code, 0xB7);
                } else if res == wasm_type::F64 && arg_type == wasm_type::I64 {
                    VectorWasmType::push_back_move_move_4(code, 0xB9);
                } else if res == wasm_type::F64 && arg_type == wasm_type::F32 {
                    VectorWasmType::push_back_move_move_4(code, 0xBB);
                } else {
                    VectorWasmType::push_back_move_move_4(code, 0x1A);
                    Self::emit_const(this, code, res);
                }
                return;
            }
            6 => {
                if (*m).memory {
                    Self::build_expr(this, code, wasm_type::I32, locals, depth - 1, my_func, block_stack, m);
                    if !Random::chance((*this).r, Tunable::call(WASM_TRAP_MEMORY_PROB.p())) {
                        VectorWasmType::push_back_move_move_4(code, 0x41);
                        encode_i32(code, (*this).mem_pages.wrapping_mul(65536).wrapping_sub(8) as i32);
                        VectorWasmType::push_back_move_move_4(code, 0x71);
                    }
                    if res == wasm_type::I32 {
                        VectorWasmType::push_back_move_move_4(code, 0x28);
                        encode_u32(code, 2);
                        encode_u32(code, 0);
                    } else if res == wasm_type::I64 {
                        VectorWasmType::push_back_move_move_4(code, 0x29);
                        encode_u32(code, 3);
                        encode_u32(code, 0);
                    } else if res == wasm_type::F32 {
                        VectorWasmType::push_back_move_move_4(code, 0x2A);
                        encode_u32(code, 2);
                        encode_u32(code, 0);
                    } else {
                        VectorWasmType::push_back_move_move_4(code, 0x2B);
                        encode_u32(code, 3);
                        encode_u32(code, 0);
                    }
                    return;
                }
            }
            7 => {
                VectorWasmType::push_back_3(block_stack, res);
                VectorWasmType::push_back_move_move_4(code, 2);
                VectorWasmType::push_back_move_move_4(code, res);
                Self::build_expr(this, code, res, locals, depth - 1, my_func, block_stack, m);
                VectorWasmType::push_back_move_move_4(code, 0x0B);
                VectorWasmType::pop_back(block_stack);
                return;
            }
            8 => {
                Self::build_expr(this, code, wasm_type::I32, locals, depth - 1, my_func, block_stack, m);
                VectorWasmType::push_back_3(block_stack, res);
                VectorWasmType::push_back_move_move_4(code, 4);
                VectorWasmType::push_back_move_move_4(code, res);
                Self::build_expr(this, code, res, locals, depth - 1, my_func, block_stack, m);
                VectorWasmType::push_back_move_move_4(code, 5);
                Self::build_expr(this, code, res, locals, depth - 1, my_func, block_stack, m);
                VectorWasmType::push_back_move_move_4(code, 0x0B);
                VectorWasmType::pop_back(block_stack);
                return;
            }
            9 => {
                if !VectorWasmType::empty(block_stack) {
                    rt::scoped!(
                        VectorElementOfImplCorpusTypeAllocator,
                        cands = VectorElementOfImplCorpusTypeAllocator::new()
                    );
                    let mut i: usize = 0;
                    while i < VectorWasmType::size(block_stack) {
                        if *VectorWasmType::index(
                            block_stack,
                            VectorWasmType::size(block_stack).wrapping_sub(1).wrapping_sub(i),
                        ) == res
                        {
                            VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(&raw mut cands, i);
                        }
                        i = i.wrapping_add(1);
                    }
                    if !VectorElementOfImplCorpusTypeAllocator::empty(&raw const cands) {
                        Self::build_expr(this, code, res, locals, depth - 1, my_func, block_stack, m);
                        Self::build_expr(this, code, wasm_type::I32, locals, depth - 1, my_func, block_stack, m);
                        VectorWasmType::push_back_move_move_4(code, 0x0D);
                        encode_u32(code, *Random::pick_ref::<usize>((*this).r, &raw mut cands) as u32);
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
