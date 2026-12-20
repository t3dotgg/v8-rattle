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

use crate::lib::iomanip::{print___iom_t5, setprecision_2};
use crate::lib::ios::scientific;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{
    MapCounter, MapStringBasicStringString, __map_const_iterator, __map_iterator, ne, ne_tree_const_iterator,
};
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_i8, print_str, print_string};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeConstIteratorStringValueTypeCounter, TreeIteratorStringBasicStringConst, __tree_node};
use crate::lib::utility::{PairStringBasicStringConstCounter, PairStringBasicStringConstStringBasicStringConst};
use crate::lib::vector::{VectorBenchmarkInstance, VectorBenchmarkReporterRun, VectorCacheInfo, VectorF64Allocator};
use crate::opaque::{ValueTypeCounter, ValueTypeStringBasicStringConst};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::MemoryManager;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkName, BenchmarkReporter, BenchmarkReporterContext, BenchmarkReporterRun, JSONReporter, RunType,
    get_time_unit_string,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{Skipped, StatisticUnit};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::{CPUInfoScaling, SystemInfoASLR};
use crate::third_party::google_benchmark_chrome::src::src::benchmark::{get_benchmark_version, get_global_context};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::complexity::get_big_o_string;
use crate::third_party::google_benchmark_chrome::src::src::reporter::EXECUTABLE_NAME;
use crate::third_party::google_benchmark_chrome::src::src::string_util::str_format;
use crate::third_party::google_benchmark_chrome::src::src::timers::local_date_time_string;
use crate::third_party::libc__::src::src::string::to_string_isize;
use rt::offset_of;

pub unsafe fn str_escape(ret: *mut basic_string<i8>, s: *const basic_string<i8>) {
    <basic_string<i8>>::construct(ret);
    let _tmp = rt::guard(ret);
    <basic_string<i8>>::reserve(ret, <basic_string<i8>>::size(s));
    for c in rt::values(<basic_string<i8>>::begin_const(s).__i, <basic_string<i8>>::end_const(s).__i) {
        match c as u8 {
            8 => {
                <basic_string<i8>>::add_assign_2(ret, c"\\b".as_ptr());
            }
            12 => {
                <basic_string<i8>>::add_assign_2(ret, c"\\f".as_ptr());
            }
            b'\n' => {
                <basic_string<i8>>::add_assign_2(ret, c"\\n".as_ptr());
            }
            b'\r' => {
                <basic_string<i8>>::add_assign_2(ret, c"\\r".as_ptr());
            }
            b'\t' => {
                <basic_string<i8>>::add_assign_2(ret, c"\\t".as_ptr());
            }
            b'\\' => {
                <basic_string<i8>>::add_assign_2(ret, c"\\\\".as_ptr());
            }
            b'"' => {
                <basic_string<i8>>::add_assign_2(ret, c"\\\"".as_ptr());
            }
            _ => {
                <basic_string<i8>>::add_assign_i8(ret, c);
            }
        }
    }
    core::mem::forget(_tmp);
}

pub unsafe fn format_kv(ret: *mut basic_string<i8>, key: *const basic_string<i8>, value: *const basic_string<i8>) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        str_format(
            ret,
            c"\"%s\": \"%s\"".as_ptr(),
            rt::va!(
                <basic_string<i8>>::c_str({
                    str_escape(t.p(), key);
                    t.live()
                }),
                <basic_string<i8>>::c_str({
                    str_escape(t_2.p(), value);
                    t_2.live()
                })
            ),
        );
    }
}

pub unsafe fn format_kv_str(ret: *mut basic_string<i8>, key: *const basic_string<i8>, value: *const i8) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        str_format(
            ret,
            c"\"%s\": \"%s\"".as_ptr(),
            rt::va!(
                <basic_string<i8>>::c_str({
                    str_escape(t.p(), key);
                    t.live()
                }),
                <basic_string<i8>>::c_str({
                    str_escape(t_2.p(), {
                        <basic_string<i8>>::construct_with_s(t_3.p(), value, rt::zeroed!(allocator<i8>));
                        t_3.live()
                    });
                    t_2.live()
                })
            ),
        );
    }
}

pub unsafe fn format_kv_bool(ret: *mut basic_string<i8>, key: *const basic_string<i8>, value: bool) {
    {
        rt::temp!(t, basic_string<i8>);
        str_format(
            ret,
            c"\"%s\": %s".as_ptr(),
            rt::va!(
                <basic_string<i8>>::c_str({
                    str_escape(t.p(), key);
                    t.live()
                }),
                if value { c"true".as_ptr() } else { c"false".as_ptr() }
            ),
        );
    }
}

pub unsafe fn format_kv_isize(ret: *mut basic_string<i8>, key: *const basic_string<i8>, value: isize) {
    rt::object!(ss = basic_stringstream::construct());
    // We really want to just dump the integer as-is,
    // without the system locale interfering.
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        print_string(
            print_str(
                print_string(
                    print_i8(
                        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        b'"' as i8,
                    ),
                    {
                        str_escape(t.p(), key);
                        t.live()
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
    basic_stringstream::str(ret, ss);
}

pub unsafe fn format_kv_i32(ret: *mut basic_string<i8>, key: *const basic_string<i8>, value: i32) {
    format_kv_isize(ret, key, value as isize);
}

pub unsafe fn format_kv_f64(ret: *mut basic_string<i8>, key: *const basic_string<i8>, value: f64) {
    rt::object!(ss = basic_stringstream::construct());
    {
        rt::temp!(t, basic_string<i8>);
        print_str(
            print_string(
                print_i8(
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    b'"' as i8,
                ),
                {
                    str_escape(t.p(), key);
                    t.live()
                },
            ),
            c"\": ".as_ptr(),
        );
    }
    if isnan_f64(value) {
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                if value < 0.0 { c"-".as_ptr() } else { rt::EMPTY.as_ptr() },
            ),
            c"NaN".as_ptr(),
        );
    } else if isinf_f64(value) {
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                if value < 0.0 { c"-".as_ptr() } else { rt::EMPTY.as_ptr() },
            ),
            c"Infinity".as_ptr(),
        );
    } else {
        let max_digits10: i32 = 17;
        let max_fractional_digits10 = max_digits10 - 1;
        basic_ostream::shl_f64(
            print___iom_t5(
                basic_ostream::shl_2(
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    Some(scientific),
                ),
                setprecision_2(max_fractional_digits10),
            ),
            value,
        );
    }
    basic_stringstream::str(ret, ss);
}

pub unsafe fn round_double(v: f64) -> isize { rt::math::lround(v) as isize }

impl JSONReporter {
    pub unsafe fn report_context(this: *mut Self, context: *const BenchmarkReporterContext) -> bool {
        let out = BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter);
        print_str(out, c"{\n".as_ptr());
        rt::object!(
            basic_string<i8>,
            inner_indent = <basic_string<i8>>::construct_with_n(2, b' ' as i8, rt::zeroed!(allocator<i8>))
        );
        // Open context block and print context information.
        print_str(print_string(out, inner_indent), c"\"context\": {\n".as_ptr());
        rt::object!(
            basic_string<i8>,
            indent = <basic_string<i8>>::construct_with_n(4, b' ' as i8, rt::zeroed!(allocator<i8>))
        );
        rt::object!(basic_string<i8>, walltime_value = local_date_time_string());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(print_string(out, indent), {
                    format_kv(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), c"date".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        walltime_value,
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(print_string(out, indent), {
                    format_kv(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"host_name".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        &raw const (*(*context).sys_info).name,
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        if !(*EXECUTABLE_NAME.p()).is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, indent), {
                        format_kv_str(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"executable".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            *EXECUTABLE_NAME.p(),
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        let info = (*context).cpu_info;
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(print_string(out, indent), {
                    format_kv_isize(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"num_cpus".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        (*info).num_cpus as isize,
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(print_string(out, indent), {
                    format_kv_isize(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"mhz_per_cpu".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        round_double((*info).cycles_per_second / 1000000.0),
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        if !matches!((*info).scaling, CPUInfoScaling::UNKNOWN) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, indent), {
                        format_kv_bool(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"cpu_scaling_enabled".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            matches!((*info).scaling, CPUInfoScaling::ENABLED),
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        let sysinfo = (*context).sys_info;
        if !matches!((*sysinfo).aslr_status, SystemInfoASLR::UNKNOWN) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, indent), {
                        format_kv_bool(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"aslr_enabled".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            matches!((*sysinfo).aslr_status, SystemInfoASLR::ENABLED),
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        print_str(print_string(out, indent), c"\"caches\": [\n".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_n(t.p(), 6, b' ' as i8, rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::assign_move(indent, t.live());
        }
        rt::object!(
            basic_string<i8>,
            cache_indent = <basic_string<i8>>::construct_with_n(8, b' ' as i8, rt::zeroed!(allocator<i8>))
        );
        let mut i: usize = 0;
        while i < VectorCacheInfo::size(&raw const (*info).caches) {
            let ci = VectorCacheInfo::index_const(&raw const (*info).caches, i);
            print_str(print_string(out, indent), c"{\n".as_ptr());
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, cache_indent), {
                        format_kv(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"type".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            &raw const (*ci).type_,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, cache_indent), {
                        format_kv_isize(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"level".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            (*ci).level_ as isize,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, cache_indent), {
                        format_kv_isize(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"size".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            (*ci).size as isize,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, cache_indent), {
                        format_kv_isize(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"num_sharing".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            (*ci).num_sharing as isize,
                        );
                        t_2.live()
                    }),
                    c"\n".as_ptr(),
                );
            }
            print_str(print_string(out, indent), c"}".as_ptr());
            if i != VectorCacheInfo::size(&raw const (*info).caches).wrapping_sub(1) {
                print_str(out, c",".as_ptr());
            }
            print_str(out, c"\n".as_ptr());
            i += 1;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_n(t.p(), 4, b' ' as i8, rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::assign_move(indent, t.live());
        }
        print_str(print_string(out, indent), c"],\n".as_ptr());
        print_str(print_string(out, indent), c"\"load_avg\": [".as_ptr());
        let mut it = VectorF64Allocator::begin_const(&raw const (*info).load_avg);
        while !eq_wrap_iter_wrap_iter::<f64>(it, VectorF64Allocator::end_const(&raw const (*info).load_avg)) {
            basic_ostream::shl_f64(out, *__wrap_iter::<*const f64>::post_inc(&raw mut it, 0).deref());
            if !eq_wrap_iter_wrap_iter::<f64>(it, VectorF64Allocator::end_const(&raw const (*info).load_avg)) {
                print_str(out, c",".as_ptr());
            }
        }
        print_str(out, c"],\n".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            print_string(print_string(out, indent), {
                format_kv(
                    t_3.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"library_version".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        get_benchmark_version(t_2.p());
                        t_2.live()
                    },
                );
                t_3.live()
            });
        }
        print_str(out, c",\n".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_string(print_string(out, indent), {
                format_kv_str(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"library_build_type".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    BUILD_TYPE.p() as *const i8,
                );
                t_2.live()
            });
        }
        print_str(out, c",\n".as_ptr());
        // NOTE: our json schema is not strictly tied to the library version!
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_string(print_string(out, indent), {
                format_kv_i32(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"json_schema_version".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    1,
                );
                t_2.live()
            });
        }
        let global_context = *get_global_context();
        if !global_context.is_null() {
            let mut begin = MapStringBasicStringString::begin_4(global_context);
            let end = MapStringBasicStringString::end_4(global_context);
            while ne::<
                basic_string<i8>,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(begin, end)
            {
                let kv = __map_iterator::<TreeIteratorStringBasicStringConst>::deref(&raw const begin)
                    as *const PairStringBasicStringConstStringBasicStringConst;
                print_str(out, c",\n".as_ptr());
                {
                    rt::temp!(t, basic_string<i8>);
                    print_string(print_string(out, indent), {
                        format_kv(t.p(), &raw const (*kv).first, &raw const (*kv).second);
                        t.live()
                    });
                }
                __map_iterator::<TreeIteratorStringBasicStringConst>::inc(&raw mut begin);
            }
        }
        print_str(out, c"\n".as_ptr());
        // Close context block and open the list of benchmarks.
        print_str(print_string(out, inner_indent), c"},\n".as_ptr());
        print_str(print_string(out, inner_indent), c"\"benchmarks\": [\n".as_ptr());
        true
    }
}

pub static BUILD_TYPE: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"release"));

impl JSONReporter {
    pub unsafe fn report_runs(this: *mut Self, reports: *const VectorBenchmarkReporterRun) {
        if VectorBenchmarkReporterRun::empty(reports) {
            return;
        }
        rt::object!(
            basic_string<i8>,
            indent = <basic_string<i8>>::construct_with_n(4, b' ' as i8, rt::zeroed!(allocator<i8>))
        );
        let out = BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter);
        if !(*this).first_report {
            print_str(out, c",\n".as_ptr());
        }
        (*this).first_report = false;
        let mut it = VectorBenchmarkReporterRun::begin_const(reports);
        while !eq_wrap_iter_wrap_iter::<BenchmarkReporterRun>(it, VectorBenchmarkReporterRun::end_const(reports)) {
            print_str(print_string(out, indent), c"{\n".as_ptr());
            Self::print_run_data(this, it.deref());
            print_i8(print_string(out, indent), b'}' as i8);
            let mut it_cp = it;
            let p = __wrap_iter::<*const BenchmarkReporterRun>::inc(&raw mut it_cp)
                as *const __wrap_iter<*const BenchmarkReporterRun>;
            let a = VectorBenchmarkReporterRun::end_const(reports);
            if !eq_wrap_iter_wrap_iter::<BenchmarkReporterRun>(*p, a) {
                print_str(out, c",\n".as_ptr());
            }
            __wrap_iter::<*const BenchmarkReporterRun>::inc(&raw mut it);
        }
    }

    pub unsafe fn finalize(this: *mut Self) {
        // Close the list of benchmarks and the top level object.
        print_str(BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter), c"\n  ]\n}\n".as_ptr());
    }

    pub unsafe fn print_run_data(this: *mut Self, run: *const BenchmarkReporterRun) {
        rt::object!(
            basic_string<i8>,
            indent = <basic_string<i8>>::construct_with_n(6, b' ' as i8, rt::zeroed!(allocator<i8>))
        );
        let out = BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            print_str(
                print_string(print_string(out, indent), {
                    format_kv(
                        t_3.p(),
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            BenchmarkReporterRun::benchmark_name(t_2.p(), run);
                            t_2.live()
                        },
                    );
                    t_3.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(print_string(out, indent), {
                    format_kv_isize(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"family_index".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        (*run).family_index,
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(print_string(out, indent), {
                    format_kv_isize(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"per_family_instance_index".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        (*run).per_family_instance_index,
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            print_str(
                print_string(print_string(out, indent), {
                    format_kv(
                        t_3.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"run_name".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            BenchmarkName::str(t_2.p(), &raw const (*run).run_name);
                            t_2.live()
                        },
                    );
                    t_3.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!(JSONReporterPrintRunDataClosure);
            rt::temp!(t_3, basic_string<i8>);
            print_str(
                print_string(print_string(out, indent), {
                    format_kv_str(
                        t_3.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"run_type".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        JSONReporterPrintRunDataClosure::call({
                            t_2 = JSONReporterPrintRunDataClosure { run };
                            &raw const t_2
                        }),
                    );
                    t_3.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(print_string(out, indent), {
                    format_kv_isize(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"repetitions".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        (*run).repetitions,
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        if !matches!((*run).run_type, RunType::RT_Aggregate) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, indent), {
                        format_kv_isize(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"repetition_index".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            (*run).repetition_index,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(print_string(out, indent), {
                    format_kv_isize(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"threads".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        (*run).threads,
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        if matches!((*run).run_type, RunType::RT_Aggregate) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, indent), {
                        format_kv(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"aggregate_name".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            &raw const (*run).aggregate_name,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                let mut t_2 = rt::room!(JSONReporterPrintRunDataClosure_2);
                rt::temp!(t_3, basic_string<i8>);
                print_str(
                    print_string(print_string(out, indent), {
                        format_kv_str(
                            t_3.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"aggregate_unit".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            JSONReporterPrintRunDataClosure_2::call({
                                t_2 = JSONReporterPrintRunDataClosure_2 { run };
                                &raw const t_2
                            }),
                        );
                        t_3.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        if matches!((*run).skipped, Skipped::SkippedWithError) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, indent), {
                        format_kv_bool(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"error_occurred".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            true,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, indent), {
                        format_kv(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"error_message".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            &raw const (*run).skip_message,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        } else if matches!((*run).skipped, Skipped::SkippedWithMessage) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, indent), {
                        format_kv_bool(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"skipped".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            true,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, indent), {
                        format_kv(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"skip_message".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            &raw const (*run).skip_message,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        if !(*run).report_big_o && !(*run).report_rms {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, indent), {
                        format_kv_isize(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"iterations".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            (*run).iterations,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            if !matches!((*run).run_type, RunType::RT_Aggregate) || matches!((*run).aggregate_unit, StatisticUnit::Time)
            {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    print_str(
                        print_string(print_string(out, indent), {
                            format_kv_f64(
                                t_2.p(),
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"real_time".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                BenchmarkReporterRun::get_adjusted_real_time(run),
                            );
                            t_2.live()
                        }),
                        c",\n".as_ptr(),
                    );
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    print_string(print_string(out, indent), {
                        format_kv_f64(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"cpu_time".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            BenchmarkReporterRun::get_adjusted_cpu_time(run),
                        );
                        t_2.live()
                    });
                }
            } else {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    print_str(
                        print_string(print_string(out, indent), {
                            format_kv_f64(
                                t_2.p(),
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"real_time".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                (*run).real_accumulated_time,
                            );
                            t_2.live()
                        }),
                        c",\n".as_ptr(),
                    );
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    print_string(print_string(out, indent), {
                        format_kv_f64(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"cpu_time".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            (*run).cpu_accumulated_time,
                        );
                        t_2.live()
                    });
                }
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_string(print_string(print_str(out, c",\n".as_ptr()), indent), {
                    format_kv_str(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"time_unit".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        get_time_unit_string((*run).time_unit),
                    );
                    t_2.live()
                });
            }
        } else if (*run).report_big_o {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, indent), {
                        format_kv_f64(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"cpu_coefficient".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            BenchmarkReporterRun::get_adjusted_cpu_time(run),
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_string(out, indent), {
                        format_kv_f64(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"real_coefficient".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            BenchmarkReporterRun::get_adjusted_real_time(run),
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                print_str(
                    print_string(print_string(out, indent), {
                        format_kv(
                            t_3.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"big_o".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            {
                                get_big_o_string(t_2.p(), (*run).complexity);
                                t_2.live()
                            },
                        );
                        t_3.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_string(print_string(out, indent), {
                    format_kv_str(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"time_unit".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        get_time_unit_string((*run).time_unit),
                    );
                    t_2.live()
                });
            }
        } else if (*run).report_rms {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_string(print_string(out, indent), {
                    format_kv_f64(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), c"rms".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        BenchmarkReporterRun::get_adjusted_cpu_time(run),
                    );
                    t_2.live()
                });
            }
        }
        let mut begin = MapCounter::begin_const(&raw const (*run).counters);
        let end = MapCounter::end_const(&raw const (*run).counters);
        while ne_tree_const_iterator::<
            basic_string<i8>,
            Counter,
            __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
        >(begin, end)
        {
            let c = __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::deref(&raw const begin);
            {
                rt::temp!(t, basic_string<i8>);
                print_string(print_string(print_str(out, c",\n".as_ptr()), indent), {
                    format_kv_f64(t.p(), &raw const (*c).first, *Counter::to_f64(&raw const (*c).second));
                    t.live()
                });
            }
            __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::inc(&raw mut begin);
        }
        if (*run).memory_result.memory_iterations > 0 {
            let memory_result = &raw const (*run).memory_result;
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_string(print_string(print_str(out, c",\n".as_ptr()), indent), {
                    format_kv_f64(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"allocs_per_iter".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        (*run).allocs_per_iter,
                    );
                    t_2.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_string(print_string(print_str(out, c",\n".as_ptr()), indent), {
                    format_kv_isize(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"max_bytes_used".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        (*memory_result).max_bytes_used,
                    );
                    t_2.live()
                });
            }
            let report_if_present = JSONReporterPrintRunDataClosure_3 { out, indent };
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"total_allocated_bytes".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                JSONReporterPrintRunDataClosure_3::call(
                    &raw const report_if_present,
                    t.live(),
                    (*memory_result).total_allocated_bytes,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"net_heap_growth".as_ptr(), rt::zeroed!(allocator<i8>));
                JSONReporterPrintRunDataClosure_3::call(
                    &raw const report_if_present,
                    t.live(),
                    (*memory_result).net_heap_growth,
                );
            }
        }
        if !<basic_string<i8>>::empty(&raw const (*run).report_label) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_string(print_string(print_str(out, c",\n".as_ptr()), indent), {
                    format_kv(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), c"label".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        &raw const (*run).report_label,
                    );
                    t_2.live()
                });
            }
        }
        print_i8(out, b'\n' as i8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONReporterPrintRunDataClosure {
    pub run: *const BenchmarkReporterRun,
}

impl JSONReporterPrintRunDataClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *const i8 {
        match (*(*this).run).run_type {
            RunType::RT_Iteration => c"iteration".as_ptr(),
            RunType::RT_Aggregate => c"aggregate".as_ptr(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONReporterPrintRunDataClosure_2 {
    pub run: *const BenchmarkReporterRun,
}

impl JSONReporterPrintRunDataClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *const i8 {
        match (*(*this).run).aggregate_unit {
            StatisticUnit::Time => c"time".as_ptr(),
            StatisticUnit::Percentage => c"percentage".as_ptr(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONReporterPrintRunDataClosure_3 {
    pub out: *mut basic_ostream,
    pub indent: *mut basic_string<i8>,
}

impl JSONReporterPrintRunDataClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, label: *const basic_string<i8>, val: isize) {
        if val != MemoryManager::TOMBSTONE_VALUE {
            {
                rt::temp!(t, basic_string<i8>);
                print_string(print_string(print_str((*this).out, c",\n".as_ptr()), (*this).indent), {
                    format_kv_isize(t.p(), label, val);
                    t.live()
                });
            }
        }
    }
}

impl JSONReporter {
    pub unsafe fn list(this: *mut Self, benchmarks: *const VectorBenchmarkInstance) {
        let out = BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter);
        rt::object!(
            basic_string<i8>,
            inner_indent = <basic_string<i8>>::construct_with_n(2, b' ' as i8, rt::zeroed!(allocator<i8>))
        );
        rt::object!(
            basic_string<i8>,
            indent = <basic_string<i8>>::construct_with_n(4, b' ' as i8, rt::zeroed!(allocator<i8>))
        );
        rt::object!(
            basic_string<i8>,
            entry_indent = <basic_string<i8>>::construct_with_n(6, b' ' as i8, rt::zeroed!(allocator<i8>))
        );
        // Mirror the structure of the regular output so that consumers can read
        // the names from the same "benchmarks" array in both modes.
        print_str(print_string(print_str(out, c"{\n".as_ptr()), inner_indent), c"\"benchmarks\": [".as_ptr());
        let mut first = true;
        for benchmark in rt::each(
            VectorBenchmarkInstance::begin_const(benchmarks).__i,
            VectorBenchmarkInstance::end_const(benchmarks).__i,
        ) {
            print_str(
                print_string(print_str(out, if first { c"\n".as_ptr() } else { c",\n".as_ptr() }), indent),
                c"{\n".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                print_str(
                    print_string(print_string(out, entry_indent), {
                        format_kv(
                            t_3.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"name".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            {
                                BenchmarkName::str(t_2.p(), BenchmarkInstance::name(benchmark));
                                t_2.live()
                            },
                        );
                        t_3.live()
                    }),
                    c"\n".as_ptr(),
                );
            }
            print_str(print_string(out, indent), c"}".as_ptr());
            first = false;
        }
        print_str(print_string(print_str(out, c"\n".as_ptr()), inner_indent), c"]\n}\n".as_ptr());
    }
}
