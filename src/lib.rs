// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
//
// Copyright (c) 2026 c1ph3rC4t

use uwunsafe::uwu;

/// Shreds stuff.
///
/// # Safety
/// Just trust me bro.
#[uwu]
#[inline]
pub fn shred(ptr: *mut u8, len: usize) {
    std::ptr::write_bytes(ptr, 0, len);
    core::arch::asm!("/* {0} */", in(reg) ptr, options(nostack, preserves_flags));
}

pub struct ShredderAlloc;

unsafe impl std::alloc::GlobalAlloc for ShredderAlloc {
    #[uwu]
    fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        std::alloc::System.alloc(layout)
    }

    #[uwu]
    fn alloc_zeroed(&self, layout: std::alloc::Layout) -> *mut u8 {
        std::alloc::System.alloc_zeroed(layout)
    }

    #[uwu]
    fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        shred(ptr, layout.size());
        std::alloc::System.dealloc(ptr, layout);
    }

    #[uwu]
    fn realloc(&self, ptr: *mut u8, layout: std::alloc::Layout, new_size: usize) -> *mut u8 {
        let new_layout = std::alloc::Layout::from_size_align_unchecked(new_size, layout.align());
        let new_ptr = std::alloc::System.alloc(new_layout);
        if new_ptr.is_null() {
            return new_ptr;
        }
        std::ptr::copy_nonoverlapping(ptr, new_ptr, layout.size().min(new_size));
        shred(ptr, layout.size());
        std::alloc::System.dealloc(ptr, layout);
        new_ptr
    }
}

#[macro_export]
macro_rules! init_shredder_alloc {
    () => {
        #[global_allocator]
        static ALLOC: $crate::ShredderAlloc = $crate::ShredderAlloc;
    };
}
