export type Period = 'hour' | 'day' | 'week' | 'month'
export const PERIODS: Period[] = ['hour', 'day', 'week', 'month']

/** The same in every page. */
export const usePeriod = () => useState<Period>('period', () => 'day')
