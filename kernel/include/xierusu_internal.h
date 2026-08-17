/* SPDX-License-Identifier: GPL-2.0-only */
#ifndef _XIERUSU_INTERNAL_H
#define _XIERUSU_INTERNAL_H

#include <linux/atomic.h>
#include <linux/fs.h>
#include <linux/kconfig.h>
#include <linux/printk.h>
#include <linux/types.h>

#include "uapi/xierusu.h"

struct xierusu_policy_stats {
	u32 allow_count;
	u32 deny_count;
};

extern atomic_t xierusu_daemon_sessions;

int xierusu_policy_init(void);
void xierusu_policy_exit(void);
int xierusu_policy_get(u32 uid, enum xierusu_policy *policy);
int xierusu_policy_set(u32 uid, enum xierusu_policy policy);
void xierusu_policy_stats(struct xierusu_policy_stats *stats);

int xierusu_device_init(void);
void xierusu_device_exit(void);

#if IS_ENABLED(CONFIG_XIERUSU_DEBUG)
int xierusu_debugfs_init(void);
void xierusu_debugfs_exit(void);
#define xierusu_debug(fmt, ...) \
	pr_debug("xierusu: " fmt, ##__VA_ARGS__)
#else
static inline int xierusu_debugfs_init(void)
{
	return 0;
}

static inline void xierusu_debugfs_exit(void)
{
}

#define xierusu_debug(fmt, ...) do { } while (0)
#endif

#endif /* _XIERUSU_INTERNAL_H */
