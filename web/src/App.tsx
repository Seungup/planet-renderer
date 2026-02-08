import { useState, useEffect } from 'react'
import { motion, AnimatePresence } from 'framer-motion'
import Globe from './components/Globe'
import {
  Button,
  Card,
  CardHeader,
  Text,
  Title3,
  Body1,
  Caption1,
  makeStyles,
  tokens,
  shorthands,
  Tab,
  TabList,
} from '@fluentui/react-components'
import {
  Settings24Regular,
  Dismiss24Regular,
  Globe24Regular,
  WeatherMoon24Regular,
  ArrowRotateClockwise24Regular,
  Grid24Regular,
  Beaker24Regular,
  Info24Regular,
  Box24Regular
} from '@fluentui/react-icons'

const useStyles = makeStyles({
  container: {
    ...shorthands.overflow('hidden'),
    backgroundColor: tokens.colorNeutralBackground1,
    height: '100vh',
    width: '100vw',
    position: 'relative',
  },
  hudHeader: {
    position: 'absolute',
    top: 0,
    left: 0,
    right: 0,
    zIndex: 50,
    ...shorthands.padding('24px'),
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    pointerEvents: 'none',
  },
  hudControls: {
    pointerEvents: 'auto',
    display: 'flex',
    gap: '12px',
  },
  floatingPanel: {
    position: 'absolute',
    top: 0,
    left: 0,
    bottom: 0,
    zIndex: 60,
    display: 'flex',
    alignItems: 'stretch',
    pointerEvents: 'none', // Allow clicks to pass through outside the card
  },
  commandCard: {
    width: '400px',
    height: '100%',
    maxWidth: 'none',
    borderRadius: '0',
    backgroundColor: 'rgba(30, 30, 30, 0.85)', // Darker, glassmorphic
    backdropFilter: 'blur(20px)',
    ...shorthands.borderRight('1px', 'solid', 'rgba(255, 255, 255, 0.1)'),
    display: 'flex',
    flexDirection: 'column',
    pointerEvents: 'auto',
    ...shorthands.overflow('hidden'),
  },
  // Unified content area
  mainContent: {
    flex: 1,
    overflowY: 'auto',
    ...shorthands.padding('20px'),
    display: 'flex',
    flexDirection: 'column',
    gap: '20px',
  },
  // Header area for the sidebar
  sidebarHeader: {
    ...shorthands.padding('20px'),
    ...shorthands.borderBottom('1px', 'solid', 'rgba(255, 255, 255, 0.1)'),
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    backgroundColor: 'rgba(0, 0, 0, 0.2)',
  },
  moduleTitle: {
    display: 'flex',
    alignItems: 'center',
    gap: '8px',
    marginBottom: '16px',
    color: tokens.colorBrandForeground1,
  },
  grid: {
    display: 'grid',
    gridTemplateColumns: 'repeat(auto-fill, minmax(140px, 1fr))',
    gap: '12px',
  },
  projButton: {
    height: 'auto',
    minHeight: '80px',
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'flex-start',
    ...shorthands.padding('12px'),
    gap: '4px',
  }
});

type ProjectionType = string;

interface ModuleProps {
  title: string;
  icon: React.ReactNode;
  children: React.ReactNode;
}

const Module = ({ title, icon, children }: ModuleProps) => {
  const styles = useStyles();
  return (
    <div className="mb-10 last:mb-0">
      <div className={styles.moduleTitle}>
        {icon}
        <Text weight="bold" style={{ textTransform: 'uppercase', letterSpacing: '2px', fontSize: '10px' }}>
          {title}
        </Text>
      </div>
      {children}
    </div>
  );
};

function App() {
  const styles = useStyles();
  const [projection, setProjection] = useState<ProjectionType>('orthographic');
  const [showBackground, setShowBackground] = useState(true);
  const [autoRotate, setAutoRotate] = useState(false);
  const [isCommandOpen, setIsCommandOpen] = useState(false);
  const [groupedProjections, setGroupedProjections] = useState<Record<string, any[]>>({});
  const [dimensions, setDimensions] = useState({
    width: window.innerWidth,
    height: window.innerHeight
  });

  const [globeControl, setGlobeControl] = useState<{
    setCam?: (lat: number, lon: number, scale: number) => void;
    setProj?: (id: string) => void;
  }>({});

  useEffect(() => {
    const handleResize = () => setDimensions({ width: window.innerWidth, height: window.innerHeight });
    window.addEventListener('resize', handleResize);
    return () => window.removeEventListener('resize', handleResize);
  }, []);

  const handleProjectionsLoaded = (projs: any[]) => {
    const grouped = projs.reduce((acc, proj) => {
      const cat = proj.category || 'Other';
      if (!acc[cat]) acc[cat] = [];
      acc[cat].push(proj);
      return acc;
    }, {} as Record<string, any[]>);
    setGroupedProjections(grouped);
  };

  return (
    <div className={styles.container}>
      {/* GL CORE RENDERER */}
      <div className="absolute inset-0 z-0">
        <Globe
          width={dimensions.width}
          height={dimensions.height}
          projection={projection}
          showBackground={showBackground}
          autoRotate={autoRotate}
          onProjectionsLoaded={handleProjectionsLoaded}
          onControlReady={(ctrl) => setGlobeControl(ctrl)}
        />
      </div>

      {/* AMBIENT HUD SYSTEM - Simplified for Fluent */}
      <div className="pointer-events-none absolute inset-0 z-10">
        <div className="absolute inset-0 bg-radial-gradient from-transparent via-transparent to-black/40" />
      </div>

      {/* HUD HEADER */}
      <header className={styles.hudHeader}>
        <div className="flex items-center gap-4 pointer-events-auto">
          <Globe24Regular className="text-brand" />
          <div className="flex flex-col">
            <Title3 style={{ fontWeight: 800 }}>Planet OS</Title3>
            <Caption1 className="opacity-60 tracking-widest uppercase">Integrated Eco-System</Caption1>
          </div>
        </div>

        <div className={styles.hudControls}>
          <Button
            appearance={autoRotate ? "primary" : "subtle"}
            icon={<ArrowRotateClockwise24Regular />}
            onClick={() => setAutoRotate(!autoRotate)}
          >
            Auto-Sync
          </Button>
          <Button
            appearance={showBackground ? "primary" : "subtle"}
            icon={<WeatherMoon24Regular />}
            onClick={() => setShowBackground(!showBackground)}
          >
            Atmosphere
          </Button>
          <Button
            appearance={isCommandOpen ? "primary" : "outline"}
            icon={isCommandOpen ? <Dismiss24Regular /> : <Settings24Regular />}
            onClick={() => setIsCommandOpen(!isCommandOpen)}
          >
            Command Center
          </Button>
        </div>
      </header>

      {/* FLOATING COMMAND INTERFACE */}
      <AnimatePresence>
        {isCommandOpen && (
          <motion.div
            initial={{ x: -450, opacity: 0 }}
            animate={{ x: 0, opacity: 1 }}
            exit={{ x: -450, opacity: 0 }}
            transition={{ type: "spring", stiffness: 300, damping: 30 }}
            className={styles.floatingPanel}
          >
            <Card className={styles.commandCard}>
              {/* Header */}
              <div className={styles.sidebarHeader}>
                <div className="flex flex-col">
                  <Text weight="bold" size={500}>COMMAND CENTER</Text>
                  <Caption1 className="opacity-60 tracking-widest uppercase">Admin_Node_01</Caption1>
                </div>
                <Button appearance="subtle" icon={<Dismiss24Regular />} onClick={() => setIsCommandOpen(false)} />
              </div>

              {/* Main Content */}
              <div className={styles.mainContent}>

                <TabList defaultSelectedValue="projector">
                  <Tab value="projector">PROJECTOR</Tab>
                  <Tab value="orrery">ORRERY</Tab>
                  <Tab value="simulations">SIMULATIONS</Tab>
                </TabList>

                <div className="flex flex-col gap-6 mt-4">
                  <Module title="Global Projector System" icon={<Grid24Regular />}>
                    {Object.entries(groupedProjections).map(([category, projs]) => (
                      <div key={category} className="mb-6 last:mb-0">
                        <Caption1 className="font-bold opacity-60 mb-2 block uppercase tracking-widest text-xs">{category}</Caption1>
                        <div className={styles.grid}>
                          {projs.map(proj => (
                            <Button
                              key={proj.id}
                              className={styles.projButton}
                              appearance={projection === proj.id ? "primary" : "subtle"}
                              onClick={() => setProjection(proj.id)}
                            >
                              <Box24Regular />
                              <Text weight="semibold" style={{ fontSize: '11px' }}>{proj.name}</Text>
                            </Button>
                          ))}
                        </div>
                      </div>
                    ))}
                  </Module>

                  <Module title="Simulation Benchmarks" icon={<Beaker24Regular />}>
                    <div className="flex flex-col gap-2">
                      {[
                        { name: "Polar Stability", desc: "90°N Rotation Stress", action: () => globeControl.setCam?.(90, 0, 400) },
                        { name: "Seam Integrity", desc: "180°E Antimeridian", action: () => globeControl.setCam?.(0, 180, 400) },
                        { name: "Precision Zoom", desc: "100k Zoom Fidelity", action: () => globeControl.setCam?.(51.5, -0.1, 100000) }
                      ].map((s, i) => (
                        <Card key={i} size="small" appearance="filled-alternative" onClick={() => { s.action(); }} className="cursor-pointer hover:bg-neutral-800 transition-colors">
                          <CardHeader
                            header={<Text weight="bold">{s.name}</Text>}
                            description={<Caption1>{s.desc}</Caption1>}
                            action={<Button appearance="subtle" icon={<ArrowRotateClockwise24Regular />} />}
                          />
                        </Card>
                      ))}
                    </div>
                  </Module>
                </div>

                <div className="mt-auto pt-4 border-t border-white/10">
                  <Card size="small" appearance="filled-alternative">
                    <CardHeader
                      image={<Info24Regular className="text-brand" />}
                      header={<Text weight="bold">System Health</Text>}
                      description={<Caption1>OPTIMIZED</Caption1>}
                    />
                  </Card>
                </div>

              </div>
            </Card>
          </motion.div>
        )}
      </AnimatePresence>

      {/* FOOTER */}
      <footer className="absolute bottom-0 left-0 right-0 p-8 flex justify-between pointer-events-none z-10">
        <Card size="small" appearance="filled-alternative" className="pointer-events-auto">
          <div className="flex gap-6">
            <div className="flex flex-col">
              <Caption1 className="opacity-50">RENDER_CORE</Caption1>
              <Text font="monospace">WebGPU_NATIVE</Text>
            </div>
            <div className="w-[1px] bg-neutral-700" />
            <div className="flex flex-col">
              <Caption1 className="opacity-50">VIEWPORT</Caption1>
              <Text font="monospace">{projection}</Text>
            </div>
          </div>
        </Card>
      </footer>
    </div>
  )
}

export default App

