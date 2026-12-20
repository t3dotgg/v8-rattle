// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/wasm_module.cc, experimental/redline/generators/wasm_module.h

use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_ElementOfImplCorpusType, vector_Global, vector_JsType, vector_WasmSignature};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_3740};
use crate::lib::string_view::basic_string_view;
use crate::third_party::libc__::src::src::string::to_string_usize;

pub static kWasmMaxImports: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWasmMaxImports() {
    Tunable::ctor(
        kWasmMaxImports.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WasmModule.max_imports".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        5.0,
        0.0,
        2e01,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max imported functions".as_ptr(),
            __size_: 22,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWasmMaxFunctions: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWasmMaxFunctions() {
    Tunable::ctor(
        kWasmMaxFunctions.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WasmModule.max_functions".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        5e01,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max defined functions".as_ptr(),
            __size_: 21,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWasmMaxGlobals: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWasmMaxGlobals() {
    Tunable::ctor(
        kWasmMaxGlobals.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WasmModule.max_globals".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        1e01,
        0.0,
        5e01,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max globals".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWasmMaxMemoryPages: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWasmMaxMemoryPages() {
    Tunable::ctor(
        kWasmMaxMemoryPages.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WasmModule.max_memory_pages".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        1e01,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max memory pages".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWasmMemoryProb: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWasmMemoryProb() {
    Tunable::ctor(
        kWasmMemoryProb.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WasmModule.memory_probability".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of memory".as_ptr(),
            __size_: 21,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWasmTableProb: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWasmTableProb() {
    Tunable::ctor(
        kWasmTableProb.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WasmModule.table_probability".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of table".as_ptr(),
            __size_: 20,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWasmMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWasmMaxParams() {
    Tunable::ctor(
        kWasmMaxParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WasmModule.max_params".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        1e01,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max function parameters".as_ptr(),
            __size_: 23,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWasmMaxLocals: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWasmMaxLocals() {
    Tunable::ctor(
        kWasmMaxLocals.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WasmModule.max_locals".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        5.0,
        0.0,
        2e01,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max function locals".as_ptr(),
            __size_: 19,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWasmMaxExprDepth: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWasmMaxExprDepth() {
    Tunable::ctor(
        kWasmMaxExprDepth.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WasmModule.max_expr_depth".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        2e01,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max expression depth".as_ptr(),
            __size_: 20,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWasmMaxBodySize: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWasmMaxBodySize() {
    Tunable::ctor(
        kWasmMaxBodySize.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WasmModule.max_body_size".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        2e01,
        1.0,
        2e02,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max body instructions".as_ptr(),
            __size_: 21,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWasmTrapMemoryProb: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWasmTrapMemoryProb() {
    Tunable::ctor(
        kWasmTrapMemoryProb.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WasmModule.trap_memory_probability".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of unmasked memory access".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWasmTrapDivProb: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWasmTrapDivProb() {
    Tunable::ctor(
        kWasmTrapDivProb.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WasmModule.trap_div_probability".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of non-guarded div/rem".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWasmTrapConvertProb: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWasmTrapConvertProb() {
    Tunable::ctor(
        kWasmTrapConvertProb.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WasmModule.trap_convert_probability".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of non-saturating convert".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn EncodeU32(buf: *mut vector_JsType, mut value: u32) {
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        vector_JsType::__Cr_push_back_T_7444b(buf, byte);
        if value == 0 {
            break;
        }
    }
}

pub unsafe fn EncodeI32(buf: *mut vector_JsType, mut value: i32) {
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
        vector_JsType::__Cr_push_back_T_7444b(buf, byte);
    }
}

pub unsafe fn EncodeI64(buf: *mut vector_JsType, mut value: isize) {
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
        vector_JsType::__Cr_push_back_T_7444b(buf, byte);
    }
}

pub unsafe fn EncodeF32(buf: *mut vector_JsType, value: f32) {
    let bits: u32 = rt::bit_cast(value);
    for i in 0..4usize {
        vector_JsType::__Cr_push_back_T_780bf(buf, (bits.wrapping_shr(8usize.wrapping_mul(i) as u32) & 0xFF) as u8);
    }
}

pub unsafe fn EncodeF64(buf: *mut vector_JsType, value: f64) {
    let bits: usize = rt::bit_cast(value);
    for i in 0..8usize {
        vector_JsType::__Cr_push_back_T_780bf(buf, (bits.wrapping_shr(8usize.wrapping_mul(i) as u32) & 0xFF) as u8);
    }
}

pub unsafe fn EncodeString(buf: *mut vector_JsType, str_: *const basic_string<i8>) {
    EncodeU32(buf, <basic_string<i8>>::__Cr_size_const_a6eef(str_) as u32);
    for c in rt::values(
        <basic_string<i8>>::__Cr_begin_const_a7072(str_).__i_,
        <basic_string<i8>>::__Cr_end_const_83253(str_).__i_,
    ) {
        vector_JsType::__Cr_push_back_T_780bf(buf, c as u8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBuilder {
    pub r_: *mut Random,
    pub sigs_: vector_WasmSignature,
    pub globals_: vector_Global,
    pub mem_pages_: usize,
}

impl rt::Destroy for WasmBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmBuilder) { WasmBuilder::dtor(this) }
}

impl WasmBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Global::__Cr_dtor_6810b(&raw mut (*this).globals_);
        vector_WasmSignature::__Cr_dtor_df394(&raw mut (*this).sigs_);
    }

    #[inline]
    pub unsafe fn new(r: *mut Random) -> Self {
        Self { r_: r, sigs_: vector_WasmSignature::new(), globals_: vector_Global::new(), mem_pages_: 0 }
    }

    #[inline]
    pub unsafe fn Build(ret: *mut WasmModule, this: *mut Self) {
        *ret = WasmModule::new();
        let _m = rt::guard(ret);
        let num_imports = Random::Index((*this).r_, (Tunable::AsInt(kWasmMaxImports.p()) as usize).wrapping_add(1));
        let num_funcs: usize =
            1usize.wrapping_add(Random::Index((*this).r_, Tunable::AsInt(kWasmMaxFunctions.p()) as usize));
        (*ret).memory = Random::Chance((*this).r_, Tunable::call(kWasmMemoryProb.p()));
        (*ret).table = Random::Chance((*this).r_, Tunable::call(kWasmTableProb.p()));
        let num_globals = Random::Index((*this).r_, (Tunable::AsInt(kWasmMaxGlobals.p()) as usize).wrapping_add(1));
        for _ in 0..num_imports {
            let mut sig = WasmSignature::new();
            let _sig = rt::guard(&raw mut sig);
            let params = Random::Index((*this).r_, (Tunable::AsInt(kWasmMaxParams.p()) as usize).wrapping_add(1));
            for _ in 0..params {
                vector_JsType::__Cr_push_back_T_780bf(&raw mut sig.params, Self::RandomTypeNoI64(this));
            }
            if Random::Coin((*this).r_) {
                vector_JsType::__Cr_push_back_T_780bf(&raw mut sig.results, Self::RandomTypeNoI64(this));
            }
            vector_WasmSignature::push_back_WasmSignature_ref(&raw mut (*ret).imports, &raw const sig);
            vector_WasmSignature::push_back_WasmSignature_ref(&raw mut (*this).sigs_, &raw const sig);
        }
        for _ in 0..num_funcs {
            let mut sig = WasmSignature::new();
            let _sig_2 = rt::guard(&raw mut sig);
            let params = Random::Index((*this).r_, (Tunable::AsInt(kWasmMaxParams.p()) as usize).wrapping_add(1));
            for _ in 0..params {
                vector_JsType::__Cr_push_back_T_780bf(&raw mut sig.params, Self::RandomType(this));
            }
            if Random::Coin((*this).r_) {
                vector_JsType::__Cr_push_back_T_780bf(&raw mut sig.results, Self::RandomType(this));
            }
            vector_WasmSignature::push_back_WasmSignature_ref(&raw mut (*ret).functions, &raw const sig);
            vector_WasmSignature::push_back_WasmSignature_ref(&raw mut (*this).sigs_, &raw const sig);
        }
        for _ in 0..num_globals {
            let type_ = Self::RandomType(this);
            let mut_ = Random::Coin((*this).r_);
            vector_Global::__Cr_push_back_T_780bf(&raw mut (*this).globals_, WasmBuilder_Global { type_, mut_ });
            if mut_ {
                vector_JsType::__Cr_push_back_T_7444b(&raw mut (*ret).globals, type_);
            }
        }
        let b = &raw mut (*ret).bytes;
        vector_JsType::insert___wrap_iter_const_u8_ptr_initializer_list_u8(
            b,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(b)),
            initializer_list::<u8> { __begin_: &[0u8, 0x61, 0x73, 0x6D] as *const [u8; 4] as *const u8, __size_: 4 },
        );
        vector_JsType::insert___wrap_iter_const_u8_ptr_initializer_list_u8(
            b,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(b)),
            initializer_list::<u8> { __begin_: &[1u8, 0, 0, 0] as *const [u8; 4] as *const u8, __size_: 4 },
        );
        vector_JsType::__Cr_push_back_T_780bf(b, 1);
        let mut sec_types = vector_JsType::new();
        let _sec_types = rt::guard(&raw mut sec_types);
        EncodeU32(&raw mut sec_types, vector_WasmSignature::size(&raw const (*this).sigs_) as u32);
        for sig in rt::each(
            vector_WasmSignature::begin(&raw mut (*this).sigs_).__i_,
            vector_WasmSignature::end(&raw mut (*this).sigs_).__i_,
        ) {
            vector_JsType::__Cr_push_back_T_780bf(&raw mut sec_types, 0x60);
            EncodeU32(&raw mut sec_types, vector_JsType::size(&raw const (*sig).params) as u32);
            for t in rt::values(
                vector_JsType::begin_const(&raw const (*sig).params).__i_,
                vector_JsType::end_const(&raw const (*sig).params).__i_,
            ) {
                vector_JsType::__Cr_push_back_T_780bf(&raw mut sec_types, t);
            }
            EncodeU32(&raw mut sec_types, vector_JsType::size(&raw const (*sig).results) as u32);
            for t in rt::values(
                vector_JsType::begin_const(&raw const (*sig).results).__i_,
                vector_JsType::end_const(&raw const (*sig).results).__i_,
            ) {
                vector_JsType::__Cr_push_back_T_780bf(&raw mut sec_types, t);
            }
        }
        EncodeU32(b, vector_JsType::size(&raw const sec_types) as u32);
        vector_JsType::__Cr_insert_T_T_T_542_c4e87(
            b,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(b)),
            vector_JsType::begin(&raw mut sec_types),
            vector_JsType::end(&raw mut sec_types),
        );
        if num_imports > 0 {
            vector_JsType::__Cr_push_back_T_780bf(b, 2);
            let mut sec = vector_JsType::new();
            let _sec = rt::guard(&raw mut sec);
            EncodeU32(&raw mut sec, num_imports as u32);
            for i in 0..num_imports {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_1.p(), c"m".as_ptr(), rt::zeroed!(allocator<i8>));
                    EncodeString(&raw mut sec, t_1.live());
                }
                {
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"f".as_ptr(), {
                        to_string_usize(t_3.p(), i);
                        t_3.live()
                    });
                    EncodeString(&raw mut sec, t_2.live());
                }
                vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, 0);
                EncodeU32(&raw mut sec, i as u32);
            }
            EncodeU32(b, vector_JsType::size(&raw const sec) as u32);
            vector_JsType::__Cr_insert_T_T_T_542_c4e87(
                b,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(b)),
                vector_JsType::begin(&raw mut sec),
                vector_JsType::end(&raw mut sec),
            );
        }
        if num_funcs > 0 {
            vector_JsType::__Cr_push_back_T_780bf(b, 3);
            let mut sec = vector_JsType::new();
            let _sec_2 = rt::guard(&raw mut sec);
            EncodeU32(&raw mut sec, num_funcs as u32);
            for i in 0..num_funcs {
                EncodeU32(&raw mut sec, num_imports.wrapping_add(i) as u32);
            }
            EncodeU32(b, vector_JsType::size(&raw const sec) as u32);
            vector_JsType::__Cr_insert_T_T_T_542_c4e87(
                b,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(b)),
                vector_JsType::begin(&raw mut sec),
                vector_JsType::end(&raw mut sec),
            );
        }
        if (*ret).table {
            vector_JsType::__Cr_push_back_T_780bf(b, 4);
            let mut sec = vector_JsType::new();
            let _sec_3 = rt::guard(&raw mut sec);
            EncodeU32(&raw mut sec, 1);
            vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, 0x70);
            vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, 0);
            EncodeU32(&raw mut sec, num_funcs as u32);
            EncodeU32(b, vector_JsType::size(&raw const sec) as u32);
            vector_JsType::__Cr_insert_T_T_T_542_c4e87(
                b,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(b)),
                vector_JsType::begin(&raw mut sec),
                vector_JsType::end(&raw mut sec),
            );
        }
        if (*ret).memory {
            vector_JsType::__Cr_push_back_T_780bf(b, 5);
            let mut sec = vector_JsType::new();
            let _sec_4 = rt::guard(&raw mut sec);
            EncodeU32(&raw mut sec, 1);
            vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, 0);
            (*this).mem_pages_ =
                1usize.wrapping_add(Random::Index((*this).r_, Tunable::AsInt(kWasmMaxMemoryPages.p()) as usize));
            EncodeU32(&raw mut sec, (*this).mem_pages_ as u32);
            EncodeU32(b, vector_JsType::size(&raw const sec) as u32);
            vector_JsType::__Cr_insert_T_T_T_542_c4e87(
                b,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(b)),
                vector_JsType::begin(&raw mut sec),
                vector_JsType::end(&raw mut sec),
            );
        }
        if num_globals > 0 {
            vector_JsType::__Cr_push_back_T_780bf(b, 6);
            let mut sec = vector_JsType::new();
            let _sec_5 = rt::guard(&raw mut sec);
            EncodeU32(&raw mut sec, num_globals as u32);
            for g in rt::each(
                vector_Global::begin(&raw mut (*this).globals_).__i_,
                vector_Global::end(&raw mut (*this).globals_).__i_,
            ) {
                vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, (*g).type_);
                vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, if (*g).mut_ { 1i32 } else { 0i32 } as u8);
                Self::EmitConst(this, &raw mut sec, (*g).type_);
                vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, 0x0B);
            }
            EncodeU32(b, vector_JsType::size(&raw const sec) as u32);
            vector_JsType::__Cr_insert_T_T_T_542_c4e87(
                b,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(b)),
                vector_JsType::begin(&raw mut sec),
                vector_JsType::end(&raw mut sec),
            );
        }
        {
            vector_JsType::__Cr_push_back_T_780bf(b, 7);
            let mut sec = vector_JsType::new();
            let _sec_6 = rt::guard(&raw mut sec);
            let num_exports = num_funcs
                .wrapping_add(if (*ret).memory { 1i32 } else { 0i32 } as usize)
                .wrapping_add(if (*ret).table { 1i32 } else { 0i32 } as usize)
                .wrapping_add(vector_JsType::size(&raw const (*ret).globals)) as u32;
            EncodeU32(&raw mut sec, num_exports);
            for i in 0..num_funcs {
                {
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_4.p(), c"e".as_ptr(), {
                        to_string_usize(t_5.p(), i);
                        t_5.live()
                    });
                    EncodeString(&raw mut sec, t_4.live());
                }
                vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, 0);
                EncodeU32(&raw mut sec, num_imports.wrapping_add(i) as u32);
            }
            if (*ret).memory {
                {
                    rt::temp!(t_6, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_6.p(), c"mem".as_ptr(), rt::zeroed!(allocator<i8>));
                    EncodeString(&raw mut sec, t_6.live());
                }
                vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, 2);
                EncodeU32(&raw mut sec, 0);
            }
            if (*ret).table {
                {
                    rt::temp!(t_7, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_7.p(), c"tab".as_ptr(), rt::zeroed!(allocator<i8>));
                    EncodeString(&raw mut sec, t_7.live());
                }
                vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, 1);
                EncodeU32(&raw mut sec, 0);
            }
            let mut g_idx: usize = 0;
            let mut g_exp: usize = 0;
            for g in rt::each(
                vector_Global::begin(&raw mut (*this).globals_).__i_,
                vector_Global::end(&raw mut (*this).globals_).__i_,
            ) {
                if (*g).mut_ {
                    {
                        rt::temp!(t_9, basic_string<i8>);
                        rt::temp!(t_8, basic_string<i8>);
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_8.p(), c"g".as_ptr(), {
                            to_string_usize(t_9.p(), g_exp);
                            t_9.live()
                        });
                        EncodeString(&raw mut sec, t_8.live());
                    }
                    g_exp = g_exp.wrapping_add(1);
                    vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, 3);
                    EncodeU32(&raw mut sec, g_idx as u32);
                }
                g_idx = g_idx.wrapping_add(1);
            }
            EncodeU32(b, vector_JsType::size(&raw const sec) as u32);
            vector_JsType::__Cr_insert_T_T_T_542_c4e87(
                b,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(b)),
                vector_JsType::begin(&raw mut sec),
                vector_JsType::end(&raw mut sec),
            );
        }
        if (*ret).table && num_funcs > 0 {
            vector_JsType::__Cr_push_back_T_780bf(b, 9);
            let mut sec = vector_JsType::new();
            let _sec_7 = rt::guard(&raw mut sec);
            EncodeU32(&raw mut sec, 1);
            vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, 0);
            vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, 0x41);
            EncodeI32(&raw mut sec, 0);
            vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, 0x0B);
            EncodeU32(&raw mut sec, num_funcs as u32);
            for i in 0..num_funcs {
                EncodeU32(&raw mut sec, num_imports.wrapping_add(i) as u32);
            }
            EncodeU32(b, vector_JsType::size(&raw const sec) as u32);
            vector_JsType::__Cr_insert_T_T_T_542_c4e87(
                b,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(b)),
                vector_JsType::begin(&raw mut sec),
                vector_JsType::end(&raw mut sec),
            );
        }
        if num_funcs > 0 {
            vector_JsType::__Cr_push_back_T_780bf(b, 10);
            let mut sec = vector_JsType::new();
            let _sec_8 = rt::guard(&raw mut sec);
            EncodeU32(&raw mut sec, num_funcs as u32);
            for i in 0..num_funcs {
                let mut code = vector_JsType::new();
                let _code = rt::guard(&raw mut code);
                let num_locals =
                    Random::Index((*this).r_, (Tunable::AsInt(kWasmMaxLocals.p()) as usize).wrapping_add(1));
                let mut locals = vector_JsType::new();
                let _locals = rt::guard(&raw mut locals);
                vector_JsType::__Cr_reserve_usize_4df19(&raw mut locals, num_locals);
                for _ in 0..num_locals {
                    vector_JsType::__Cr_push_back_T_780bf(&raw mut locals, Self::RandomType(this));
                }
                EncodeU32(&raw mut code, vector_JsType::size(&raw const locals) as u32);
                for t in
                    rt::values(vector_JsType::begin(&raw mut locals).__i_, vector_JsType::end(&raw mut locals).__i_)
                {
                    EncodeU32(&raw mut code, 1);
                    vector_JsType::__Cr_push_back_T_780bf(&raw mut code, t);
                }
                rt::local!(all_locals, vector_JsType);
                vector_JsType::__Cr_ctor_T_b7b0f(
                    all_locals,
                    &raw const (*vector_WasmSignature::op_index(&raw mut (*ret).functions, i)).params,
                );
                let _all_locals = rt::guard(all_locals);
                vector_JsType::__Cr_insert_T_T_T_542_c4e87(
                    all_locals,
                    __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(all_locals)),
                    vector_JsType::begin(&raw mut locals),
                    vector_JsType::end(&raw mut locals),
                );
                let res: WasmType = if vector_JsType::empty(
                    &raw const (*vector_WasmSignature::op_index(&raw mut (*ret).functions, i)).results,
                ) {
                    wasm_type::kI32
                } else {
                    *vector_JsType::op_index(
                        &raw mut (*vector_WasmSignature::op_index(&raw mut (*ret).functions, i)).results,
                        0,
                    )
                };
                let mut block_stack = vector_JsType::new();
                let _block_stack = rt::guard(&raw mut block_stack);
                if !vector_JsType::empty(
                    &raw const (*vector_WasmSignature::op_index(&raw mut (*ret).functions, i)).results,
                ) {
                    vector_JsType::__Cr_push_back_T_7444b(&raw mut block_stack, res);
                }
                Self::BuildExpr(
                    this,
                    &raw mut code,
                    res,
                    all_locals,
                    Tunable::AsInt(kWasmMaxExprDepth.p()),
                    num_imports.wrapping_add(i),
                    &raw mut block_stack,
                    ret,
                );
                if vector_JsType::empty(
                    &raw const (*vector_WasmSignature::op_index(&raw mut (*ret).functions, i)).results,
                ) {
                    vector_JsType::__Cr_push_back_T_780bf(&raw mut code, 0x1A);
                }
                vector_JsType::__Cr_push_back_T_780bf(&raw mut code, 0x0B);
                EncodeU32(&raw mut sec, vector_JsType::size(&raw const code) as u32);
                vector_JsType::__Cr_insert_T_T_T_542_c4e87(
                    &raw mut sec,
                    __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(&raw mut sec)),
                    vector_JsType::begin(&raw mut code),
                    vector_JsType::end(&raw mut code),
                );
            }
            EncodeU32(b, vector_JsType::size(&raw const sec) as u32);
            vector_JsType::__Cr_insert_T_T_T_542_c4e87(
                b,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(b)),
                vector_JsType::begin(&raw mut sec),
                vector_JsType::end(&raw mut sec),
            );
        }
        if (*ret).memory {
            vector_JsType::__Cr_push_back_T_780bf(b, 11);
            let mut sec = vector_JsType::new();
            let _sec_9 = rt::guard(&raw mut sec);
            EncodeU32(&raw mut sec, 1);
            vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, 0);
            vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, 0x41);
            EncodeI32(&raw mut sec, 0);
            vector_JsType::__Cr_push_back_T_780bf(&raw mut sec, 0x0B);
            rt::local!(data, vector_JsType);
            vector_JsType::__Cr_ctor_usize_T_653eb(data, 16, &0x42);
            let _data = rt::guard(data);
            EncodeU32(&raw mut sec, vector_JsType::size(data) as u32);
            vector_JsType::__Cr_insert_T_T_T_542_c4e87(
                &raw mut sec,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(&raw mut sec)),
                vector_JsType::begin(data),
                vector_JsType::end(data),
            );
            EncodeU32(b, vector_JsType::size(&raw const sec) as u32);
            vector_JsType::__Cr_insert_T_T_T_542_c4e87(
                b,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(b)),
                vector_JsType::begin(&raw mut sec),
                vector_JsType::end(&raw mut sec),
            );
        }
        core::mem::forget(_m);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBuilder_Global {
    pub type_: WasmType,
    pub mut_: bool,
}

impl WasmBuilder {
    #[inline]
    pub unsafe fn RandomType(this: *mut Self) -> WasmType {
        let t = Random::Index((*this).r_, 4);
        if t == 0 {
            return wasm_type::kI32;
        }
        if t == 1 {
            return wasm_type::kI64;
        }
        if t == 2 {
            return wasm_type::kF32;
        }
        wasm_type::kF64
    }

    #[inline]
    pub unsafe fn RandomTypeNoI64(this: *mut Self) -> WasmType {
        let t = Random::Index((*this).r_, 3);
        if t == 0 {
            return wasm_type::kI32;
        }
        if t == 1 {
            return wasm_type::kF32;
        }
        wasm_type::kF64
    }

    #[inline]
    pub unsafe fn EmitConst(this: *mut Self, code: *mut vector_JsType, type_: WasmType) {
        if type_ == wasm_type::kI32 {
            vector_JsType::__Cr_push_back_T_780bf(code, 0x41);
            EncodeI32(code, Random::Range((*this).r_, -1000, 1000) as i32);
        } else if type_ == wasm_type::kI64 {
            vector_JsType::__Cr_push_back_T_780bf(code, 0x42);
            EncodeI64(code, Random::Range((*this).r_, -1000, 1000));
        } else if type_ == wasm_type::kF32 {
            vector_JsType::__Cr_push_back_T_780bf(code, 0x43);
            EncodeF32(code, (Random::Double((*this).r_) * 100.0) as f32);
        } else {
            vector_JsType::__Cr_push_back_T_780bf(code, 0x44);
            EncodeF64(code, Random::Double((*this).r_) * 100.0);
        }
    }

    #[inline]
    pub unsafe fn BuildExpr(
        this: *mut Self,
        code: *mut vector_JsType,
        res: WasmType,
        locals: *const vector_JsType,
        depth: i32,
        my_func: usize,
        block_stack: *mut vector_JsType,
        m: *const WasmModule,
    ) {
        if depth <= 0 {
            Self::EmitConst(this, code, res);
            return;
        }
        let choice = Random::Index((*this).r_, 10);
        match choice {
            1 => {
                let mut cands = vector_ElementOfImplCorpusType::new();
                let _cands = rt::guard(&raw mut cands);
                let mut i: usize = 0;
                while i < vector_JsType::size(locals) {
                    if *vector_JsType::op_index_const(locals, i) == res {
                        vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(&raw mut cands, i);
                    }
                    i = i.wrapping_add(1);
                }
                if !vector_ElementOfImplCorpusType::empty(&raw const cands) {
                    vector_JsType::__Cr_push_back_T_780bf(code, 0x20);
                    EncodeU32(code, *Random::Pick_83::<usize>((*this).r_, &raw mut cands) as u32);
                    return;
                }
            }
            2 => {
                let mut cands = vector_ElementOfImplCorpusType::new();
                let _cands_2 = rt::guard(&raw mut cands);
                let mut i: usize = 0;
                while i < vector_Global::size(&raw const (*this).globals_) {
                    if (*vector_Global::op_index(&raw mut (*this).globals_, i)).type_ == res {
                        vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(&raw mut cands, i);
                    }
                    i = i.wrapping_add(1);
                }
                if !vector_ElementOfImplCorpusType::empty(&raw const cands) {
                    vector_JsType::__Cr_push_back_T_780bf(code, 0x23);
                    EncodeU32(code, *Random::Pick_83::<usize>((*this).r_, &raw mut cands) as u32);
                    return;
                }
            }
            3 => {
                let mut arg_type = res;
                if res == wasm_type::kI32 && Random::Coin((*this).r_) {
                    arg_type = Self::RandomType(this);
                }
                Self::BuildExpr(this, code, arg_type, locals, depth.wrapping_sub(1), my_func, block_stack, m);
                Self::BuildExpr(this, code, arg_type, locals, depth.wrapping_sub(1), my_func, block_stack, m);
                if res == arg_type && Random::Chance((*this).r_, 0.2) {
                    if !Random::Chance((*this).r_, Tunable::call(kWasmTrapDivProb.p())) {
                        if arg_type == wasm_type::kI32 {
                            vector_JsType::__Cr_push_back_T_780bf(code, 0x41);
                            EncodeI32(code, 1);
                            vector_JsType::__Cr_push_back_T_780bf(code, 0x72); // i32.or 1 (never 0)
                            vector_JsType::__Cr_push_back_T_780bf(code, 0x6E); // i32.div_u
                        } else if arg_type == wasm_type::kI64 {
                            vector_JsType::__Cr_push_back_T_780bf(code, 0x42);
                            EncodeI64(code, 1);
                            vector_JsType::__Cr_push_back_T_780bf(code, 0x84); // i64.or 1 (never 0)
                            vector_JsType::__Cr_push_back_T_780bf(code, 0x80); // i64.div_u
                        } else if arg_type == wasm_type::kF32 {
                            vector_JsType::__Cr_push_back_T_780bf(code, 0x43);
                            EncodeF32(code, 1.0);
                            vector_JsType::__Cr_push_back_T_780bf(code, 0x92);
                            vector_JsType::__Cr_push_back_T_780bf(code, 0x95); // f32.div
                        } else {
                            vector_JsType::__Cr_push_back_T_780bf(code, 0x44);
                            EncodeF64(code, 1.0);
                            vector_JsType::__Cr_push_back_T_780bf(code, 0xA0);
                            vector_JsType::__Cr_push_back_T_780bf(code, 0xA3); // f64.div
                        }
                    } else if arg_type == wasm_type::kI32 {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0x6D); // i32.div_s
                    } else if arg_type == wasm_type::kI64 {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0x7F); // i64.div_s
                    } else if arg_type == wasm_type::kF32 {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0x95); // f32.div
                    } else {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0xA3); // f64.div
                    }
                } else if arg_type == wasm_type::kI32 {
                    if res == wasm_type::kI32 {
                        vector_JsType::__Cr_push_back_T_780bf(
                            code,
                            if Random::Coin((*this).r_) { 0x6Ai32 } else { 0x6Bi32 } as u8,
                        );
                    } else {
                        vector_JsType::__Cr_push_back_T_780bf(
                            code,
                            if Random::Coin((*this).r_) { 0x46i32 } else { 0x47i32 } as u8,
                        );
                    }
                } else if arg_type == wasm_type::kI64 {
                    if res == wasm_type::kI64 {
                        vector_JsType::__Cr_push_back_T_780bf(
                            code,
                            if Random::Coin((*this).r_) { 0x7Ci32 } else { 0x7Di32 } as u8,
                        );
                    } else {
                        vector_JsType::__Cr_push_back_T_780bf(
                            code,
                            if Random::Coin((*this).r_) { 0x51i32 } else { 0x52i32 } as u8,
                        );
                    }
                } else if arg_type == wasm_type::kF32 {
                    if res == wasm_type::kF32 {
                        vector_JsType::__Cr_push_back_T_780bf(
                            code,
                            if Random::Coin((*this).r_) { 0x92i32 } else { 0x93i32 } as u8,
                        );
                    } else {
                        vector_JsType::__Cr_push_back_T_780bf(
                            code,
                            if Random::Coin((*this).r_) { 0x5Bi32 } else { 0x5Ci32 } as u8,
                        );
                    }
                } else if res == wasm_type::kF64 {
                    vector_JsType::__Cr_push_back_T_780bf(
                        code,
                        if Random::Coin((*this).r_) { 0xA0i32 } else { 0xA1i32 } as u8,
                    );
                } else {
                    vector_JsType::__Cr_push_back_T_780bf(
                        code,
                        if Random::Coin((*this).r_) { 0x61i32 } else { 0x62i32 } as u8,
                    );
                }
                return;
            }
            4 => {
                let mut cands = vector_ElementOfImplCorpusType::new();
                let _cands_3 = rt::guard(&raw mut cands);
                let mut i: usize = 0;
                while i < vector_WasmSignature::size(&raw const (*this).sigs_) {
                    if i < my_func
                        && ((vector_JsType::empty(
                            &raw const (*vector_WasmSignature::op_index(&raw mut (*this).sigs_, i)).results,
                        ) && res == wasm_type::kI32)
                            || (!vector_JsType::empty(
                                &raw const (*vector_WasmSignature::op_index(&raw mut (*this).sigs_, i)).results,
                            ) && *vector_JsType::op_index(
                                &raw mut (*vector_WasmSignature::op_index(&raw mut (*this).sigs_, i)).results,
                                0,
                            ) == res))
                    {
                        vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(&raw mut cands, i);
                    }
                    i = i.wrapping_add(1);
                }
                if !vector_ElementOfImplCorpusType::empty(&raw const cands) {
                    let callee = *Random::Pick_83::<usize>((*this).r_, &raw mut cands);
                    let range_1 = &raw mut (*vector_WasmSignature::op_index(&raw mut (*this).sigs_, callee)).params;
                    for t in rt::values(vector_JsType::begin(range_1).__i_, vector_JsType::end(range_1).__i_) {
                        Self::BuildExpr(this, code, t, locals, depth.wrapping_sub(1), my_func, block_stack, m);
                    }
                    vector_JsType::__Cr_push_back_T_780bf(code, 0x10);
                    EncodeU32(code, callee as u32);
                    if vector_JsType::empty(
                        &raw const (*vector_WasmSignature::op_index(&raw mut (*this).sigs_, callee)).results,
                    ) {
                        Self::EmitConst(this, code, res);
                    }
                    return;
                }
            }
            5 => {
                let mut arg_type = Self::RandomType(this);
                Self::BuildExpr(this, code, arg_type, locals, depth.wrapping_sub(1), my_func, block_stack, m);
                if res == wasm_type::kI32 && arg_type == wasm_type::kI64 {
                    vector_JsType::__Cr_push_back_T_780bf(code, 0xA7);
                } else if res == wasm_type::kI32 && arg_type == wasm_type::kF32 {
                    if Random::Chance((*this).r_, Tunable::call(kWasmTrapConvertProb.p())) {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0xA8);
                    } else {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0xFC);
                        EncodeU32(code, 0);
                    }
                } else if res == wasm_type::kI32 && arg_type == wasm_type::kF64 {
                    if Random::Chance((*this).r_, Tunable::call(kWasmTrapConvertProb.p())) {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0xAA);
                    } else {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0xFC);
                        EncodeU32(code, 2);
                    }
                } else if res == wasm_type::kI64 && arg_type == wasm_type::kI32 {
                    vector_JsType::__Cr_push_back_T_780bf(code, 0xAC);
                } else if res == wasm_type::kI64 && arg_type == wasm_type::kF32 {
                    if Random::Chance((*this).r_, Tunable::call(kWasmTrapConvertProb.p())) {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0xAE);
                    } else {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0xFC);
                        EncodeU32(code, 4);
                    }
                } else if res == wasm_type::kI64 && arg_type == wasm_type::kF64 {
                    if Random::Chance((*this).r_, Tunable::call(kWasmTrapConvertProb.p())) {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0xB0);
                    } else {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0xFC);
                        EncodeU32(code, 6);
                    }
                } else if res == wasm_type::kF32 && arg_type == wasm_type::kI32 {
                    vector_JsType::__Cr_push_back_T_780bf(code, 0xB2);
                } else if res == wasm_type::kF32 && arg_type == wasm_type::kI64 {
                    vector_JsType::__Cr_push_back_T_780bf(code, 0xB4);
                } else if res == wasm_type::kF32 && arg_type == wasm_type::kF64 {
                    vector_JsType::__Cr_push_back_T_780bf(code, 0xB6);
                } else if res == wasm_type::kF64 && arg_type == wasm_type::kI32 {
                    vector_JsType::__Cr_push_back_T_780bf(code, 0xB7);
                } else if res == wasm_type::kF64 && arg_type == wasm_type::kI64 {
                    vector_JsType::__Cr_push_back_T_780bf(code, 0xB9);
                } else if res == wasm_type::kF64 && arg_type == wasm_type::kF32 {
                    vector_JsType::__Cr_push_back_T_780bf(code, 0xBB);
                } else {
                    vector_JsType::__Cr_push_back_T_780bf(code, 0x1A);
                    Self::EmitConst(this, code, res);
                }
                return;
            }
            6 => {
                if (*m).memory {
                    Self::BuildExpr(
                        this,
                        code,
                        wasm_type::kI32,
                        locals,
                        depth.wrapping_sub(1),
                        my_func,
                        block_stack,
                        m,
                    );
                    if !Random::Chance((*this).r_, Tunable::call(kWasmTrapMemoryProb.p())) {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0x41);
                        EncodeI32(code, (*this).mem_pages_.wrapping_mul(65536).wrapping_sub(8) as i32);
                        vector_JsType::__Cr_push_back_T_780bf(code, 0x71);
                    }
                    if res == wasm_type::kI32 {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0x28);
                        EncodeU32(code, 2);
                        EncodeU32(code, 0);
                    } else if res == wasm_type::kI64 {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0x29);
                        EncodeU32(code, 3);
                        EncodeU32(code, 0);
                    } else if res == wasm_type::kF32 {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0x2A);
                        EncodeU32(code, 2);
                        EncodeU32(code, 0);
                    } else {
                        vector_JsType::__Cr_push_back_T_780bf(code, 0x2B);
                        EncodeU32(code, 3);
                        EncodeU32(code, 0);
                    }
                    return;
                }
            }
            7 => {
                vector_JsType::__Cr_push_back_T_7444b(block_stack, res);
                vector_JsType::__Cr_push_back_T_780bf(code, 2);
                vector_JsType::__Cr_push_back_T_780bf(code, res);
                Self::BuildExpr(this, code, res, locals, depth.wrapping_sub(1), my_func, block_stack, m);
                vector_JsType::__Cr_push_back_T_780bf(code, 0x0B);
                vector_JsType::__Cr_pop_back_a6347(block_stack);
                return;
            }
            8 => {
                Self::BuildExpr(this, code, wasm_type::kI32, locals, depth.wrapping_sub(1), my_func, block_stack, m);
                vector_JsType::__Cr_push_back_T_7444b(block_stack, res);
                vector_JsType::__Cr_push_back_T_780bf(code, 4);
                vector_JsType::__Cr_push_back_T_780bf(code, res);
                Self::BuildExpr(this, code, res, locals, depth.wrapping_sub(1), my_func, block_stack, m);
                vector_JsType::__Cr_push_back_T_780bf(code, 5);
                Self::BuildExpr(this, code, res, locals, depth.wrapping_sub(1), my_func, block_stack, m);
                vector_JsType::__Cr_push_back_T_780bf(code, 0x0B);
                vector_JsType::__Cr_pop_back_a6347(block_stack);
                return;
            }
            9 => {
                if !vector_JsType::empty(block_stack) {
                    let mut cands = vector_ElementOfImplCorpusType::new();
                    let _cands_4 = rt::guard(&raw mut cands);
                    let mut i: usize = 0;
                    while i < vector_JsType::size(block_stack) {
                        if *vector_JsType::op_index(
                            block_stack,
                            vector_JsType::size(block_stack).wrapping_sub(1).wrapping_sub(i),
                        ) == res
                        {
                            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(&raw mut cands, i);
                        }
                        i = i.wrapping_add(1);
                    }
                    if !vector_ElementOfImplCorpusType::empty(&raw const cands) {
                        Self::BuildExpr(this, code, res, locals, depth.wrapping_sub(1), my_func, block_stack, m);
                        Self::BuildExpr(
                            this,
                            code,
                            wasm_type::kI32,
                            locals,
                            depth.wrapping_sub(1),
                            my_func,
                            block_stack,
                            m,
                        );
                        vector_JsType::__Cr_push_back_T_780bf(code, 0x0D);
                        EncodeU32(code, *Random::Pick_83::<usize>((*this).r_, &raw mut cands) as u32);
                        return;
                    }
                }
            }
            _ => {}
        }
        Self::EmitConst(this, code, res);
    }
}

/// Builds a module from general building blocks: function types, imports,
/// a memory with data, a function table with an element segment, globals and
/// functions whose bodies are typed expression trees (arithmetic,
/// comparisons, conversions, loads and stores, calls, call_indirect, select,
/// blocks, ifs and bounded loops). Calls only go to lower function indices,
/// loops are counted, and memory addresses are masked, so most executions
/// terminate without a trap.
pub unsafe fn RandomWasmModule(ret: *mut WasmModule, r: *mut Random) {
    let mut builder = WasmBuilder::new(r);
    let _builder = rt::guard(&raw mut builder);
    WasmBuilder::Build(ret, &raw mut builder);
}

/// Value types of the generated modules (their binary encoding).
pub type WasmType = u8;
pub mod wasm_type {
    pub const kI32: u8 = 0x7F;
    pub const kI64: u8 = 0x7E;
    pub const kF32: u8 = 0x7D;
    pub const kF64: u8 = 0x7C;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignature {
    pub params: vector_JsType,
    /// empty or one value
    pub results: vector_JsType,
}

impl rt::Destroy for WasmSignature {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSignature) { WasmSignature::dtor(this) }
}

impl WasmSignature {
    #[inline]
    pub unsafe fn new() -> Self { Self { params: vector_JsType::new(), results: vector_JsType::new() } }

    #[inline]
    pub unsafe fn new_WasmSignature_ref(p1: *mut Self) -> Self {
        Self {
            params: vector_JsType::__Cr_new_T_8c437(&raw mut (*p1).params),
            results: vector_JsType::__Cr_new_T_8c437(&raw mut (*p1).results),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_JsType::__Cr_ctor_T_b7b0f(&raw mut (*this).params, &raw const (*p1).params);
        vector_JsType::__Cr_ctor_T_b7b0f(&raw mut (*this).results, &raw const (*p1).results);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).results);
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).params);
    }
}

/// A random WebAssembly module, valid by construction, and what the JavaScript
/// side needs to use it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModule {
    pub bytes: vector_JsType,
    /// Imported functions "m"."f0", "m"."f1", ... with their signatures.
    pub imports: vector_WasmSignature,
    /// Exported functions "e0", "e1", ... with their signatures.
    pub functions: vector_WasmSignature,
    /// Exported mutable globals "g0", "g1", ... with their types.
    pub globals: vector_JsType,
    /// exported as "mem"
    pub memory: bool,
    /// exported as "tab"
    pub table: bool,
}

impl rt::Destroy for WasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmModule) { WasmModule::dtor(this) }
}

impl WasmModule {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bytes: vector_JsType::new(),
            imports: vector_WasmSignature::new(),
            functions: vector_WasmSignature::new(),
            globals: vector_JsType::new(),
            memory: false,
            table: false,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).globals);
        vector_WasmSignature::__Cr_dtor_df394(&raw mut (*this).functions);
        vector_WasmSignature::__Cr_dtor_df394(&raw mut (*this).imports);
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).bytes);
    }
}
