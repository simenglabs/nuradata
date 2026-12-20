import type { Component } from 'svelte';
import LayoutGrid from '@lucide/svelte/icons/layout-grid';
import Newspaper from '@lucide/svelte/icons/newspaper';
import MessageCircle from '@lucide/svelte/icons/message-circle';
import UserSearch from '@lucide/svelte/icons/user-search';
import Users from '@lucide/svelte/icons/users';
import ShieldCheck from '@lucide/svelte/icons/shield-check';
import Circle from '@lucide/svelte/icons/circle';
import ChartCandlestick from '@lucide/svelte/icons/chart-candlestick';
import MapPin from '@lucide/svelte/icons/map-pin';
import Building2 from '@lucide/svelte/icons/building-2';
import Bot from '@lucide/svelte/icons/bot';
import CreditCard from '@lucide/svelte/icons/credit-card';

/** Ikon per kunci menu RBAC. Menu baru tanpa ikon memakai lingkaran netral. */
const ICONS: Record<string, Component> = {
	dashboard: LayoutGrid,
	'dashboard.news': Newspaper,
	'dashboard.social': MessageCircle,
	'dashboard.entities': UserSearch,
	'dashboard.geospatial': MapPin,
	'dashboard.finance': ChartCandlestick,
	'dashboard.emiten': Building2,
	'dashboard.chat': Bot,
	'admin.users': Users,
	'admin.roles': ShieldCheck,
	'admin.subscriptions': CreditCard
};
export const menuIcon = (key: string): Component => ICONS[key] ?? Circle;

/** Menu analisis meneruskan kata kunci pencarian global. */
export const carriesKeyword = (key: string) => key === 'dashboard' || key.startsWith('dashboard.');

export const initials = (name: string, email: string) => {
	const src = name.trim() || email.split('@')[0];
	const parts = src.split(/[\s._-]+/).filter(Boolean);
	return ((parts[0]?.[0] ?? '') + (parts[1]?.[0] ?? parts[0]?.[1] ?? '')).toUpperCase() || '?';
};
