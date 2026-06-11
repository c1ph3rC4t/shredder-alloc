// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
//
// Copyright (c) 2026 c1ph3rC4t

#[macro_export]
macro_rules! init_shredder_alloc {
    () => {
        use std::alloc::{GlobalAlloc, Layout, System};
        use std::ptr;

        #[inline]
        unsafe fn shred(ptr: *mut u8, len: usize) {
            unsafe {
                ptr::write_bytes(ptr, 0, len);
                core::arch::asm!("/* {0} */", in(reg) ptr, options(nostack, preserves_flags));
            }
        }

        struct ShredAlloc;

        unsafe impl GlobalAlloc for ShredAlloc {
            unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
                unsafe { System.alloc(layout) }
            }

            unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
                unsafe { System.alloc_zeroed(layout) }
            }

            unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
                unsafe {
                    shred(ptr, layout.size());
                    System.dealloc(ptr, layout);
                }
            }

            unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
                unsafe {
                    let new_layout = Layout::from_size_align_unchecked(new_size, layout.align());
                    let new_ptr = System.alloc(new_layout);
                    if new_ptr.is_null() {
                        return new_ptr;
                    }
                    ptr::copy_nonoverlapping(ptr, new_ptr, layout.size().min(new_size));
                    shred(ptr, layout.size());
                    System.dealloc(ptr, layout);
                    new_ptr
                }
            }
        }

        #[global_allocator]
        static ALLOC: ShredAlloc = ShredAlloc;
    };
}
