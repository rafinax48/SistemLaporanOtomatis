import { useNavigate, useParams as useRouterParams, useLocation } from "react-router-dom";

export function useRouter() {
  const navigate = useNavigate();

  return {
    push: (href: string) => navigate(href),
    replace: (href: string) => navigate(href, { replace: true }),
    back: () => navigate(-1),
    forward: () => navigate(1),
    refresh: () => {
      window.dispatchEvent(new CustomEvent("app:refresh"));
    },
    prefetch: async () => {},
  };
}

export function useParams<T extends Record<string, string | string[] | undefined> = Record<string, string>>() {
  return useRouterParams() as T;
}

export function usePathname() {
  const location = useLocation();
  return location.pathname;
}
