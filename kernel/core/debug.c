// SPDX-License-Identifier: GPL-2.0-only

#include <linux/debugfs.h>
#include <linux/err.h>
#include <linux/errno.h>
#include <linux/seq_file.h>

#include "xierusu_internal.h"

static struct dentry *xierusu_debugfs_root;
static struct dentry *xierusu_debugfs_status;

static int xierusu_status_show(struct seq_file *file, void *unused)
{
	struct xierusu_policy_stats stats;

	(void)unused;
	xierusu_policy_stats(&stats);
	seq_printf(file, "version=%s\n", XIERUSU_VERSION_STRING);
	seq_printf(file, "abi=%u\n", XIERUSU_ABI_VERSION);
	seq_printf(file, "allow_count=%u\n", stats.allow_count);
	seq_printf(file, "deny_count=%u\n", stats.deny_count);
	seq_printf(file, "daemon_sessions=%d\n",
		   atomic_read(&xierusu_daemon_sessions));
	return 0;
}

DEFINE_SHOW_ATTRIBUTE(xierusu_status);

int xierusu_debugfs_init(void)
{
	xierusu_debugfs_root = debugfs_create_dir("xierusu", NULL);
	if (IS_ERR(xierusu_debugfs_root))
		return PTR_ERR(xierusu_debugfs_root);
	if (!xierusu_debugfs_root)
		return -ENOMEM;
	xierusu_debugfs_status = debugfs_create_file("status", 0400,
						      xierusu_debugfs_root, NULL,
						      &xierusu_status_fops);
	if (IS_ERR_OR_NULL(xierusu_debugfs_status)) {
		int ret = xierusu_debugfs_status ?
			PTR_ERR(xierusu_debugfs_status) : -ENOMEM;

		debugfs_remove_recursive(xierusu_debugfs_root);
		xierusu_debugfs_root = NULL;
		xierusu_debugfs_status = NULL;
		return ret;
	}
	return 0;
}

void xierusu_debugfs_exit(void)
{
	debugfs_remove_recursive(xierusu_debugfs_root);
	xierusu_debugfs_root = NULL;
	xierusu_debugfs_status = NULL;
}
