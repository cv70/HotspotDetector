import { lazy } from 'react';
import { createBrowserRouter, RouterProvider } from 'react-router-dom';

const Dashboard = lazy(() => import('../pages/Dashboard'));
const Hotspots = lazy(() => import('../pages/Hotspots'));
const Alerts = lazy(() => import('../pages/Alerts'));

const router = createBrowserRouter([
  { path: '/', element: <Dashboard /> },
  { path: '/hotspots', element: <Hotspots /> },
  { path: '/alerts', element: <Alerts /> },
]);

export const AppRouter: React.FC = () => (
  <RouterProvider router={router} />
);
