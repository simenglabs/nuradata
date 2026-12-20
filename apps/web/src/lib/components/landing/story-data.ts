export const issue = 'Mobilitas Jakarta';

export const trend = [
	{ day: '12 Mei', news: 7, social: 31 },
	{ day: '13 Mei', news: 8, social: 34 },
	{ day: '14 Mei', news: 9, social: 45 },
	{ day: '15 Mei', news: 14, social: 68 },
	{ day: '16 Mei', news: 27, social: 156 },
	{ day: '17 Mei', news: 16, social: 80 },
	{ day: '18 Mei', news: 10, social: 55 }
];

export const regions = [
	{ name: 'Jakarta', count: 291, x: 0.25, z: -0.68 },
	{ name: 'Bekasi', count: 112, x: 3.1, z: 0.08 },
	{ name: 'Tangerang', count: 94, x: -3.2, z: -0.3 },
	{ name: 'Depok', count: 63, x: 0.7, z: 2.4 }
];

export const sources = [
	{
		id: 'BR-016',
		channel: 'Berita',
		date: '16 Mei · 08.15 WIB',
		title: 'Penyesuaian jadwal perjalanan mulai berlaku Jumat',
		excerpt:
			'Penyesuaian jadwal pada jam sibuk mulai berlaku Jumat pagi. Perubahan ini berdampak pada perjalanan menuju Jakarta dan beberapa titik transit di Bekasi.',
		region: 'Jakarta · Bekasi'
	},
	{
		id: 'MS-174',
		channel: 'Media sosial',
		date: '16 Mei · 09.42 WIB',
		title: 'Penumpang membahas antrean di titik transit',
		excerpt:
			'Percakapan pengguna menyoroti antrean pada jam berangkat kerja dan kebutuhan untuk berangkat lebih awal dari biasanya.',
		region: 'Jakarta'
	}
];

export const totalNews = trend.reduce((total, day) => total + day.news, 0);
export const totalSocial = trend.reduce((total, day) => total + day.social, 0);
export const peak = trend.reduce((highest, day) =>
	day.news + day.social > highest.news + highest.social ? day : highest
);
