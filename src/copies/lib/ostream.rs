//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/basic_ostream.h

use crate::imports::getloc;
use crate::lib::bitset::Bitset8;
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::iterator::ostreambuf_iterator;
use crate::lib::locale_dir::{ctype, locale, num_put, use_facet_i8_ctype, use_facet_i8_num_put};
use crate::lib::memory::UniquePtrI8Array;
use crate::lib::ostream::{basic_ostream, basic_ostream_sentry, print_str, print_string};
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::basic_string;
use crate::src::compiler::heap_refs::{
    ContextRef, FeedbackCellRef, FeedbackVectorRef, FunctionTemplateInfoRef, JSObjectRef, MapRef, NameRef,
    PropertyCellRef, SharedFunctionInfoRef, StringRef, print_object_ref,
};
use crate::src::copies::lib::type_traits::__to_unsigned_like;
use crate::src::objects::objects::print_object;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::wasm_module::WasmModule;

impl basic_ostream {
    #[inline]
    pub unsafe fn __put_num_integer_promote_i16(this: *mut Self, __value: i16) -> *mut Self {
        rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(this));
        if basic_ostream_sentry::to_bool(&raw const s) {
            let flags = ios_base::flags(rt::virtual_base::<Self, ios_base>(this, -3)) & ios_base::BASEFIELD;
            let facet: *const num_put = {
                rt::temp!(t, locale);
                getloc(t.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                use_facet_i8_num_put(t.live())
            };
            if num_put::put_isize(
                facet,
                ostreambuf_iterator::new(this),
                rt::virtual_base::<Self, ios_base>(this, -3),
                basic_ios::fill(rt::virtual_base::<Self, basic_ios>(this, -3)),
                if flags == ios_base::OCT || flags == ios_base::HEX {
                    __to_unsigned_like(__value) as isize
                } else {
                    __value as isize
                },
            )
            .failed()
            {
                basic_ios::setstate(
                    rt::virtual_base::<Self, basic_ios>(this, -3),
                    ios_base::BADBIT | ios_base::FAILBIT,
                );
            }
        }
        this
    }

    #[inline]
    pub unsafe fn __put_num_integer_promote_u16(this: *mut Self, __value: u16) -> *mut Self {
        rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(this));
        if basic_ostream_sentry::to_bool(&raw const s) {
            let flags = ios_base::flags(rt::virtual_base::<Self, ios_base>(this, -3)) & ios_base::BASEFIELD;
            let facet: *const num_put = {
                rt::temp!(t, locale);
                getloc(t.p(), rt::virtual_base::<Self, ios_base>(this, -3));
                use_facet_i8_num_put(t.live())
            };
            if num_put::put_usize(
                facet,
                ostreambuf_iterator::new(this),
                rt::virtual_base::<Self, ios_base>(this, -3),
                basic_ios::fill(rt::virtual_base::<Self, basic_ios>(this, -3)),
                if flags == ios_base::OCT || flags == ios_base::HEX { __value as usize } else { __value as usize },
            )
            .failed()
            {
                basic_ios::setstate(
                    rt::virtual_base::<Self, basic_ios>(this, -3),
                    ios_base::BADBIT | ios_base::FAILBIT,
                );
            }
        }
        this
    }

    pub unsafe fn shl_i16(this: *mut Self, __n: i16) -> *mut Self { Self::__put_num_integer_promote_i16(this, __n) }

    pub unsafe fn shl_u16(this: *mut Self, __n: u16) -> *mut Self { Self::__put_num_integer_promote_u16(this, __n) }

    pub unsafe fn shl_f32(this: *mut Self, __n: f32) -> *mut Self { Self::shl_f64(this, __n as f64) }

    /// 27.7.2.7 Unformatted output:
    pub unsafe fn put(this: *mut Self, __c: i8) -> *mut Self {
        rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(this));
        if basic_ostream_sentry::to_bool(&raw const s) {
            let mut o = ostreambuf_iterator::new(this);
            ostreambuf_iterator::assign(ostreambuf_iterator::deref(&raw mut o), __c);
            if o.failed() {
                basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), ios_base::BADBIT);
            }
        }
        this
    }

    pub unsafe fn write(this: *mut Self, __s: *const i8, __n: isize) -> *mut Self {
        rt::scoped!(basic_ostream_sentry, sen = basic_ostream_sentry::new(this));
        if basic_ostream_sentry::to_bool(&raw const sen) && __n != 0 {
            if basic_streambuf::sputn(basic_ios::rdbuf(rt::virtual_base::<Self, basic_ios>(this, -3)), __s, __n) != __n
            {
                basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), ios_base::BADBIT);
            }
        }
        this
    }
}

#[inline]
pub unsafe fn endl(__os: *mut basic_ostream) -> *mut basic_ostream {
    basic_ostream::put(
        __os,
        basic_ios::widen(rt::virtual_base_const::<basic_ostream, basic_ios>(__os, -3), b'\n' as i8),
    );
    basic_ostream::flush(__os);
    __os
}

pub unsafe fn shl_i8(__os: *mut StdoutStream, __x: *mut i8) -> *mut StdoutStream {
    print_str(__os as *mut basic_ostream, __x);
    __os
}

pub unsafe fn shl_wasm_module(__os: *mut StdoutStream, __x: *const WasmModule) -> *mut StdoutStream {
    basic_ostream::shl_void(__os as *mut basic_ostream, __x as *const rt::c_void);
    __os
}

pub unsafe fn shl_string_2(__os: *mut StdoutStream, __x: *const basic_string<i8>) -> *mut StdoutStream {
    print_string(__os as *mut basic_ostream, __x);
    __os
}

pub unsafe fn shl_heap_object(__os: *mut StdoutStream, __x: TaggedHeapObject) -> *mut StdoutStream {
    print_object(__os as *mut basic_ostream, TaggedObject::from_tagged_impl(__x.base));
    __os
}

pub unsafe fn shl_string(__os: *mut StdoutStream, __x: Tagged<String>) -> *mut StdoutStream {
    print_object(__os as *mut basic_ostream, TaggedObject::from_tagged_impl(__x.base.base));
    __os
}

pub unsafe fn shl_context_ref(__os: *mut StdoutStream, __x: ContextRef) -> *mut StdoutStream {
    print_object_ref(__os as *mut basic_ostream, __x.base.base);
    __os
}

pub unsafe fn shl_feedback_cell_ref(__os: *mut StdoutStream, __x: FeedbackCellRef) -> *mut StdoutStream {
    print_object_ref(__os as *mut basic_ostream, __x.base.base);
    __os
}

pub unsafe fn shl_feedback_vector_ref(__os: *mut StdoutStream, __x: FeedbackVectorRef) -> *mut StdoutStream {
    print_object_ref(__os as *mut basic_ostream, __x.base.base);
    __os
}

pub unsafe fn shl_function_template_info_ref(
    __os: *mut StdoutStream,
    __x: FunctionTemplateInfoRef,
) -> *mut StdoutStream {
    print_object_ref(__os as *mut basic_ostream, __x.base.base);
    __os
}

pub unsafe fn shl_js_object_ref(__os: *mut StdoutStream, __x: JSObjectRef) -> *mut StdoutStream {
    print_object_ref(__os as *mut basic_ostream, __x.base.base.base);
    __os
}

pub unsafe fn shl_map_ref(__os: *mut StdoutStream, __x: MapRef) -> *mut StdoutStream {
    print_object_ref(__os as *mut basic_ostream, __x.base.base);
    __os
}

pub unsafe fn shl_name_ref(__os: *mut StdoutStream, __x: NameRef) -> *mut StdoutStream {
    print_object_ref(__os as *mut basic_ostream, __x.base.base);
    __os
}

pub unsafe fn shl_property_cell_ref(__os: *mut StdoutStream, __x: PropertyCellRef) -> *mut StdoutStream {
    print_object_ref(__os as *mut basic_ostream, __x.base.base);
    __os
}

pub unsafe fn shl_shared_function_info_ref(__os: *mut StdoutStream, __x: SharedFunctionInfoRef) -> *mut StdoutStream {
    print_object_ref(__os as *mut basic_ostream, __x.base.base);
    __os
}

pub unsafe fn shl_string_ref(__os: *mut StdoutStream, __x: StringRef) -> *mut StdoutStream {
    print_object_ref(__os as *mut basic_ostream, __x.base.base.base);
    __os
}

pub unsafe fn shl_void(__os: *mut StdoutStream, __x: *mut rt::c_void) -> *mut StdoutStream {
    basic_ostream::shl_void(__os as *mut basic_ostream, __x);
    __os
}

#[inline]
pub unsafe fn print_i8(__os: *mut basic_ostream, __p: UniquePtrI8Array) -> *mut basic_ostream {
    print_str(__os, __p.get())
}

pub unsafe fn print_bitset(__os: *mut basic_ostream, __x: *const Bitset8) -> *mut basic_ostream {
    rt::temp!(t, locale);
    rt::temp!(t_2, locale);
    rt::temp!(t_3, basic_string<i8>);
    Bitset8::to_string_2(
        t_3.p(),
        __x,
        ctype::widen(
            use_facet_i8_ctype({
                getloc(t.p(), rt::virtual_base_const::<basic_ostream, ios_base>(__os, -3));
                t.live()
            }),
            b'0' as i8,
        ),
        ctype::widen(
            use_facet_i8_ctype({
                getloc(t_2.p(), rt::virtual_base_const::<basic_ostream, ios_base>(__os, -3));
                t_2.live()
            }),
            b'1' as i8,
        ),
    );
    print_string(__os, t_3.live())
}
