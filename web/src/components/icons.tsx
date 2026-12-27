import type { ReactElement } from 'react';
import AbcRounded from '@mui/icons-material/AbcRounded';
import AccountTreeRounded from '@mui/icons-material/AccountTreeRounded';
import AcUnitRounded from '@mui/icons-material/AcUnitRounded';
import CalculateRounded from '@mui/icons-material/CalculateRounded';
import ExtensionRounded from '@mui/icons-material/ExtensionRounded';
import HubRounded from '@mui/icons-material/HubRounded';
import RouteRounded from '@mui/icons-material/RouteRounded';
import SearchRounded from '@mui/icons-material/SearchRounded';
import SortRounded from '@mui/icons-material/SortRounded';
import TableChartRounded from '@mui/icons-material/TableChartRounded';

export const CATEGORY_ICONS: Record<string, ReactElement> = {
  sort: <SortRounded />,
  search: <SearchRounded />,
  text: <AbcRounded />,
  structure: <AccountTreeRounded />,
  graph: <HubRounded />,
  dynamic: <TableChartRounded />,
  backtrack: <RouteRounded />,
  number: <CalculateRounded />,
  fractal: <AcUnitRounded />,
  game: <ExtensionRounded />,
};
