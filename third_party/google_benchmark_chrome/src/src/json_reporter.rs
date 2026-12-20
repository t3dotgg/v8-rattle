// Copyright 2015 Google Inc. All rights reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/google_benchmark_chrome/src/src/json_reporter.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__math::traits::{isinf_f64, isnan_f64};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator_f38d, __tree_iterator_af2b};
use crate::lib::__utility::pair::{pair_const_string_Counter, pair_const_string_const_string};
use crate::lib::__vector::vector::{vector_BenchmarkInstance, vector_CacheInfo, vector_Run, vector_f64};
use crate::lib::iomanip::{__Cr_setprecision_i32_62ece, op_shl___iom_t5_ref};
use crate::lib::ios::scientific;
use crate::lib::map::{
    UserCounters, __Cr_op_ne_T_T_02a41, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator, map_string_string,
};
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::opaque::{__value_type_const_string_const_string, __value_type_string_Counter};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::MemoryManager;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkName, BenchmarkReporter, BenchmarkReporter_Context, BenchmarkReporter_Run, GetTimeUnitString, JSONReporter,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    SkippedWithError, SkippedWithMessage, kPercentage, kTime,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::{CPUInfo, system_info_aslr};
use crate::third_party::google_benchmark_chrome::src::src::benchmark::{GetBenchmarkVersion, GetGlobalContext};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::complexity::GetBigOString;
use crate::third_party::google_benchmark_chrome::src::src::reporter::BenchmarkReporter_Context_executable_name;
use crate::third_party::google_benchmark_chrome::src::src::string_util::StrFormat;
use crate::third_party::google_benchmark_chrome::src::src::timers::LocalDateTimeString;
use crate::third_party::libc__::src::src::string::to_string_isize;
use rt::offset_of;

pub unsafe fn StrEscape(ret: *mut basic_string<i8>, s: *const basic_string<i8>) {
    <basic_string<i8>>::ctor(ret);
    let _tmp = rt::guard(ret);
    <basic_string<i8>>::__Cr_reserve_usize_7eeac(ret, <basic_string<i8>>::__Cr_size_const_a6eef(s));
    for c in
        rt::values(<basic_string<i8>>::__Cr_begin_const_a7072(s).__i_, <basic_string<i8>>::__Cr_end_const_83253(s).__i_)
    {
        match c as u8 {
            8 => {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\b".as_ptr());
            }
            12 => {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\f".as_ptr());
            }
            b'\n' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\n".as_ptr());
            }
            b'\r' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\r".as_ptr());
            }
            b'\t' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\t".as_ptr());
            }
            b'\\' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\\\".as_ptr());
            }
            b'"' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\\"".as_ptr());
            }
            _ => {
                <basic_string<i8>>::op_add_assign(ret, c);
            }
        }
    }
    core::mem::forget(_tmp);
}

pub unsafe fn FormatKV_string_ref(
    ret: *mut basic_string<i8>,
    key: *const basic_string<i8>,
    value: *const basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        StrFormat(
            ret,
            c"\"%s\": \"%s\"".as_ptr(),
            rt::va!(
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    StrEscape(t_1.p(), key);
                    t_1.live()
                }),
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    StrEscape(t_2.p(), value);
                    t_2.live()
                })
            ),
        );
    }
}

pub unsafe fn FormatKV_i8_ptr(ret: *mut basic_string<i8>, key: *const basic_string<i8>, value: *const i8) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        StrFormat(
            ret,
            c"\"%s\": \"%s\"".as_ptr(),
            rt::va!(
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    StrEscape(t_1.p(), key);
                    t_1.live()
                }),
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    StrEscape(t_2.p(), {
                        <basic_string<i8>>::ctor_0(t_3.p(), value, rt::zeroed!(allocator<i8>));
                        t_3.live()
                    });
                    t_2.live()
                })
            ),
        );
    }
}

pub unsafe fn FormatKV_bool(ret: *mut basic_string<i8>, key: *const basic_string<i8>, value: bool) {
    {
        rt::temp!(t_1, basic_string<i8>);
        StrFormat(
            ret,
            c"\"%s\": %s".as_ptr(),
            rt::va!(
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    StrEscape(t_1.p(), key);
                    t_1.live()
                }),
                if value { c"true".as_ptr() } else { c"false".as_ptr() }
            ),
        );
    }
}

pub unsafe fn FormatKV_isize(ret: *mut basic_string<i8>, key: *const basic_string<i8>, value: isize) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    // We really want to just dump the integer as-is,
    // without the system locale interfering.
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8(
                        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        b'"' as i8,
                    ),
                    {
                        StrEscape(t_1.p(), key);
                        t_1.live()
                    },
                ),
                c"\": ".as_ptr(),
            ),
            {
                to_string_isize(t_2.p(), value);
                t_2.live()
            },
        );
    }
    stringstream::str__const(ret, ss);
}

pub unsafe fn FormatKV_i32(ret: *mut basic_string<i8>, key: *const basic_string<i8>, value: i32) {
    FormatKV_isize(ret, key, value as isize);
}

pub unsafe fn FormatKV(ret: *mut basic_string<i8>, key: *const basic_string<i8>, value: f64) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    {
        rt::temp!(t_1, basic_string<i8>);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8(
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    b'"' as i8,
                ),
                {
                    StrEscape(t_1.p(), key);
                    t_1.live()
                },
            ),
            c"\": ".as_ptr(),
        );
    }
    if isnan_f64(value) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                if value < 0.0 { c"-".as_ptr() } else { rt::EMPTY.as_ptr() },
            ),
            c"NaN".as_ptr(),
        );
    } else if isinf_f64(value) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                if value < 0.0 { c"-".as_ptr() } else { rt::EMPTY.as_ptr() },
            ),
            c"Infinity".as_ptr(),
        );
    } else {
        let max_digits10: i32 = 17;
        let max_fractional_digits10 = max_digits10 - 1;
        ostream::op_shl_f64(
            op_shl___iom_t5_ref(
                ostream::__Cr_op_shl_fn_912af(
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    Some(scientific),
                ),
                __Cr_setprecision_i32_62ece(max_fractional_digits10),
            ),
            value,
        );
    }
    stringstream::str__const(ret, ss);
}

pub unsafe fn RoundDouble(v: f64) -> isize { rt::math::lround(v) as isize }

impl JSONReporter {
    pub unsafe fn ReportContext(this: *mut Self, context: *const BenchmarkReporter_Context) -> bool {
        let out = BenchmarkReporter::GetOutputStream(this as *const BenchmarkReporter);
        op_shl_char_traits_i8_i8_ptr(out, c"{\n".as_ptr());
        rt::local!(inner_indent, basic_string<i8>);
        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
            inner_indent,
            2,
            b' ' as i8,
            rt::zeroed!(allocator<i8>),
        );
        let _inner_indent = rt::guard(inner_indent);
        // Open context block and print context information.
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(out, inner_indent),
            c"\"context\": {\n".as_ptr(),
        );
        rt::local!(indent, basic_string<i8>);
        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(indent, 4, b' ' as i8, rt::zeroed!(allocator<i8>));
        let _indent = rt::guard(indent);
        rt::local!(walltime_value, basic_string<i8>);
        LocalDateTimeString(walltime_value);
        let _walltime_value = rt::guard(walltime_value);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                    FormatKV_string_ref(
                        t_1.p(),
                        {
                            <basic_string<i8>>::ctor_0(t_2.p(), c"date".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_2.live()
                        },
                        walltime_value,
                    );
                    t_1.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                    FormatKV_string_ref(
                        t_3.p(),
                        {
                            <basic_string<i8>>::ctor_0(t_4.p(), c"host_name".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_4.live()
                        },
                        &raw const (*(*context).sys_info).name,
                    );
                    t_3.live()
                }),
                c",\n".as_ptr(),
            );
        }
        if !(*BenchmarkReporter_Context_executable_name.p()).is_null() {
            {
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV_i8_ptr(
                            t_5.p(),
                            {
                                <basic_string<i8>>::ctor_0(t_6.p(), c"executable".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_6.live()
                            },
                            *BenchmarkReporter_Context_executable_name.p(),
                        );
                        t_5.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        let info = (*context).cpu_info;
        {
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                    FormatKV_isize(
                        t_7.p(),
                        {
                            <basic_string<i8>>::ctor_0(t_8.p(), c"num_cpus".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_8.live()
                        },
                        (*info).num_cpus as isize,
                    );
                    t_7.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                    FormatKV_isize(
                        t_9.p(),
                        {
                            <basic_string<i8>>::ctor_0(t_10.p(), c"mhz_per_cpu".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_10.live()
                        },
                        RoundDouble((*info).cycles_per_second / 1000000.0),
                    );
                    t_9.live()
                }),
                c",\n".as_ptr(),
            );
        }
        if CPUInfo::UNKNOWN != (*info).scaling {
            {
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV_bool(
                            t_11.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_12.p(),
                                    c"cpu_scaling_enabled".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_12.live()
                            },
                            (*info).scaling == CPUInfo::ENABLED,
                        );
                        t_11.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        let sysinfo = (*context).sys_info;
        if system_info_aslr::UNKNOWN != (*sysinfo).ASLRStatus {
            {
                rt::temp!(t_14, basic_string<i8>);
                rt::temp!(t_13, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV_bool(
                            t_13.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_14.p(),
                                    c"aslr_enabled".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_14.live()
                            },
                            (*sysinfo).ASLRStatus == system_info_aslr::ENABLED,
                        );
                        t_13.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(out, indent), c"\"caches\": [\n".as_ptr());
        {
            rt::temp!(t_15, basic_string<i8>);
            <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
                t_15.p(),
                6,
                b' ' as i8,
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(indent, t_15.live());
        }
        rt::local!(cache_indent, basic_string<i8>);
        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
            cache_indent,
            8,
            b' ' as i8,
            rt::zeroed!(allocator<i8>),
        );
        let _cache_indent = rt::guard(cache_indent);
        let mut i: usize = 0;
        while i < vector_CacheInfo::size(&raw const (*info).caches) {
            let CI = vector_CacheInfo::op_index_const(&raw const (*info).caches, i);
            op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(out, indent), c"{\n".as_ptr());
            {
                rt::temp!(t_17, basic_string<i8>);
                rt::temp!(t_16, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, cache_indent), {
                        FormatKV_string_ref(
                            t_16.p(),
                            {
                                <basic_string<i8>>::ctor_0(t_17.p(), c"type".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_17.live()
                            },
                            &raw const (*CI).type_,
                        );
                        t_16.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t_19, basic_string<i8>);
                rt::temp!(t_18, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, cache_indent), {
                        FormatKV_isize(
                            t_18.p(),
                            {
                                <basic_string<i8>>::ctor_0(t_19.p(), c"level".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_19.live()
                            },
                            (*CI).level_ as isize,
                        );
                        t_18.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t_21, basic_string<i8>);
                rt::temp!(t_20, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, cache_indent), {
                        FormatKV_isize(
                            t_20.p(),
                            {
                                <basic_string<i8>>::ctor_0(t_21.p(), c"size".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_21.live()
                            },
                            (*CI).size as isize,
                        );
                        t_20.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t_23, basic_string<i8>);
                rt::temp!(t_22, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, cache_indent), {
                        FormatKV_isize(
                            t_22.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_23.p(),
                                    c"num_sharing".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_23.live()
                            },
                            (*CI).num_sharing as isize,
                        );
                        t_22.live()
                    }),
                    c"\n".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(out, indent), c"}".as_ptr());
            if i != vector_CacheInfo::size(&raw const (*info).caches).wrapping_sub(1) {
                op_shl_char_traits_i8_i8_ptr(out, c",".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr(out, c"\n".as_ptr());
            i += 1;
        }
        {
            rt::temp!(t_24, basic_string<i8>);
            <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
                t_24.p(),
                4,
                b' ' as i8,
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(indent, t_24.live());
        }
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(out, indent), c"],\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(out, indent), c"\"load_avg\": [".as_ptr());
        let mut it = vector_f64::begin_const(&raw const (*info).load_avg);
        while !__Cr_op_eq_T_T_1f82b::<f64>(it, vector_f64::end_const(&raw const (*info).load_avg)) {
            ostream::op_shl_f64(out, *__wrap_iter::<*const f64>::__Cr_op_post_inc_i32_051b7(&raw mut it, 0).op_deref());
            if !__Cr_op_eq_T_T_1f82b::<f64>(it, vector_f64::end_const(&raw const (*info).load_avg)) {
                op_shl_char_traits_i8_i8_ptr(out, c",".as_ptr());
            }
        }
        op_shl_char_traits_i8_i8_ptr(out, c"],\n".as_ptr());
        {
            rt::temp!(t_26, basic_string<i8>);
            rt::temp!(t_27, basic_string<i8>);
            rt::temp!(t_25, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                FormatKV_string_ref(
                    t_25.p(),
                    {
                        <basic_string<i8>>::ctor_0(t_26.p(), c"library_version".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_26.live()
                    },
                    {
                        GetBenchmarkVersion(t_27.p());
                        t_27.live()
                    },
                );
                t_25.live()
            });
        }
        op_shl_char_traits_i8_i8_ptr(out, c",\n".as_ptr());
        {
            rt::temp!(t_29, basic_string<i8>);
            rt::temp!(t_28, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                FormatKV_i8_ptr(
                    t_28.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_29.p(),
                            c"library_build_type".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_29.live()
                    },
                    JSONReporter_ReportContext_build_type.p() as *const i8,
                );
                t_28.live()
            });
        }
        op_shl_char_traits_i8_i8_ptr(out, c",\n".as_ptr());
        // NOTE: our json schema is not strictly tied to the library version!
        {
            rt::temp!(t_31, basic_string<i8>);
            rt::temp!(t_30, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                FormatKV_i32(
                    t_30.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_31.p(),
                            c"json_schema_version".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_31.live()
                    },
                    1,
                );
                t_30.live()
            });
        }
        let global_context = *GetGlobalContext();
        if !global_context.is_null() {
            let mut begin_1 = map_string_string::begin::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(global_context);
            let end_1 = map_string_string::end::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(global_context);
            while __Cr_op_ne_T_T_c0603::<
                basic_string<i8>,
                basic_string<i8>,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(begin_1, end_1)
            {
                let kv = __map_iterator::<__tree_iterator_af2b>::__Cr_op_deref_const_c8ca7(&raw const begin_1)
                    as *const pair_const_string_const_string;
                op_shl_char_traits_i8_i8_ptr(out, c",\n".as_ptr());
                {
                    rt::temp!(t_32, basic_string<i8>);
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV_string_ref(t_32.p(), &raw const (*kv).first, &raw const (*kv).second);
                        t_32.live()
                    });
                }
                __map_iterator::<__tree_iterator_af2b>::op_inc(&raw mut begin_1);
            }
        }
        op_shl_char_traits_i8_i8_ptr(out, c"\n".as_ptr());
        // Close context block and open the list of benchmarks.
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(out, inner_indent), c"},\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(out, inner_indent),
            c"\"benchmarks\": [\n".as_ptr(),
        );
        true
    }
}

pub static JSONReporter_ReportContext_build_type: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"release"));

impl JSONReporter {
    pub unsafe fn ReportRuns(this: *mut Self, reports: *const vector_Run) {
        if vector_Run::empty(reports) {
            return;
        }
        rt::local!(indent, basic_string<i8>);
        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(indent, 4, b' ' as i8, rt::zeroed!(allocator<i8>));
        let _indent = rt::guard(indent);
        let out = BenchmarkReporter::GetOutputStream(this as *const BenchmarkReporter);
        if !(*this).first_report_ {
            op_shl_char_traits_i8_i8_ptr(out, c",\n".as_ptr());
        }
        (*this).first_report_ = false;
        let mut it = vector_Run::begin_const(reports);
        while !__Cr_op_eq_T_T_1f82b::<BenchmarkReporter_Run>(it, vector_Run::end_const(reports)) {
            op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(out, indent), c"{\n".as_ptr());
            Self::PrintRunData(this, it.op_deref());
            op_shl_char_traits_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), b'}' as i8);
            let mut it_cp = it;
            let p_1 = __wrap_iter::<*const BenchmarkReporter_Run>::__Cr_op_inc_9f5ff(&raw mut it_cp)
                as *const __wrap_iter<*const BenchmarkReporter_Run>;
            let a_2 = vector_Run::end_const(reports);
            if !__Cr_op_eq_T_T_1f82b::<BenchmarkReporter_Run>(*p_1, a_2) {
                op_shl_char_traits_i8_i8_ptr(out, c",\n".as_ptr());
            }
            __wrap_iter::<*const BenchmarkReporter_Run>::__Cr_op_inc_9f5ff(&raw mut it);
        }
    }

    pub unsafe fn Finalize(this: *mut Self) {
        // Close the list of benchmarks and the top level object.
        op_shl_char_traits_i8_i8_ptr(
            BenchmarkReporter::GetOutputStream(this as *const BenchmarkReporter),
            c"\n  ]\n}\n".as_ptr(),
        );
    }

    pub unsafe fn PrintRunData(this: *mut Self, run: *const BenchmarkReporter_Run) {
        rt::local!(indent, basic_string<i8>);
        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(indent, 6, b' ' as i8, rt::zeroed!(allocator<i8>));
        let _indent = rt::guard(indent);
        let out = BenchmarkReporter::GetOutputStream(this as *const BenchmarkReporter);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                    FormatKV_string_ref(
                        t_1.p(),
                        {
                            <basic_string<i8>>::ctor_0(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_2.live()
                        },
                        {
                            BenchmarkReporter_Run::benchmark_name(t_3.p(), run);
                            t_3.live()
                        },
                    );
                    t_1.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                    FormatKV_isize(
                        t_4.p(),
                        {
                            <basic_string<i8>>::ctor_0(t_5.p(), c"family_index".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_5.live()
                        },
                        (*run).family_index,
                    );
                    t_4.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                    FormatKV_isize(
                        t_6.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_7.p(),
                                c"per_family_instance_index".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_7.live()
                        },
                        (*run).per_family_instance_index,
                    );
                    t_6.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                    FormatKV_string_ref(
                        t_8.p(),
                        {
                            <basic_string<i8>>::ctor_0(t_9.p(), c"run_name".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_9.live()
                        },
                        {
                            BenchmarkName::str_(t_10.p(), &raw const (*run).run_name);
                            t_10.live()
                        },
                    );
                    t_8.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_12, basic_string<i8>);
            let mut t_13 = rt::room!(JSONReporter_PrintRunData_Lambda_259);
            rt::temp!(t_11, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                    FormatKV_i8_ptr(
                        t_11.p(),
                        {
                            <basic_string<i8>>::ctor_0(t_12.p(), c"run_type".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_12.live()
                        },
                        JSONReporter_PrintRunData_Lambda_259::call({
                            t_13 = JSONReporter_PrintRunData_Lambda_259 { run };
                            &raw const t_13
                        }),
                    );
                    t_11.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_15, basic_string<i8>);
            rt::temp!(t_14, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                    FormatKV_isize(
                        t_14.p(),
                        {
                            <basic_string<i8>>::ctor_0(t_15.p(), c"repetitions".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_15.live()
                        },
                        (*run).repetitions,
                    );
                    t_14.live()
                }),
                c",\n".as_ptr(),
            );
        }
        if (*run).run_type != BenchmarkReporter_Run::RT_Aggregate {
            {
                rt::temp!(t_17, basic_string<i8>);
                rt::temp!(t_16, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV_isize(
                            t_16.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_17.p(),
                                    c"repetition_index".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_17.live()
                            },
                            (*run).repetition_index,
                        );
                        t_16.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        {
            rt::temp!(t_19, basic_string<i8>);
            rt::temp!(t_18, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                    FormatKV_isize(
                        t_18.p(),
                        {
                            <basic_string<i8>>::ctor_0(t_19.p(), c"threads".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_19.live()
                        },
                        (*run).threads,
                    );
                    t_18.live()
                }),
                c",\n".as_ptr(),
            );
        }
        if (*run).run_type == BenchmarkReporter_Run::RT_Aggregate {
            {
                rt::temp!(t_21, basic_string<i8>);
                rt::temp!(t_20, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV_string_ref(
                            t_20.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_21.p(),
                                    c"aggregate_name".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_21.live()
                            },
                            &raw const (*run).aggregate_name,
                        );
                        t_20.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t_23, basic_string<i8>);
                let mut t_24 = rt::room!(JSONReporter_PrintRunData_Lambda_276);
                rt::temp!(t_22, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV_i8_ptr(
                            t_22.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_23.p(),
                                    c"aggregate_unit".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_23.live()
                            },
                            JSONReporter_PrintRunData_Lambda_276::call({
                                t_24 = JSONReporter_PrintRunData_Lambda_276 { run };
                                &raw const t_24
                            }),
                        );
                        t_22.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        if SkippedWithError == (*run).skipped {
            {
                rt::temp!(t_26, basic_string<i8>);
                rt::temp!(t_25, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV_bool(
                            t_25.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_26.p(),
                                    c"error_occurred".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_26.live()
                            },
                            true,
                        );
                        t_25.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t_28, basic_string<i8>);
                rt::temp!(t_27, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV_string_ref(
                            t_27.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_28.p(),
                                    c"error_message".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_28.live()
                            },
                            &raw const (*run).skip_message,
                        );
                        t_27.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        } else if SkippedWithMessage == (*run).skipped {
            {
                rt::temp!(t_30, basic_string<i8>);
                rt::temp!(t_29, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV_bool(
                            t_29.p(),
                            {
                                <basic_string<i8>>::ctor_0(t_30.p(), c"skipped".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_30.live()
                            },
                            true,
                        );
                        t_29.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t_32, basic_string<i8>);
                rt::temp!(t_31, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV_string_ref(
                            t_31.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_32.p(),
                                    c"skip_message".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_32.live()
                            },
                            &raw const (*run).skip_message,
                        );
                        t_31.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        if !(*run).report_big_o && !(*run).report_rms {
            {
                rt::temp!(t_34, basic_string<i8>);
                rt::temp!(t_33, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV_isize(
                            t_33.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_34.p(),
                                    c"iterations".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_34.live()
                            },
                            (*run).iterations,
                        );
                        t_33.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            if (*run).run_type != BenchmarkReporter_Run::RT_Aggregate || (*run).aggregate_unit == kTime {
                {
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                            FormatKV(
                                t_35.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_36.p(),
                                        c"real_time".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_36.live()
                                },
                                BenchmarkReporter_Run::GetAdjustedRealTime(run),
                            );
                            t_35.live()
                        }),
                        c",\n".as_ptr(),
                    );
                }
                {
                    rt::temp!(t_38, basic_string<i8>);
                    rt::temp!(t_37, basic_string<i8>);
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV(
                            t_37.p(),
                            {
                                <basic_string<i8>>::ctor_0(t_38.p(), c"cpu_time".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_38.live()
                            },
                            BenchmarkReporter_Run::GetAdjustedCPUTime(run),
                        );
                        t_37.live()
                    });
                }
            } else {
                {
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                            FormatKV(
                                t_39.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_40.p(),
                                        c"real_time".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_40.live()
                                },
                                (*run).real_accumulated_time,
                            );
                            t_39.live()
                        }),
                        c",\n".as_ptr(),
                    );
                }
                {
                    rt::temp!(t_42, basic_string<i8>);
                    rt::temp!(t_41, basic_string<i8>);
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV(
                            t_41.p(),
                            {
                                <basic_string<i8>>::ctor_0(t_42.p(), c"cpu_time".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_42.live()
                            },
                            (*run).cpu_accumulated_time,
                        );
                        t_41.live()
                    });
                }
            }
            {
                rt::temp!(t_44, basic_string<i8>);
                rt::temp!(t_43, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(out, c",\n".as_ptr()), indent),
                    {
                        FormatKV_i8_ptr(
                            t_43.p(),
                            {
                                <basic_string<i8>>::ctor_0(t_44.p(), c"time_unit".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_44.live()
                            },
                            GetTimeUnitString((*run).time_unit),
                        );
                        t_43.live()
                    },
                );
            }
        } else if (*run).report_big_o {
            {
                rt::temp!(t_46, basic_string<i8>);
                rt::temp!(t_45, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV(
                            t_45.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_46.p(),
                                    c"cpu_coefficient".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_46.live()
                            },
                            BenchmarkReporter_Run::GetAdjustedCPUTime(run),
                        );
                        t_45.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t_48, basic_string<i8>);
                rt::temp!(t_47, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV(
                            t_47.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_48.p(),
                                    c"real_coefficient".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_48.live()
                            },
                            BenchmarkReporter_Run::GetAdjustedRealTime(run),
                        );
                        t_47.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t_50, basic_string<i8>);
                rt::temp!(t_51, basic_string<i8>);
                rt::temp!(t_49, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                        FormatKV_string_ref(
                            t_49.p(),
                            {
                                <basic_string<i8>>::ctor_0(t_50.p(), c"big_o".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_50.live()
                            },
                            {
                                GetBigOString(t_51.p(), (*run).complexity);
                                t_51.live()
                            },
                        );
                        t_49.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t_53, basic_string<i8>);
                rt::temp!(t_52, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                    FormatKV_i8_ptr(
                        t_52.p(),
                        {
                            <basic_string<i8>>::ctor_0(t_53.p(), c"time_unit".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_53.live()
                        },
                        GetTimeUnitString((*run).time_unit),
                    );
                    t_52.live()
                });
            }
        } else if (*run).report_rms {
            {
                rt::temp!(t_55, basic_string<i8>);
                rt::temp!(t_54, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, indent), {
                    FormatKV(
                        t_54.p(),
                        {
                            <basic_string<i8>>::ctor_0(t_55.p(), c"rms".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_55.live()
                        },
                        BenchmarkReporter_Run::GetAdjustedCPUTime(run),
                    );
                    t_54.live()
                });
            }
        }
        let mut begin_1 = UserCounters::begin_const::<
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(&raw const (*run).counters);
        let end_1 = UserCounters::end_const::<
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(&raw const (*run).counters);
        while __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            Counter,
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(begin_1, end_1)
        {
            let c = __map_const_iterator::<__tree_const_iterator_f38d>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            {
                rt::temp!(t_56, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(out, c",\n".as_ptr()), indent),
                    {
                        FormatKV(t_56.p(), &raw const (*c).first, *Counter::to_f64_ref_const(&raw const (*c).second));
                        t_56.live()
                    },
                );
            }
            __map_const_iterator::<__tree_const_iterator_f38d>::op_inc(&raw mut begin_1);
        }
        if (*run).memory_result.memory_iterations > 0 {
            let memory_result = &raw const (*run).memory_result;
            {
                rt::temp!(t_58, basic_string<i8>);
                rt::temp!(t_57, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(out, c",\n".as_ptr()), indent),
                    {
                        FormatKV(
                            t_57.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_58.p(),
                                    c"allocs_per_iter".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_58.live()
                            },
                            (*run).allocs_per_iter,
                        );
                        t_57.live()
                    },
                );
            }
            {
                rt::temp!(t_60, basic_string<i8>);
                rt::temp!(t_59, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(out, c",\n".as_ptr()), indent),
                    {
                        FormatKV_isize(
                            t_59.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_60.p(),
                                    c"max_bytes_used".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_60.live()
                            },
                            (*memory_result).max_bytes_used,
                        );
                        t_59.live()
                    },
                );
            }
            let report_if_present = JSONReporter_PrintRunData_Lambda_329 { out, indent };
            {
                rt::temp!(t_61, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_61.p(), c"total_allocated_bytes".as_ptr(), rt::zeroed!(allocator<i8>));
                JSONReporter_PrintRunData_Lambda_329::call(
                    &raw const report_if_present,
                    t_61.live(),
                    (*memory_result).total_allocated_bytes,
                );
            }
            {
                rt::temp!(t_62, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_62.p(), c"net_heap_growth".as_ptr(), rt::zeroed!(allocator<i8>));
                JSONReporter_PrintRunData_Lambda_329::call(
                    &raw const report_if_present,
                    t_62.live(),
                    (*memory_result).net_heap_growth,
                );
            }
        }
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*run).report_label) {
            {
                rt::temp!(t_64, basic_string<i8>);
                rt::temp!(t_63, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(out, c",\n".as_ptr()), indent),
                    {
                        FormatKV_string_ref(
                            t_63.p(),
                            {
                                <basic_string<i8>>::ctor_0(t_64.p(), c"label".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_64.live()
                            },
                            &raw const (*run).report_label,
                        );
                        t_63.live()
                    },
                );
            }
        }
        op_shl_char_traits_i8(out, b'\n' as i8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONReporter_PrintRunData_Lambda_259 {
    pub run: *const BenchmarkReporter_Run,
}

impl JSONReporter_PrintRunData_Lambda_259 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *const i8 {
        match (*(*this).run).run_type {
            BenchmarkReporter_Run::RT_Iteration => return c"iteration".as_ptr(),
            BenchmarkReporter_Run::RT_Aggregate => return c"aggregate".as_ptr(),
            _ => {}
        }
        rt::unreachable()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONReporter_PrintRunData_Lambda_276 {
    pub run: *const BenchmarkReporter_Run,
}

impl JSONReporter_PrintRunData_Lambda_276 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *const i8 {
        match (*(*this).run).aggregate_unit {
            kTime => return c"time".as_ptr(),
            kPercentage => return c"percentage".as_ptr(),
            _ => {}
        }
        rt::unreachable()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONReporter_PrintRunData_Lambda_329 {
    pub out: *mut ostream,
    pub indent: *mut basic_string<i8>,
}

impl JSONReporter_PrintRunData_Lambda_329 {
    #[inline]
    pub unsafe fn call(this: *const Self, label: *const basic_string<i8>, val: isize) {
        if val != MemoryManager::TombstoneValue {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr((*this).out, c",\n".as_ptr()),
                        (*this).indent,
                    ),
                    {
                        FormatKV_isize(t_1.p(), label, val);
                        t_1.live()
                    },
                );
            }
        }
    }
}

impl JSONReporter {
    pub unsafe fn List(this: *mut Self, benchmarks: *const vector_BenchmarkInstance) {
        let out = BenchmarkReporter::GetOutputStream(this as *const BenchmarkReporter);
        rt::local!(inner_indent, basic_string<i8>);
        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
            inner_indent,
            2,
            b' ' as i8,
            rt::zeroed!(allocator<i8>),
        );
        let _inner_indent = rt::guard(inner_indent);
        rt::local!(indent, basic_string<i8>);
        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(indent, 4, b' ' as i8, rt::zeroed!(allocator<i8>));
        let _indent = rt::guard(indent);
        rt::local!(entry_indent, basic_string<i8>);
        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
            entry_indent,
            6,
            b' ' as i8,
            rt::zeroed!(allocator<i8>),
        );
        let _entry_indent = rt::guard(entry_indent);
        // Mirror the structure of the regular output so that consumers can read
        // the names from the same "benchmarks" array in both modes.
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(out, c"{\n".as_ptr()), inner_indent),
            c"\"benchmarks\": [".as_ptr(),
        );
        let mut first = true;
        for benchmark in rt::each(
            vector_BenchmarkInstance::begin_const(benchmarks).__i_,
            vector_BenchmarkInstance::end_const(benchmarks).__i_,
        ) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(out, if first { c"\n".as_ptr() } else { c",\n".as_ptr() }),
                    indent,
                ),
                c"{\n".as_ptr(),
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_i8_char_traits_i8_allocator_i8(out, entry_indent), {
                        FormatKV_string_ref(
                            t_1.p(),
                            {
                                <basic_string<i8>>::ctor_0(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_2.live()
                            },
                            {
                                BenchmarkName::str_(t_3.p(), BenchmarkInstance::name(benchmark));
                                t_3.live()
                            },
                        );
                        t_1.live()
                    }),
                    c"\n".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(out, indent), c"}".as_ptr());
            first = false;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(out, c"\n".as_ptr()), inner_indent),
            c"]\n}\n".as_ptr(),
        );
    }
}
